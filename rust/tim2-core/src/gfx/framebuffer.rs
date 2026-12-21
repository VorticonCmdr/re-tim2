use crate::res::anim::{
    AnimAsset, ANIM_BITMAP, ANIM_BOX, ANIM_LINE, ANIM_PLAY, ANIM_STOP, COMMAND_WORDS, END_FRAME,
};
use crate::res::bitmap::{BitmapAsset, BitmapFrame, TRANSPARENT};
use crate::res::font::FontAsset;
use crate::res::palette::Palette;
use crate::res::screen::ScreenImage;
use std::collections::HashMap;

pub const SCREEN_WIDTH: usize = 640;
pub const SCREEN_HEIGHT: usize = 480;
pub const ENHANCED_WIDTH: usize = 640;
pub const ENHANCED_HEIGHT: usize = 400;

#[derive(Clone, Debug)]
pub enum SoundEvent {
    PlaySfx(u32),
    StopSfx(u32),
    StopAll,
}

/// 640x480 indexed VGA software framebuffer with clipping, drawing primitives,
/// bitmap blitting, animation playback, and bitmap font rendering.
pub struct Framebuffer {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
    pub palette: Palette,
    pub port_enabled: bool,
    pub port_left: i32,
    pub port_top: i32,
    pub port_right: i32,
    pub port_bottom: i32,
    pub pen_color: u8,
    pub fill_color: u8,
    pub fill_style: u8,
    pub sound_queue: Vec<SoundEvent>,
}

impl Default for Framebuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl Framebuffer {
    pub fn new() -> Self {
        Self::new_sized(SCREEN_WIDTH, SCREEN_HEIGHT)
    }

