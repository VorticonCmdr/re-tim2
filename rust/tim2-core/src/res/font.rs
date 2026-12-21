use super::decompress::decompress_stream;
use super::volume::{find_chunk, read_u16_le};

#[derive(Clone, Debug)]
pub struct FontAsset {
    pub max_width: u8,
    pub height: u8,
    pub baseline: u8,
    pub first_char: u8,
    pub char_count: u8,
    pub glyph_offsets: Vec<u16>,
    pub glyph_widths: Vec<u8>,
    pub glyph_data: Vec<u8>,
}

impl FontAsset {
    /// Decode a Dynamix `.FNT` resource (`FNT:` chunk).
    /// Ported from `src/video/fontfile.asm` (marker `0xFF`, 1bpp MSB-first glyphs).
    pub fn from_bytes(data: &[u8]) -> Result<Self, String> {
        let fnt = find_chunk(data, "FNT:").ok_or("Missing FNT: chunk")?;
        if fnt.len() < 8 {
            return Err("FNT: chunk too short".into());
        }
        let marker = fnt[0];
        if marker != 0xFF && marker != 0xFD {
            return Err(format!("Unsupported FNT marker: 0x{:02X}", marker));
        }
        let max_width = fnt[1];
        let height = fnt[2];
        let baseline = fnt[3];
        let first_char = fnt[4];
        let char_count = fnt[5];
        let expected_size = read_u16_le(fnt, 6).unwrap() as usize;

        let raw = decompress_stream(&fnt[8..])?;
        if raw.len() < expected_size.min(char_count as usize * 3) {
            return Err(format!(
                "FNT: decompressed too short: {} < {}",
                raw.len(),
                char_count as usize * 3
            ));
        }
        let cc = char_count as usize;
        let mut glyph_offsets = Vec::with_capacity(cc);
        for i in 0..cc {
            glyph_offsets.push(read_u16_le(&raw, i * 2).unwrap_or(0));
        }
        let widths_off = cc * 2;
        let glyph_widths = raw[widths_off..widths_off + cc].to_vec();
        let data_off = widths_off + cc;
        let glyph_data = raw[data_off..].to_vec();

        Ok(Self {
            max_width,
            height,
            baseline,
            first_char,
            char_count,
            glyph_offsets,
            glyph_widths,
            glyph_data,
        })
    }

    pub fn char_width(&self, ch: char) -> u8 {
        let code = ch as u32;
        if code < self.first_char as u32 {
            return 0;
        }
        let idx = (code - self.first_char as u32) as usize;
        if idx >= self.char_count as usize {
            return 0;
        }
        self.glyph_widths[idx]
    }

    pub fn measure_text(&self, text: &str) -> i32 {
        text.chars().map(|c| self.char_width(c) as i32).sum()
    }

    /// Iterate set pixels `(dx, dy)` of a glyph. Matches `src/video/fontdraw.asm`
    /// where each row starts byte-aligned (bit `0x80` reset at start of each row).
    pub fn glyph_pixels<F: FnMut(i32, i32)>(&self, ch: char, mut plot: F) -> i32 {
        let code = ch as u32;
        if code < self.first_char as u32 {
            return 0;
        }
        let idx = (code - self.first_char as u32) as usize;
        if idx >= self.char_count as usize {
            return 0;
        }
        let w = self.glyph_widths[idx] as i32;
        if w <= 0 {
            return 0;
        }
        let row_bytes = ((w + 7) / 8) as usize;
        let base = self.glyph_offsets[idx] as usize;
        for dy in 0..self.height as usize {
            let row_start = base + dy * row_bytes;
            for dx in 0..w as usize {
                let byte_i = row_start + (dx >> 3);
                if byte_i >= self.glyph_data.len() {
                    break;
                }
                let mask = 0x80u8 >> (dx & 7);
                if (self.glyph_data[byte_i] & mask) != 0 {
                    plot(dx as i32, dy as i32);
                }
            }
        }
        w
    }
}
