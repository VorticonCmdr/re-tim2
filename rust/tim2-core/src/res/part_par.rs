use super::volume::{find_chunk, read_u16_le};

pub const MIRROR_X: u16 = 8;
pub const MIRROR_Y: u16 = 16;
pub const END_OUTLINE: u16 = 0x4000;

#[derive(Clone, Copy, Debug, Default)]
pub struct ParVertex {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
}

#[derive(Clone, Debug)]
pub struct ParAsset {
    pub part_type: u16,
    pub density: i16,
    pub mass: i16,
    pub bounce: i16,
    pub friction: i16,
    pub terminal_velocity: i16,
    pub min_size: (i16, i16),
    pub max_size: (i16, i16),
    pub extent: (i16, i16),
    pub options: u16,
    pub orig_frame_count: usize,
    pub vertex_count: usize,
    /// Outline frames; order matches `src/partload.c`:
    /// `[orig...], [mirror_x... if MIRROR_X], [mirror_y... if MIRROR_Y], [mirror_xy... if both]`.
    pub outlines: Vec<Vec<ParVertex>>,
}

impl ParAsset {
    /// Parse a `PART{n}.PAR` resource. Ported from `src/partload.c`.
    pub fn from_bytes(data: &[u8]) -> Result<Self, String> {
        let par = find_chunk(data, "PAR:").ok_or("Missing PAR: chunk")?;
        if par.len() < 34 || &par[0..4] != b"PROP" {
            return Err("Invalid PAR: PROP header".into());
        }
        let version = read_u16_le(par, 4).unwrap();
        if version == 0 || version > 0x149 {
            return Err(format!("Unsupported PAR version: 0x{:x}", version));
        }
        let part_type = read_u16_le(par, 6).unwrap();
        let density = read_u16_le(par, 8).unwrap() as i16;
        let mut mass = read_u16_le(par, 10).unwrap() as i16;
        if mass == 0 {
            mass = 1000;
        }
        let bounce = read_u16_le(par, 12).unwrap() as i16;
        let friction = read_u16_le(par, 14).unwrap() as i16;
        let terminal_velocity = read_u16_le(par, 16).unwrap() as i16;
        let min_x = read_u16_le(par, 18).unwrap() as i16;
        let min_y = read_u16_le(par, 20).unwrap() as i16;
        let max_x = read_u16_le(par, 22).unwrap() as i16;
        let max_y = read_u16_le(par, 24).unwrap() as i16;
        let ext_x = read_u16_le(par, 26).unwrap() as i16;
        let ext_y = read_u16_le(par, 28).unwrap() as i16;
        let options = read_u16_le(par, 30).unwrap();
        let frames = read_u16_le(par, 32).unwrap() as usize;
        let vertices = read_u16_le(par, 34).unwrap() as usize;

        let mut pos = 36usize;
        let mut orig_outlines = Vec::with_capacity(frames);
        if vertices > 0 {
            for _ in 0..frames {
                pos += 4; // skip two u16 header fields
                let mut verts = Vec::new();
                loop {
                    if pos + 6 > par.len() {
                        break;
                    }
                    let flags = read_u16_le(par, pos).unwrap();
                    let vx = read_u16_le(par, pos + 2).unwrap() as i16;
                    let vy = read_u16_le(par, pos + 4).unwrap() as i16;
                    pos += 6;
                    verts.push(ParVertex {
                        x: vx,
                        y: vy,
                        angle: 0,
                    });
                    if (flags & END_OUTLINE) != 0 {
                        break;
                    }
                }
                orig_outlines.push(verts);
            }
        }

        let vertex_count = if frames > 0 { vertices / frames } else { 0 };
        if vertex_count > 0 {
            for f in &mut orig_outlines {
                if f.len() > vertex_count {
                    f.truncate(vertex_count);
                }
            }
        }
        let mut outlines = orig_outlines.clone();
        let is_wall = matches!(part_type, 2 | 99 | 100 | 101 | 102 | 126);
        if (options & MIRROR_X) != 0 {
            for (fi, f) in orig_outlines.iter().enumerate() {
                let mw = if is_wall {
                    f.iter().map(|v| v.x).max().unwrap_or(ext_x - 1) + 1
                } else {
                    ext_x
                };
                outlines.push(mirror_outline(f, mw, ext_y, 1));
                let _ = fi;
            }
        }
        if (options & MIRROR_Y) != 0 {
            for f in &orig_outlines {
                let mw = if is_wall {
                    f.iter().map(|v| v.x).max().unwrap_or(ext_x - 1) + 1
                } else {
                    ext_x
                };
                outlines.push(mirror_outline(f, mw, ext_y, 2));
            }
        }
        if (options & (MIRROR_X | MIRROR_Y)) == (MIRROR_X | MIRROR_Y) {
            for f in &orig_outlines {
                let mw = if is_wall {
                    f.iter().map(|v| v.x).max().unwrap_or(ext_x - 1) + 1
                } else {
                    ext_x
                };
                outlines.push(mirror_outline(f, mw, ext_y, 3));
            }
        }

        Ok(Self {
            part_type,
            density,
            mass,
            bounce,
            friction,
            terminal_velocity,
            min_size: (min_x, min_y),
            max_size: (max_x, max_y),
            extent: (ext_x, ext_y),
            options,
            orig_frame_count: frames,
            vertex_count,
            outlines,
        })
    }
}

fn mirror_outline(src: &[ParVertex], ext_x: i16, ext_y: i16, mode: u8) -> Vec<ParVertex> {
    let mut dst: Vec<ParVertex> = src
        .iter()
        .map(|v| {
            let x = if (mode & 1) != 0 {
                (ext_x - 1) - v.x
            } else {
                v.x
            };
            let y = if (mode & 2) != 0 {
                (ext_y - 1) - v.y
            } else {
                v.y
            };
            ParVertex { x, y, angle: 0 }
        })
        .collect();
    if mode == 1 || mode == 2 {
        dst.reverse();
    }
    dst
}
