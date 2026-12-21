use super::volume::{find_chunk, read_i16_le, read_u16_le};

/// Command word lengths matching `src/animcmd.h` and `src/animsize.c`.
pub const END_FRAME: i16 = 0;
pub const END_ANIMATION: i16 = 1;
pub const ANIM_BITMAP: i16 = 2;
pub const ANIM_BOX: i16 = 3;
pub const ANIM_LINE: i16 = 4;
pub const ANIM_PLAY: i16 = 5;
pub const ANIM_STOP: i16 = 6;

pub const COMMAND_WORDS: [usize; 7] = [1, 1, 6, 7, 6, 2, 2];

#[derive(Clone, Debug)]
pub struct AnimFrame {
    pub x: i16,
    pub y: i16,
    pub w: i16,
    pub h: i16,
    pub cmd_offset: usize,
}

#[derive(Clone, Debug)]
pub struct AnimTag {
    pub frame: u16,
    pub id: u16,
}

#[derive(Clone, Debug)]
pub struct AnimAsset {
    pub order: Vec<u16>,
    pub frames: Vec<AnimFrame>,
    pub tags: Vec<AnimTag>,
    pub commands: Vec<i16>,
    pub bitmap_names: Vec<String>,
    pub width: i16,
    pub height: i16,
}

impl AnimAsset {
    /// Parse a Dynamix `.ANM` resource (`ANM:` and optional `TAG:` chunks).
    /// Ported from `src/anim.c`, `src/animread.c`, `src/tags.c`.
    pub fn from_bytes(data: &[u8]) -> Result<Self, String> {
        let anm = find_chunk(data, "ANM:").ok_or("Missing ANM: chunk")?;
        if anm.len() < 16 || anm[0] != b'T' || anm[1] != b'B' {
            return Err("Invalid ANM: TB header".into());
        }
        let version = read_u16_le(anm, 2).unwrap();
        if version > 1001 {
            return Err(format!("Unsupported ANM version: {}", version));
        }
        let orders_n = read_u16_le(anm, 4).unwrap() as usize;
        let frames_n = read_u16_le(anm, 6).unwrap() as usize;
        let tags_n = read_u16_le(anm, 8).unwrap() as usize;
        let cmd_bytes = read_u16_le(anm, 10).unwrap() as usize;
        let width = read_i16_le(anm, 12).unwrap();
        let height = read_i16_le(anm, 14).unwrap();

        let mut pos = 16usize;
        let mut order = Vec::with_capacity(orders_n);
        for _ in 0..orders_n {
            order.push(read_u16_le(anm, pos).ok_or("ANM order OOB")?);
            pos += 2;
        }
        let mut frames = Vec::with_capacity(frames_n);
        for _ in 0..frames_n {
            let x = read_i16_le(anm, pos).ok_or("ANM frame OOB")?;
            let y = read_i16_le(anm, pos + 2).ok_or("ANM frame OOB")?;
            let w = read_i16_le(anm, pos + 4).ok_or("ANM frame OOB")?;
            let h = read_i16_le(anm, pos + 6).ok_or("ANM frame OOB")?;
            let cmd_offset = read_u16_le(anm, pos + 8).ok_or("ANM frame OOB")? as usize;
            pos += 10;
            frames.push(AnimFrame {
                x,
                y,
                w,
                h,
                cmd_offset,
            });
        }
        let mut tags = Vec::with_capacity(tags_n);
        for _ in 0..tags_n {
            let frame = read_u16_le(anm, pos).ok_or("ANM tag OOB")?;
            let id = read_u16_le(anm, pos + 2).ok_or("ANM tag OOB")?;
            pos += 4;
            tags.push(AnimTag { frame, id });
        }
        let cmd_words = cmd_bytes / 2;
        let mut commands = Vec::with_capacity(cmd_words);
        for _ in 0..cmd_words {
            commands.push(read_i16_le(anm, pos).unwrap_or(0));
            pos += 2;
        }

        let bitmap_names = if let Some(tag_chunk) = find_chunk(data, "TAG:") {
            parse_tag_chunk(tag_chunk)
        } else {
            Vec::new()
        };

        Ok(Self {
            order,
            frames,
            tags,
            commands,
            bitmap_names,
            width,
            height,
        })
    }

