use super::volume::{find_chunk, read_u16_le, read_u32_le};

pub const TRANSPARENT: u8 = 0xFF;

#[derive(Clone, Debug)]
pub struct BitmapFrame {
    pub width: u16,
    pub height: u16,
    /// Row-major palette indices; `TRANSPARENT` (0xFF) means transparent pixel.
    pub pixels: Vec<u8>,
}

impl BitmapFrame {
    #[inline]
    pub fn get(&self, x: usize, y: usize) -> u8 {
        self.pixels[y * self.width as usize + x]
    }
}

#[derive(Clone, Debug)]
pub struct BitmapAsset {
    pub frames: Vec<BitmapFrame>,
}

impl BitmapAsset {
    /// Decode a Dynamix `.BMP` resource (`BMP:INF:`, `BMP:SCN:`, `BMP:OFF:`).
    /// Ported from `src/video/bmpfile.asm` and `src/video/packdraw.asm`.
    pub fn from_bytes(data: &[u8]) -> Result<Self, String> {
        let inf = find_chunk(data, "BMP:INF:").ok_or("Missing BMP:INF: chunk")?;
        let scn = find_chunk(data, "BMP:SCN:").ok_or("Missing BMP:SCN: chunk")?;
        let off = find_chunk(data, "BMP:OFF:").ok_or("Missing BMP:OFF: chunk")?;

        if inf.len() < 2 {
            return Err("BMP:INF: too short".into());
        }
        let count = read_u16_le(inf, 0).unwrap() as usize;
        let same_size = inf.len() < 2 + count * 4;
        let dims_count = if same_size { 1 } else { count };

        let mut frames = Vec::with_capacity(count);
        for i in 0..count {
            let wi = if dims_count == 1 { 0 } else { i };
            let w = read_u16_le(inf, 2 + wi * 2).ok_or("BMP:INF: width OOB")?;
            let h = read_u16_le(inf, 2 + dims_count * 2 + wi * 2).ok_or("BMP:INF: height OOB")?;
            let frame_off = read_u32_le(off, i * 4).ok_or("BMP:OFF: offset OOB")? as usize;
            if frame_off >= scn.len() {
                return Err(format!(
                    "BMP frame {} offset {} >= SCN len {}",
                    i,
                    frame_off,
                    scn.len()
                ));
            }
            let pixels = decode_scn_frame(&scn[frame_off..], w as usize, h as usize);
            frames.push(BitmapFrame {
                width: w,
                height: h,
                pixels,
            });
        }

        Ok(Self { frames })
    }
}

/// Decode one `BMP:SCN:` 4-bit scanline RLE frame starting at `src`.
/// Matches `src/video/packdraw.asm:_draw_packed_runs`.
fn decode_scn_frame(src: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut pixels = vec![TRANSPARENT; width * height];
    if src.is_empty() || width == 0 || height == 0 {
        return pixels;
    }

    let mut pos = 0usize;
    let base_color = src[pos];
    pos += 1;

    let mut x: i32 = 0;
    let mut y: i32 = 0;

    while pos < src.len() {
        let cmd = src[pos];
        pos += 1;
        if (cmd & 0x80) != 0 {
            if (cmd & 0x40) != 0 {
                // Literal nibble run: count = cmd & 0x3F
                let mut rem = (cmd & 0x3F) as usize;
                while rem > 0 && pos < src.len() {
                    let b = src[pos];
                    pos += 1;
                    let hi = (b >> 4).wrapping_add(base_color);
                    if y >= 0 && (y as usize) < height && x >= 0 && (x as usize) < width {
                        pixels[(y as usize) * width + (x as usize)] = hi;
                    }
                    x += 1;
                    rem -= 1;
                    if rem == 0 {
                        break;
                    }
                    let lo = (b & 0x0F).wrapping_add(base_color);
                    if y >= 0 && (y as usize) < height && x >= 0 && (x as usize) < width {
                        pixels[(y as usize) * width + (x as usize)] = lo;
                    }
                    x += 1;
                    rem -= 1;
                }
            } else {
                // Solid repeat run: count = cmd & 0x3F, color = next_byte + base_color
                let count = (cmd & 0x3F) as usize;
                if pos >= src.len() {
                    break;
                }
                let color = src[pos].wrapping_add(base_color);
                pos += 1;
                if y >= 0 && (y as usize) < height {
                    let row = (y as usize) * width;
                    for _ in 0..count {
                        if x >= 0 && (x as usize) < width {
                            pixels[row + (x as usize)] = color;
                        }
                        x += 1;
                    }
                } else {
                    x += count as i32;
                }
            }
        } else if (cmd & 0x40) != 0 {
            let skip = (cmd & 0x3F) as i32;
            if skip == 0 {
                // End of frame
                break;
            }
            x += skip;
        } else {
            // Newline: y += 1, x -= (cmd & 0x3F)
            let mut back = (cmd & 0x3F) as i32;
            y += 1;
            x -= back;
            // Optional extended rewind byte: if next byte has top 2 bits == 0 and low 6 != 0
            if pos < src.len() {
                let next = src[pos];
                if (next & 0xC0) == 0 {
                    let hi = (next & 0x3F) as i32;
                    if hi != 0 {
                        pos += 1;
                        back = hi << 6;
                        x -= back;
                    }
                }
            }
        }
    }

    pixels
}
