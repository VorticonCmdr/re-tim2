/// Binary `.REC` input stream recorder/replayer and IFF/ILBM screenshot encoder.
/// Ported from `src/record.c`, `src/replay.c`, `src/ilbm.c`, `src/snapshot.c`, and `src/capture.c`.

use crate::gfx::framebuffer::{Framebuffer, SCREEN_HEIGHT, SCREEN_WIDTH};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InputSnapshot {
    pub buttons: u16,
    pub other_buttons: u16,
    pub mouse_x: u16,
    pub mouse_y: u16,
    pub key_down: u16,
    pub modifiers: u16,
    pub pointer_x: u16,
    pub pointer_y: u16,
    pub restrict_mouse: bool,
}

/// Records delta-encoded `.REC` streams matching `src/record.c`.
#[derive(Clone, Debug, Default)]
pub struct RecRecorder {
    pub active: bool,
    first: bool,
    prev: InputSnapshot,
    bytes: Vec<u8>,
}

impl RecRecorder {
    pub fn start(&mut self) {
        self.active = true;
        self.first = true;
        self.prev = InputSnapshot::default();
        self.bytes.clear();
    }

    pub fn stop(&mut self) -> Vec<u8> {
        self.active = false;
        std::mem::take(&mut self.bytes)
    }

    pub fn record_frame(&mut self, cur: InputSnapshot) {
        if !self.active {
            return;
        }
        let mut mask: u16 = if self.first { 0xFFFF } else { 0 };
        let fields = [
            (0x01u16, self.prev.buttons, cur.buttons),
            (0x02, self.prev.other_buttons, cur.other_buttons),
            (0x04, self.prev.mouse_x, cur.mouse_x),
            (0x08, self.prev.mouse_y, cur.mouse_y),
            (0x10, self.prev.key_down, cur.key_down),
            (0x20, self.prev.modifiers, cur.modifiers),
            (0x40, self.prev.pointer_x, cur.pointer_x),
            (0x80, self.prev.pointer_y, cur.pointer_y),
        ];
        for (bit, a, b) in fields {
            if a != b {
                mask |= bit;
            }
        }
        if cur.restrict_mouse {
            mask |= 0x0100;
        } else {
            mask &= !0x0100;
        }
        self.bytes.extend_from_slice(&mask.to_le_bytes());
        for (bit, _, val) in fields {
            if (mask & bit) != 0 {
                self.bytes.extend_from_slice(&val.to_le_bytes());
            }
        }
        self.prev = cur;
        self.first = false;
    }
}

/// Plays back delta-encoded `.REC` streams (including original `TOUR1..6.REC`) matching `src/replay.c`.
#[derive(Clone, Debug)]
pub struct RecPlayer {
    data: Vec<u8>,
    pos: usize,
    pub state: InputSnapshot,
    pub finished: bool,
}

impl RecPlayer {
    pub fn from_bytes(data: Vec<u8>) -> Self {
        Self {
            data,
            pos: 0,
            state: InputSnapshot::default(),
            finished: false,
        }
    }

    pub fn next_frame(&mut self) -> Option<InputSnapshot> {
        if self.finished || self.pos + 2 > self.data.len() {
            self.finished = true;
            return None;
        }
        let mask = u16::from_le_bytes([self.data[self.pos], self.data[self.pos + 1]]);
        self.pos += 2;
        let mut read_u16 = || -> Option<u16> {
            if self.pos + 2 > self.data.len() {
                return None;
            }
            let v = u16::from_le_bytes([self.data[self.pos], self.data[self.pos + 1]]);
            self.pos += 2;
            Some(v)
        };
        if (mask & 0x01) != 0 { self.state.buttons = read_u16()?; }
        if (mask & 0x02) != 0 { self.state.other_buttons = read_u16()?; }
        if (mask & 0x04) != 0 { self.state.mouse_x = read_u16()?; }
        if (mask & 0x08) != 0 { self.state.mouse_y = read_u16()?; }
        if (mask & 0x10) != 0 { self.state.key_down = read_u16()?; }
        if (mask & 0x20) != 0 { self.state.modifiers = read_u16()?; }
        if (mask & 0x40) != 0 { self.state.pointer_x = read_u16()?; }
        if (mask & 0x80) != 0 { self.state.pointer_y = read_u16()?; }
        self.state.restrict_mouse = (mask & 0x0100) != 0;
        Some(self.state)
    }