    pub fn count(&self) -> usize {
        if !self.order.is_empty() {
            self.order.len()
        } else {
            self.frames.len()
        }
    }

    pub fn frame_at(&self, index: usize) -> Option<&AnimFrame> {
        let count = self.count();
        if count == 0 || index >= count {
            return None;
        }
        let fi = if !self.order.is_empty() {
            self.order[index] as usize
        } else {
            index
        };
        self.frames.get(fi)
    }

    /// Matching `src/anim.c:anim_start`.
    pub fn anim_start(&self, tag_id: i32) -> i32 {
        if tag_id == -1 {
            return self.count() as i32;
        }
        for t in &self.tags {
            if t.id as i32 == tag_id {
                return t.frame as i32;
            }
        }
        0
    }

    /// Matching `src/anim.c:frame_end`.
    /// Returns tag id if a tag ends at `index`, 0 otherwise, or -1 if out of bounds.
    pub fn frame_end(&self, index: i32) -> i32 {
        if index < 0 || index >= self.count() as i32 {
            return -1;
        }
        for t in &self.tags {
            if t.frame as i32 == index {
                return t.id as i32;
            }
        }
        0
    }

    /// Matching `src/anim.c:anim_bounds`. Returns `(x, y, w, h)`.
    pub fn anim_bounds(&self, index: usize) -> Option<(i32, i32, i32, i32)> {
        let f = self.frame_at(index)?;
        Some((f.x as i32, f.y as i32, f.w as i32, f.h as i32))
    }

    /// Lookup bitmap name by 1-based tag id (index `id` into `bitmap_names` with slot 0 empty or offset).
    pub fn bitmap_name(&self, id: usize) -> Option<&str> {
        if id == 0 {
            return None;
        }
        // `TAG:` entries are numbered starting at 1 in order (`tag_name(group, id)`).
        self.bitmap_names.get(id - 1).map(|s| s.as_str())
    }

    /// Return any digital SFX IDs (`ANIM_PLAY`, id >= 3000) attached to logical frame `index`.
    pub fn frame_sounds(&self, index: usize) -> Vec<u32> {
        let mut out = Vec::new();
        let frame = match self.frame_at(index) {
            Some(f) => f,
            None => return out,
        };
        let mut ci = frame.cmd_offset;
        let mut guard = 0usize;
        while ci < self.commands.len() && guard < 256 {
            guard += 1;
            let op = self.commands[ci];
            if op == END_FRAME {
                break;
            }
            let step = COMMAND_WORDS.get(op as usize).copied().unwrap_or(1);
            if ci + step > self.commands.len() {
                break;
            }
            if op == ANIM_PLAY {
                let id = self.commands[ci + 1] as u16 as u32;
                if id >= 3000 {
                    out.push(id);
                }
            }
            ci += step;
        }
        out
    }
}

/// Parse a `TAG:` chunk (from `src/tags.c:read_tags`): `count: u16`, then `id: u16` + null-terminated name pairs
/// (or simple `count: u16` + length/null-terminated strings). Let's handle the exact format stored in `TAG:`.
fn parse_tag_chunk(data: &[u8]) -> Vec<String> {
    if data.len() < 2 {
        return Vec::new();
    }
    let count = read_u16_le(data, 0).unwrap_or(0) as usize;
    let mut pos = 2usize;
    let mut names = Vec::with_capacity(count);
    for _ in 0..count {
        if pos >= data.len() {
            break;
        }
        // Each TAG entry is `id: u16`, followed by null-terminated string.
        if pos + 2 > data.len() {
            break;
        }
        let _id = read_u16_le(data, pos).unwrap();
        pos += 2;
        let end = data[pos..].iter().position(|&b| b == 0).unwrap_or(data.len() - pos);
        let name = String::from_utf8_lossy(&data[pos..pos + end]).into_owned();
        pos += end + if pos + end < data.len() { 1 } else { 0 };
        names.push(name);
    }
    names
}