    pub fn new_sized(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![0; width * height],
            palette: Palette::default(),
            port_enabled: false,
            port_left: 0,
            port_top: 0,
            port_right: width.saturating_sub(1) as i32,
            port_bottom: height.saturating_sub(1) as i32,
            pen_color: 15,
            fill_color: 0,
            fill_style: 1,
            sound_queue: Vec::new(),
        }
    }

    pub fn resize(&mut self, width: usize, height: usize) {
        if self.width == width && self.height == height {
            return;
        }
        self.width = width;
        self.height = height;
        self.pixels.resize(width * height, 0);
        self.reset_clip();
    }

    pub fn set_clip(&mut self, left: i32, top: i32, right: i32, bottom: i32) {
        self.port_enabled = true;
        self.port_left = left.max(0);
        self.port_top = top.max(0);
        self.port_right = right.min(self.width.saturating_sub(1) as i32);
        self.port_bottom = bottom.min(self.height.saturating_sub(1) as i32);
    }

    pub fn reset_clip(&mut self) {
        self.port_enabled = false;
        self.port_left = 0;
        self.port_top = 0;
        self.port_right = self.width.saturating_sub(1) as i32;
        self.port_bottom = self.height.saturating_sub(1) as i32;
    }

    #[inline]
    pub fn clear(&mut self, color: u8) {
        self.pixels.fill(color);
    }

    #[inline]
    pub fn put_pixel(&mut self, x: i32, y: i32, color: u8) {
        if self.port_enabled {
            if x < self.port_left || x > self.port_right || y < self.port_top || y > self.port_bottom {
                return;
            }
        } else if x < 0 || x >= self.width as i32 || y < 0 || y >= self.height as i32 {
            return;
        }
        self.pixels[y as usize * self.width + x as usize] = color;
    }

    pub fn fill_box(&mut self, x: i32, y: i32, w: i32, h: i32, color: u8) {
        if w <= 0 || h <= 0 {
            return;
        }
        let mut x0 = x;
        let mut y0 = y;
        let mut x1 = x + w - 1;
        let mut y1 = y + h - 1;
        let (cl, ct, cr, cb) = if self.port_enabled {
            (self.port_left, self.port_top, self.port_right, self.port_bottom)
        } else {
            (0, 0, self.width.saturating_sub(1) as i32, self.height.saturating_sub(1) as i32)
        };
        if x0 < cl { x0 = cl; }
        if y0 < ct { y0 = ct; }
        if x1 > cr { x1 = cr; }
        if y1 > cb { y1 = cb; }
        if x0 > x1 || y0 > y1 {
            return;
        }
        for py in y0..=y1 {
            let row = py as usize * self.width;
            for px in x0..=x1 {
                self.pixels[row + px as usize] = color;
            }
        }
    }

    pub fn fill_rect_outlined(&mut self, x: i32, y: i32, w: i32, h: i32, fill: u8, border: u8) {
        self.fill_box(x, y, w, h, fill);
        self.draw_rect_outline(x, y, w, h, border);
    }

    pub fn draw_rect_outline(&mut self, x: i32, y: i32, w: i32, h: i32, color: u8) {
        if w <= 0 || h <= 0 {
            return;
        }
        let x2 = x + w - 1;
        let y2 = y + h - 1;
        self.video_line(x, y, x2, y, color);
        self.video_line(x, y2, x2, y2, color);
        self.video_line(x, y, x, y2, color);
        self.video_line(x2, y, x2, y2, color);
    }

    /// 3D beveled box matching DOS TIM2 panel styling.
    pub fn draw_bevel_box(&mut self, x: i32, y: i32, w: i32, h: i32, fill: u8, hi: u8, lo: u8) {
        if w <= 2 || h <= 2 {
            self.fill_box(x, y, w, h, fill);
            return;
        }
        self.fill_box(x, y, w, h, fill);
        let x2 = x + w - 1;
        let y2 = y + h - 1;
        self.video_line(x, y, x2, y, hi);
        self.video_line(x, y, x, y2, hi);
        self.video_line(x, y2, x2, y2, lo);
        self.video_line(x2, y, x2, y2, lo);
    }

    pub fn stipple_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u8) {
        let (cl, ct, cr, cb) = if self.port_enabled {
            (self.port_left, self.port_top, self.port_right, self.port_bottom)
        } else {
            (0, 0, self.width.saturating_sub(1) as i32, self.height.saturating_sub(1) as i32)
        };
        let x0 = x.max(cl);
        let y0 = y.max(ct);
        let x1 = (x + w - 1).min(cr);
        let y1 = (y + h - 1).min(cb);
        for py in y0..=y1 {
            let row = py as usize * self.width;
            for px in x0..=x1 {
                if ((px + py) & 1) == 0 {
                    self.pixels[row + px as usize] = color;
                }
            }
        }
    }

    pub fn draw_border_style(&mut self, x: i32, y: i32, w: i32, h: i32, style: i32) {
        let (c1, c2) = match style {
            0 => (15, 0),
            1 => (14, 6),
            2 => (12, 4),
            3 => (11, 9),
            _ => (15, 8),
        };
        self.draw_rect_outline(x + 1, y + 1, w, h, c2);
        self.draw_rect_outline(x, y, w, h, c1);
    }

    /// Animated marching-ants selection border matching `src/handles.c:draw_border`.
    pub fn draw_marching_border(&mut self, x: i32, y: i32, w: i32, h: i32, phase: i32, style: i32) {
        if w <= 1 || h <= 1 {
            return;
        }
        let (c1, c2) = match style {
            0 => (15, 0),
            1 => (14, 6),
            2 => (12, 4),
            _ => (11, 9),
        };
        let p = phase & 3;
        let x2 = x + w - 1;
        let y2 = y + h - 1;
        for px in x..=x2 {
            let on = ((px + p) & 3) < 2;
            self.put_pixel(px, y, if on { c1 } else { c2 });
            let on_b = ((px - p) & 3) < 2;
            self.put_pixel(px, y2, if on_b { c1 } else { c2 });
        }
        for py in y..=y2 {
            let on = ((py - p) & 3) < 2;
            self.put_pixel(x, py, if on { c1 } else { c2 });
            let on_r = ((py + p) & 3) < 2;
            self.put_pixel(x2, py, if on_r { c1 } else { c2 });
        }
    }

    /// Bresenham line drawing.
    pub fn video_line(&mut self, mut x0: i32, mut y0: i32, x1: i32, y1: i32, color: u8) {
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        let mut guard = 0;
        loop {
            self.put_pixel(x0, y0, color);
            if (x0 == x1 && y0 == y1) || guard > 4096 {
                break;
            }
            guard += 1;
            let e2 = err * 2;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }

    /// Ported from `src/sprites.c:stroke_line` (3-pixel shaded cord/belt/rope).
    pub fn stroke_line(&mut self, x1: i32, y1: i32, x2: i32, y2: i32, style_color: u8) {
        let (light, center, dark) = match style_color {
            0x86 => (6, 14, 13),
            0x85 => (8, 7, 5),
            0x84 => (7, 8, 5),
            0x87 => (4, 12, 5),
            0x88 => (2, 10, 5),
            c => (c, c, c),
        };
        if (x1 - x2).abs() < (y1 - y2).abs() {
            self.video_line(x1 - 1, y1, x2 - 1, y2, light);
            self.video_line(x1 + 1, y1, x2 + 1, y2, dark);
        } else {
            self.video_line(x1, y1 - 1, x2, y2 - 1, light);
            self.video_line(x1, y1 + 1, x2, y2 + 1, dark);
        }
        self.video_line(x1, y1, x2, y2, center);
    }

    /// Ported from `src/sprites.c:stroke_curve` (quadratic Bezier rope/wire sag).
    #[allow(clippy::too_many_arguments)]
    pub fn stroke_curve(
        &mut self,
        color: u8,
        bits: u32,
        x0: i64,
        x1: i64,
        x2: i64,
        y0: i64,
        y1: i64,
        y2: i64,
    ) {
        let ax = x2 + x0 - 2 * x1;
        let ay = y2 + y0 - 2 * y1;
        let bx = (x1 - x0) << (bits + 1);
        let by = (y1 - y0) << (bits + 1);
        let shift = bits * 2;
        let mut x = x0 << shift;
        let mut y = y0 << shift;
        let steps = 1i64 << bits;
        let mut x1p = (x >> shift) as i32;
        let mut y1p = (y >> shift) as i32;
        for i in 0..=steps {
            let x2p = (x >> shift) as i32;
            let y2p = (y >> shift) as i32;
            if x1p != x2p || y1p != y2p {
                self.stroke_line(x1p, y1p, x2p, y2p, color);
                x1p = x2p;
                y1p = y2p;
            }
            x += ax * (2 * i + 1) + bx;
            y += ay * (2 * i + 1) + by;
        }
    }

    pub fn draw_rope_line(&mut self, x1: i32, y1: i32, x2: i32, y2: i32, slack: i32, color: u8) {
        if slack > 4 {
            let mx = (x1 + x2) / 2;
            let my = (y1 + y2) / 2 + slack;
            self.stroke_curve(color, 4, x1 as i64, mx as i64, x2 as i64, y1 as i64, my as i64, y2 as i64);
        } else {
            self.stroke_line(x1, y1, x2, y2, color);
        }
    }

    pub fn blit_screen(&mut self, scr: &ScreenImage, ox: i32, oy: i32) {
        let w = scr.width as i32;
        let h = scr.height as i32;
        for sy in 0..h {
            let dy = oy + sy;
            if dy < 0 || dy >= self.height as i32 {
                continue;
            }
            let src_row = sy as usize * scr.width as usize;
            let dst_row = dy as usize * self.width;
            for sx in 0..w {
                let dx = ox + sx;
                if dx < 0 || dx >= self.width as i32 {
                    continue;
                }
                self.pixels[dst_row + dx as usize] = scr.pixels[src_row + sx as usize];
            }
        }
    }

    /// Blit a decoded `BitmapFrame` with optional flip (`flip & 2` = H, `flip & 1` = V).
    pub fn blit_bitmap(&mut self, bmp: &BitmapFrame, x: i32, y: i32, flip: u8) {
        let w = bmp.width as i32;
        let h = bmp.height as i32;
        let flip_h = (flip & 2) != 0;
        let flip_v = (flip & 1) != 0;
        let (cl, ct, cr, cb) = if self.port_enabled {
            (self.port_left, self.port_top, self.port_right, self.port_bottom)
        } else {
            (0, 0, self.width.saturating_sub(1) as i32, self.height.saturating_sub(1) as i32)
        };
        if x > cr || x + w <= cl || y > cb || y + h <= ct {
            return;
        }
        for sy in 0..h {
            let dy = y + if flip_v { h - 1 - sy } else { sy };
            if dy < ct || dy > cb {
                continue;
            }
            let srow = sy as usize * bmp.width as usize;
            let drow = dy as usize * self.width;
            for sx in 0..w {
                let dx = x + if flip_h { w - 1 - sx } else { sx };
                if dx < cl || dx > cr {
                    continue;
                }
                let px = bmp.pixels[srow + sx as usize];
                if px != TRANSPARENT {
                    self.pixels[drow + dx as usize] = px;
                }
            }
        }
    }

    /// Tile a bitmap across a region (matching `src/backdrop.c`).
    pub fn draw_backdrop(
        &mut self,
        tile: &BitmapFrame,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        offset_x: i32,
        offset_y: i32,
    ) {
        let w = tile.width as i32;
        let h = tile.height as i32;
        if w <= 0 || h <= 0 {
            return;
        }
        let saved = (
            self.port_enabled,
            self.port_left,
            self.port_top,
            self.port_right,
            self.port_bottom,
        );
        self.set_clip(x0, y0, x1, y1);
        let mut py = offset_y;
        while py < y1 + 1 {
            let mut px = offset_x;
            while px < x1 + 1 {
                self.blit_bitmap(tile, px, py, 0);
                px += w;
            }
            py += h;
        }
        self.port_enabled = saved.0;
        self.port_left = saved.1;
        self.port_top = saved.2;
        self.port_right = saved.3;
        self.port_bottom = saved.4;
    }

    /// Draw one frame of an `AnimAsset` (ported from `src/anim.c` and `src/animdraw.c`).
    pub fn draw_anim(
        &mut self,
        anim: &AnimAsset,
        bitmaps: &HashMap<String, BitmapAsset>,
        index: usize,
        x: i32,
        y: i32,
        flip: u8,
        emit_audio: bool,
    ) -> bool {
        let frame = match anim.frame_at(index) {
            Some(f) => f,
            None => return false,
        };
        let left = x + if (flip & 2) != 0 {
            anim.width as i32 - frame.x as i32 - frame.w as i32
        } else {
            frame.x as i32
        };
        let top = y + if (flip & 1) != 0 {
            anim.height as i32 - frame.y as i32 - frame.h as i32
        } else {
            frame.y as i32
        };

        let mut ci = frame.cmd_offset;
        let mut guard = 0usize;
        while ci < anim.commands.len() && guard < 256 {
            guard += 1;
            let op = anim.commands[ci];
            if op == END_FRAME {
                break;
            }
            let step = COMMAND_WORDS.get(op as usize).copied().unwrap_or(1);
            if ci + step > anim.commands.len() {
                break;
            }
            match op {
                ANIM_BITMAP => {
                    let bmp_id = anim.commands[ci + 1] as usize;
                    let bmp_frame = anim.commands[ci + 2] as usize;
                    let cx = anim.commands[ci + 3] as i32;
                    let cy = anim.commands[ci + 4] as i32;
                    let cflip = (anim.commands[ci + 5] as u8) ^ flip;
                    if let Some(bname) = anim.bitmap_name(bmp_id) {
                        if let Some(asset) = bitmaps.get(&bname.to_ascii_uppercase()) {
                            if let Some(bf) = asset.frames.get(bmp_frame) {
                                let dx = if (flip & 2) != 0 {
                                    frame.w as i32 - cx - bf.width as i32
                                } else {
                                    cx
                                };
                                let dy = if (flip & 1) != 0 {
                                    frame.h as i32 - cy - bf.height as i32
                                } else {
                                    cy
                                };
                                self.blit_bitmap(bf, left + dx, top + dy, cflip);
                            }
                        }
                    }
                }
                ANIM_BOX => {
                    let bx = anim.commands[ci + 1] as i32;
                    let by = anim.commands[ci + 2] as i32;
                    let bw = anim.commands[ci + 3] as i32;
                    let bh = anim.commands[ci + 4] as i32;
                    let pen = (anim.commands[ci + 5] & 0xFF) as u8;
                    let fill_word = anim.commands[ci + 6] as u16;
                    let fill = (fill_word & 0xFF) as u8;
                    let filled = (fill_word & 0x8000) != 0;
                    let dx = if (flip & 2) != 0 { frame.w as i32 - bx - bw } else { bx };
                    let dy = if (flip & 1) != 0 { frame.h as i32 - by - bh } else { by };
                    if filled {
                        self.fill_rect_outlined(left + dx, top + dy, bw, bh, fill, pen);
                    } else {
                        self.draw_rect_outline(left + dx, top + dy, bw, bh, pen);
                    }
                }
                ANIM_LINE => {
                    let mut x1 = anim.commands[ci + 1] as i32;
                    let mut y1 = anim.commands[ci + 2] as i32;
                    let mut x2 = anim.commands[ci + 3] as i32;
                    let mut y2 = anim.commands[ci + 4] as i32;
                    let pen = (anim.commands[ci + 5] & 0xFF) as u8;
                    if (flip & 2) != 0 {
                        x1 = frame.w as i32 - x1;
                        x2 = frame.w as i32 - x2;
                    }
                    if (flip & 1) != 0 {
                        y1 = frame.h as i32 - y1;
                        y2 = frame.h as i32 - y2;
                    }
                    self.video_line(left + x1, top + y1, left + x2, top + y2, pen);
                }
                ANIM_PLAY => {
                    if emit_audio {
                        let id = anim.commands[ci + 1] as u16 as u32;
                        if id > 0 {
                            self.sound_queue.push(SoundEvent::PlaySfx(id));
                        }
                    }
                }
                ANIM_STOP => {
                    if emit_audio {
                        let id = anim.commands[ci + 1] as u16 as u32;
                        self.sound_queue.push(SoundEvent::StopSfx(id));
                    }
                }
                _ => {}
            }
            ci += step;
        }
        true
    }

    pub fn draw_text(&mut self, font: &FontAsset, text: &str, mut x: i32, y: i32, color: u8) {
        for ch in text.chars() {
            let mut plot = |dx: i32, dy: i32| {
                self.put_pixel(x + dx, y + dy, color);
            };
            let w = font.glyph_pixels(ch, &mut plot);
            x += w;
        }
    }

    pub fn draw_text_shadow(
        &mut self,
        font: &FontAsset,
        text: &str,
        x: i32,
        y: i32,
        color: u8,
        shadow: u8,
    ) {
        self.draw_text(font, text, x + 1, y + 1, shadow);
        self.draw_text(font, text, x, y, color);
    }

    /// Word-wrapped text box rendering inside `(x, y, w, h)`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_text_wrapped(
        &mut self,
        font: &FontAsset,
        text: &str,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        color: u8,
        shadow: Option<u8>,
        center_x: bool,
        center_y: bool,
    ) {
        let lines = wrap_text(font, text, w.max(8));
        let line_h = font.height as i32 + 1;
        let total_h = lines.len() as i32 * line_h;
        let mut cy = if center_y && total_h < h {
            y + (h - total_h) / 2
        } else {
            y
        };
        for line in lines {
            if cy + font.height as i32 > y + h + 2 {
                break;
            }
            let lw = font.measure_text(&line);
            let lx = if center_x { x + (w - lw) / 2 } else { x };
            if let Some(sh) = shadow {
                self.draw_text_shadow(font, &line, lx, cy, color, sh);
            } else {
                self.draw_text(font, &line, lx, cy, color);
            }
            cy += line_h;
        }
    }

    /// Convert the indexed buffer to RGBA8 bytes (`width * height * 4`).
    pub fn write_rgba(&self, out: &mut [u8]) {
        let pal = &self.palette.colors;
        let n = (self.width * self.height).min(out.len() / 4);
        for i in 0..n {
            let c = pal[self.pixels[i] as usize];
            let o = i * 4;
            out[o] = c[0];
            out[o + 1] = c[1];
            out[o + 2] = c[2];
            out[o + 3] = 255;
        }
    }

    /// Convert the indexed buffer to RGBA8 bytes treating `transparent_idx` as alpha `0`.
    pub fn write_rgba_transparent(&self, out: &mut [u8], transparent_idx: u8) {
        let pal = &self.palette.colors;
        let n = (self.width * self.height).min(out.len() / 4);
        for i in 0..n {
            let idx = self.pixels[i];
            let o = i * 4;
            if idx == transparent_idx {
                out[o] = 0;
                out[o + 1] = 0;
                out[o + 2] = 0;
                out[o + 3] = 0;
            } else {
                let c = pal[idx as usize];
                out[o] = c[0];
                out[o + 1] = c[1];
                out[o + 2] = c[2];
                out[o + 3] = 255;
            }
        }
    }
}

pub fn wrap_text(font: &FontAsset, text: &str, max_w: i32) -> Vec<String> {
    let mut lines = Vec::new();
    for para in text.split('\n') {
        let mut cur = String::new();
        for word in para.split_whitespace() {
            let candidate = if cur.is_empty() {
                word.to_string()
            } else {
                format!("{} {}", cur, word)
            };
            if !cur.is_empty() && font.measure_text(&candidate) > max_w {
                lines.push(cur);
                cur = word.to_string();
            } else {
                cur = candidate;
            }
        }
        lines.push(cur);
    }
    lines
}