    pub fn frames_remaining_estimate(&self) -> usize {
        self.data.len().saturating_sub(self.pos) / 2
    }
}

/// Capture raw indexed pixels of the framebuffer (`src/capture.c:capture_screen`).
pub fn capture_screen(fb: &Framebuffer) -> Vec<u8> {
    fb.pixels.clone()
}

/// Encode the 640×480 indexed framebuffer as an uncompressed 8-plane IFF/ILBM (`.LBM`)
/// file matching `src/ilbm.c` (big-endian IFF chunks: `FORM`, `ILBM`, `BMHD`, `CMAP`, `BODY`).
pub fn encode_ilbm(fb: &Framebuffer) -> Vec<u8> {
    let w = SCREEN_WIDTH;
    let h = SCREEN_HEIGHT;
    let planes: usize = 8;
    let colors: usize = 256;
    let row_bytes = w / 8; // 80 bytes per plane per row
    let body_size = (row_bytes * planes * h) as u32;
    let cmap_size = (colors * 3) as u32;
    let form_size = 4 + (8 + 20) + (8 + cmap_size) + (8 + body_size);

    let mut out = Vec::with_capacity(form_size as usize + 8);
    out.extend_from_slice(b"FORM");
    out.extend_from_slice(&form_size.to_be_bytes());
    out.extend_from_slice(b"ILBM");

    // BMHD chunk (20 bytes).
    out.extend_from_slice(b"BMHD");
    out.extend_from_slice(&20u32.to_be_bytes());
    out.extend_from_slice(&(w as u16).to_be_bytes());
    out.extend_from_slice(&(h as u16).to_be_bytes());
    out.extend_from_slice(&0i16.to_be_bytes()); // x
    out.extend_from_slice(&0i16.to_be_bytes()); // y
    out.push(planes as u8);
    out.push(0); // masking
    out.push(0); // compression (0 = uncompressed)
    out.push(0); // pad
    out.extend_from_slice(&0u16.to_be_bytes()); // transparentColor
    out.push(1); // xAspect
    out.push(1); // yAspect
    out.extend_from_slice(&(w as u16).to_be_bytes()); // pageWidth
    out.extend_from_slice(&(h as u16).to_be_bytes()); // pageHeight

    // CMAP chunk (256 * 3 bytes, RGB 0..255).
    out.extend_from_slice(b"CMAP");
    out.extend_from_slice(&cmap_size.to_be_bytes());
    for i in 0..colors {
        let rgb = fb.palette.colors[i];
        out.push(rgb[0]);
        out.push(rgb[1]);
        out.push(rgb[2]);
    }

    // BODY chunk (interleaved bitplanes per scanline, MSB = leftmost pixel).
    out.extend_from_slice(b"BODY");
    out.extend_from_slice(&body_size.to_be_bytes());
    let mut plane_row = vec![0u8; row_bytes];
    for y in 0..h {
        let src_row = &fb.pixels[y * w..(y + 1) * w];
        for plane in 0..planes {
            let bit_mask = 1u8 << plane;
            for bx in 0..row_bytes {
                let mut byte = 0u8;
                let base = bx * 8;
                for b in 0..8 {
                    if (src_row[base + b] & bit_mask) != 0 {
                        byte |= 0x80u8 >> b;
                    }
                }
                plane_row[bx] = byte;
            }
            out.extend_from_slice(&plane_row);
        }
    }
    out
}
