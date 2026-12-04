//! Streaming Murmur2 file fingerprint calculation compatible with CurseForge mod matching.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use crate::error::{Error, Result};

/// Seed fixed by the CurseForge file fingerprint specification.
const CF_MURMUR2_SEED: u32 = 1;
const MURMUR2_M: u32 = 0x5bd1_e995;
const MURMUR2_R: u32 = 24;
const STREAM_BUF_SIZE: usize = 64 * 1024;

#[inline]
const fn is_cf_whitespace(byte: u8) -> bool {
    matches!(byte, 9 | 10 | 13 | 32)
}

#[derive(Clone, Debug)]
struct Murmur2Hasher {
    h: u32,
    expected_len: u32,
    fed_len: u64,
    tail: [u8; 4],
    tail_len: usize,
}

impl Murmur2Hasher {
    const fn new(filtered_len: u32) -> Self {
        Self {
            h: CF_MURMUR2_SEED ^ filtered_len,
            expected_len: filtered_len,
            fed_len: 0,
            tail: [0; 4],
            tail_len: 0,
        }
    }

    fn update(&mut self, bytes: &[u8]) {
        for &b in bytes {
            if is_cf_whitespace(b) {
                continue;
            }
            self.fed_len += 1;
            self.tail[self.tail_len] = b;
            self.tail_len += 1;
            if self.tail_len == 4 {
                self.mix_block(self.tail);
                self.tail_len = 0;
            }
        }
    }

    #[inline]
    fn mix_block(&mut self, block: [u8; 4]) {
        let mut k = u32::from_le_bytes(block);
        k = k.wrapping_mul(MURMUR2_M);
        k ^= k >> MURMUR2_R;
        k = k.wrapping_mul(MURMUR2_M);
        self.h = self.h.wrapping_mul(MURMUR2_M);
        self.h ^= k;
    }

    const fn finish_inner(mut self) -> u32 {
        match self.tail_len {
            3 => {
                self.h ^= (self.tail[2] as u32) << 16;
                self.h ^= (self.tail[1] as u32) << 8;
                self.h ^= self.tail[0] as u32;
                self.h = self.h.wrapping_mul(MURMUR2_M);
            }
            2 => {
                self.h ^= (self.tail[1] as u32) << 8;
                self.h ^= self.tail[0] as u32;
                self.h = self.h.wrapping_mul(MURMUR2_M);
            }
            1 => {
                self.h ^= self.tail[0] as u32;
                self.h = self.h.wrapping_mul(MURMUR2_M);
            }
            _ => {}
        }
        self.h ^= self.h >> 13;
        self.h = self.h.wrapping_mul(MURMUR2_M);
        self.h ^= self.h >> 15;
        self.h
    }

    fn finish(self) -> Result<u32> {
        if self.fed_len != u64::from(self.expected_len) {
            return Err(Error::InvalidInput(format!(
                "Murmur2Hasher expected {} non-whitespace bytes, got {}",
                self.expected_len, self.fed_len
            )));
        }
        Ok(self.finish_inner())
    }
}

fn hash_reader<R: Read>(reader: &mut R, filtered_len: u32, buf: &mut [u8]) -> Result<u32> {
    let mut hasher = Murmur2Hasher::new(filtered_len);
    loop {
        let n = reader.read(buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    hasher.finish()
}

/// Computes the CurseForge Murmur2 file fingerprint for raw file bytes without allocation.
///
/// Per CurseForge specification, ASCII whitespace bytes (`\t` = 9, `\n` = 10,
/// `\r` = 13, `' '` = 32) are stripped before hashing with seed `1`.
///
/// # Panics
///
/// Panics if the filtered byte count exceeds `u32::MAX` (4 GiB).
#[must_use]
pub fn fingerprint(bytes: &[u8]) -> u32 {
    let filtered_len = bytes.iter().filter(|&&b| !is_cf_whitespace(b)).count();
    let filtered_len =
        u32::try_from(filtered_len).expect("CurseForge fingerprint input exceeds 4 GiB limit");
    let mut hasher = Murmur2Hasher::new(filtered_len);
    hasher.update(bytes);
    hasher.finish_inner()
}

/// Computes the CurseForge Murmur2 file fingerprint from a [`Read`] + [`Seek`] source
/// using constant 64 KiB memory (two sequential passes from the current stream position).
///
/// # Errors
///
/// Returns [`Error::Io`] on stream read/seek failures, or [`Error::InvalidInput`] if the
/// filtered non-whitespace byte count exceeds `u32::MAX` (4 GiB).
pub fn fingerprint_reader<R: Read + Seek>(mut reader: R) -> Result<u32> {
    let start = reader.stream_position()?;
    let mut buf = vec![0_u8; STREAM_BUF_SIZE];
    let mut filtered_len: u64 = 0;
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        filtered_len += buf[..n].iter().filter(|&&b| !is_cf_whitespace(b)).count() as u64;
    }

    let filtered_len = u32::try_from(filtered_len).map_err(|_| {
        Error::InvalidInput(format!(
            "CurseForge fingerprint input exceeds 4 GiB limit ({filtered_len} filtered bytes)"
        ))
    })?;
    reader.seek(SeekFrom::Start(start))?;
    hash_reader(&mut reader, filtered_len, &mut buf)
}

/// Computes the CurseForge Murmur2 file fingerprint for a file on disk using constant
/// 64 KiB memory.
///
/// # Errors
///
/// Returns [`Error::Io`] if opening or reading `path` fails, or [`Error::InvalidInput`] if
/// the filtered non-whitespace byte count exceeds `u32::MAX` (4 GiB).
pub fn fingerprint_file(path: impl AsRef<Path>) -> Result<u32> {
    fingerprint_reader(File::open(path)?)
}

#[cfg(test)]
mod tests {
    use super::{Murmur2Hasher, fingerprint, is_cf_whitespace};
    use crate::Error;

    #[test]
    fn murmur2_hasher_streams_and_rejects_length_mismatch() {
        for sample in [
            &b"a"[..],
            &b"ab"[..],
            &b"abc"[..],
            &b"abcd"[..],
            &b"abcde"[..],
            &b"a b\tc\nd\re f g"[..],
        ] {
            let expected = fingerprint(sample);
            let filtered_len = sample.iter().filter(|&&b| !is_cf_whitespace(b)).count() as u32;
            let mut hasher = Murmur2Hasher::new(filtered_len);
            for chunk in sample.chunks(1) {
                hasher.update(chunk);
            }
            assert_eq!(hasher.finish().unwrap(), expected);
        }

        let mut bad_hasher = Murmur2Hasher::new(10);
        bad_hasher.update(b"abc");
        assert!(matches!(bad_hasher.finish(), Err(Error::InvalidInput(_))));
    }
}
