use super::volume::find_chunk;

/// 256-entry RGBA8 palette converted from VGA 6-bit RGB (`PAL:VGA:`).
#[derive(Clone, Debug)]
pub struct Palette {
    pub colors: [[u8; 4]; 256],
}

impl Default for Palette {
    fn default() -> Self {
        Self::new_vga_default()
    }
}

impl Palette {
    pub fn new_vga_default() -> Self {
        let mut colors = [[0, 0, 0, 255]; 256];
        let base: [[u8; 3]; 16] = [
            [0, 0, 0],
            [156, 0, 255],
            [0, 162, 0],
            [121, 158, 255],
            [162, 0, 0],
            [0, 0, 0],
            [243, 178, 0],
            [194, 194, 194],
            [113, 113, 113],
            [0, 0, 239],
            [0, 255, 0],
            [154, 235, 251],
            [255, 24, 24],
            [146, 93, 61],
            [243, 243, 0],
            [255, 255, 255],
        ];
        for (i, rgb) in base.iter().enumerate() {
            colors[i] = [rgb[0], rgb[1], rgb[2], 255];
        }
        Self { colors }
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, String> {
        let vga = find_chunk(data, "PAL:VGA:").ok_or("Missing PAL:VGA: chunk")?;
        if vga.len() < 768 {
            return Err(format!("PAL:VGA: chunk too short: {} bytes", vga.len()));
        }
        let mut colors = [[0u8, 0, 0, 255]; 256];
        for i in 0..256 {
            let r6 = vga[i * 3].min(63) as u16;
            let g6 = vga[i * 3 + 1].min(63) as u16;
            let b6 = vga[i * 3 + 2].min(63) as u16;
            let r = ((r6 * 255 + 31) / 63) as u8;
            let g = ((g6 * 255 + 31) / 63) as u8;
            let b = ((b6 * 255 + 31) / 63) as u8;
            colors[i] = [r, g, b, 255];
        }
        Ok(Self { colors })
    }

    pub fn black() -> Self {
        Self {
            colors: [[0, 0, 0, 255]; 256],
        }
    }
}
