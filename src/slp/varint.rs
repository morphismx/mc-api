use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::error::{Error, Result};

/// Maximum accepted Minecraft SLP frame length (4 MiB).
pub const MAX_PACKET_LEN: usize = 4 * 1024 * 1024;

#[derive(Default)]
struct VarIntDecoder {
    num_read: usize,
    result: u32,
}

impl VarIntDecoder {
    fn push(&mut self, byte: u8) -> Result<Option<i32>> {
        if self.num_read >= 5 || (self.num_read == 4 && (byte & 0x70) != 0) {
            return Err(Error::MalformedVarInt);
        }
        self.result |= u32::from(byte & 0x7F) << (7 * self.num_read);
        self.num_read += 1;
        if (byte & 0x80) == 0 {
            Ok(Some(self.result as i32))
        } else {
            Ok(None)
        }
    }
}

/// Encodes `value` as a Minecraft VarInt (LEB128 up to 5 bytes) into `out`.
pub fn write_varint_to_vec(value: i32, out: &mut Vec<u8>) {
    let mut u = value as u32;
    loop {
        if (u & !0x7F) == 0 {
            out.push(u as u8);
            return;
        }
        out.push(((u & 0x7F) | 0x80) as u8);
        u >>= 7;
    }
}

/// Encodes a Minecraft UTF-8 string prefixed by its VarInt byte length.
pub fn write_mc_string(s: &str, out: &mut Vec<u8>) {
    write_varint_to_vec(s.len() as i32, out);
    out.extend_from_slice(s.as_bytes());
}

/// Reads a VarInt (LEB128, max 5 bytes / 32 bits) from an async reader per
/// <https://minecraft.wiki/w/Java_Edition_protocol/Packets#VarInt_and_VarLong>.
pub async fn read_varint<R: AsyncRead + Unpin>(reader: &mut R) -> Result<i32> {
    let mut dec = VarIntDecoder::default();
    loop {
        let byte = reader.read_u8().await?;
        if let Some(value) = dec.push(byte)? {
            return Ok(value);
        }
    }
}

/// Reads a VarInt from an in-memory byte slice, returning `(value, bytes_consumed)`.
pub fn decode_varint(slice: &[u8]) -> Result<(i32, usize)> {
    let mut dec = VarIntDecoder::default();
    for &byte in slice {
        if let Some(value) = dec.push(byte)? {
            return Ok((value, dec.num_read));
        }
    }
    Err(Error::MalformedVarInt)
}

/// Writes a length-prefixed Minecraft packet (`[VarInt len][payload]`).
pub async fn write_packet<W: AsyncWrite + Unpin>(writer: &mut W, payload: &[u8]) -> Result<()> {
    let mut frame = Vec::with_capacity(5 + payload.len());
    write_varint_to_vec(payload.len() as i32, &mut frame);
    frame.extend_from_slice(payload);
    writer.write_all(&frame).await?;
    writer.flush().await?;
    Ok(())
}

/// Reads a length-prefixed Minecraft packet and returns its payload bytes.
pub async fn read_packet<R: AsyncRead + Unpin>(reader: &mut R) -> Result<Vec<u8>> {
    let len = read_varint(reader).await?;
    if len < 0 {
        return Err(Error::MalformedVarInt);
    }
    let len_usize = len as usize;
    if len_usize > MAX_PACKET_LEN {
        return Err(Error::FrameTooLarge(len_usize));
    }
    let mut buf = vec![0_u8; len_usize];
    reader.read_exact(&mut buf).await?;
    Ok(buf)
}
