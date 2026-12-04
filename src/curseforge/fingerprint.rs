use std::io::{self, Read};

use murmur2::murmur2;

/// Seed fixed by the CurseForge file fingerprint specification
/// (<https://docs.curseforge.com/rest-api/#get-fingerprints-matches>).
const CF_MURMUR2_SEED: u32 = 1;

/// Computes the CurseForge Murmur2 file fingerprint for raw file bytes.
///
/// Per CurseForge specification, ASCII whitespace bytes (`\t` = 9, `\n` = 10,
/// `\r` = 13, `' '` = 32) are stripped before hashing with seed `1`.
pub fn cf_fingerprint(bytes: &[u8]) -> u32 {
    let mut normalized = Vec::with_capacity(bytes.len());
    normalized.extend(
        bytes
            .iter()
            .copied()
            .filter(|&b| !matches!(b, 9 | 10 | 13 | 32)),
    );
    murmur2(&normalized, CF_MURMUR2_SEED)
}

/// Streaming variant of [`cf_fingerprint`] reading from any [`Read`] source.
pub fn cf_fingerprint_reader<R: Read>(mut reader: R) -> io::Result<u32> {
    let mut normalized = Vec::new();
    let mut buf = [0_u8; 8192];
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        normalized.extend(
            buf[..n]
                .iter()
                .copied()
                .filter(|&b| !matches!(b, 9 | 10 | 13 | 32)),
        );
    }
    Ok(murmur2(&normalized, CF_MURMUR2_SEED))
}
