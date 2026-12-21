use super::decompress::decompress_stream;
use super::volume::{find_chunk, read_u16_le};

#[derive(Clone, Debug)]
pub struct ScreenImage {
    pub width: u16,
    pub height: u16,
    pub pixels: Vec<u8>,
}

impl ScreenImage {
    /// Decode a Dynamix `.SCR` resource (`SCR:DIM:`, `SCR:BIN:`).
    /// Matches `src/video/scrfile.asm`: decompresses LZW then expands 4-bit nibbles.
    pub fn from_bytes(data: &[u8]) -> Result<Self, String> {
        let (width, height) = if let Some(dim) = find_chunk(data, "SCR:DIM:") {
            let w = read_u16_le(dim, 0).unwrap_or(320);
            let h = read_u16_le(dim, 2).unwrap_or(200);
            (w, h)
        } else {
            (320, 200)
        };
        let bin = find_chunk(data, "SCR:BIN:").ok_or("Missing SCR:BIN: chunk")?;
        let packed = decompress_stream(bin)?;
        let total = width as usize * height as usize;
        let mut pixels = Vec::with_capacity(total);
        for &b in &packed {
            if pixels.len() >= total {
                break;
            }
            pixels.push((b >> 4) & 0x0F);
            if pixels.len() >= total {
                break;
            }
            pixels.push(b & 0x0F);
        }
        if pixels.len() < total {
            pixels.resize(total, 0);
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }
}
