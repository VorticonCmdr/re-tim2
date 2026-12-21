use super::volume::{read_cstr_latin1, read_i16_le, read_u16_le};

pub const LEVEL_MAGIC: u16 = 0xACEF;
pub const MAX_HINTS: usize = 8;
pub const MAX_GOALS: usize = 8;
pub const PULLEY: u16 = 7;
pub const BELT: u16 = 8;
pub const ROPE: u16 = 10;
pub const MATERIAL: u16 = 87;

#[derive(Clone, Debug, Default)]
pub struct HintData {
    pub x: i16,
    pub y: i16,
    pub direction: i16,
    pub text: String,
}

#[derive(Clone, Debug, Default)]
pub struct GoalData {
    pub part_index: i16,
    pub first: i16,
    pub last: i16,
    pub count: i16,
    pub x: i16,
    pub y: i16,
    pub w: i16,
    pub h: i16,
}

#[derive(Clone, Debug, Default)]
pub struct BeltData {
    pub first: i16,
    pub last: i16,
}

#[derive(Clone, Debug, Default)]
pub struct RopeData {
    pub first: i16,
    pub last: i16,
    pub first_slot: u8,
    pub last_slot: u8,
}

#[derive(Clone, Debug, Default)]
pub struct MaterialData {
    pub density: i16,
    pub bounce: i16,
    pub friction: i16,
    pub acceleration: i16,
    pub mass: i16,
    pub saved_frame: i16,
}

#[derive(Clone, Debug, Default)]
pub struct PartRecord {
    pub part_type: u16,
    pub flags: u16,
    pub flags2: u16,
    pub flags3: u16,
    pub saved_frame: i16,
    pub saved_state: i16,
    pub size: (i16, i16),
    pub default_size: (i16, i16),
    pub saved_pos: (i16, i16),
    pub span_a0: i16,
    pub hub: (u8, u8),
    pub radius: i16,
    pub belt: Option<BeltData>,
    pub anchors: [(i8, i8); 2],
    pub ropes: [Option<RopeData>; 2],
    pub paths: [i16; 2],
    pub links45: [i16; 2],
    pub pulley_link: i16,
    pub material: Option<MaterialData>,
}

#[derive(Clone, Debug)]
pub struct LevelData {
    pub version: u16,
    pub status_color: u8,
    pub player_color: u8,
    pub name: String,
    pub goal: String,
    pub hints: Vec<HintData>,
    pub air_density: i16,
    pub gravity: i16,
    pub sound_id: i16,
    pub static_parts: Vec<PartRecord>,
    pub bin_parts: Vec<PartRecord>,
    pub goals_enabled: u16,
    pub goals: Vec<GoalData>,
    pub goal_delay: u16,
}

struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn u8(&mut self) -> Result<u8, String> {
        let v = *self.data.get(self.pos).ok_or("Level EOF (u8)")?;
        self.pos += 1;
        Ok(v)
    }
    fn u16(&mut self) -> Result<u16, String> {
        let v = read_u16_le(self.data, self.pos).ok_or("Level EOF (u16)")?;
        self.pos += 2;
        Ok(v)
    }
    fn i16(&mut self) -> Result<i16, String> {
        let v = read_i16_le(self.data, self.pos).ok_or("Level EOF (i16)")?;
        self.pos += 2;
        Ok(v)
    }
    fn cstr(&mut self) -> Result<String, String> {
        if self.pos >= self.data.len() {
            return Err("Level EOF (cstr)".into());
        }
        let (s, next) = read_cstr_latin1(self.data, self.pos);
        self.pos = next;
        Ok(s)
    }
}

fn read_hints(r: &mut Reader<'_>, version: u16) -> Result<Vec<HintData>, String> {
    let _count = r.u16()?;
    let mut hints = Vec::with_capacity(MAX_HINTS);
    for _ in 0..MAX_HINTS {
        let x = r.i16()?;
        let y = r.i16()?;
        let direction = if version >= 274 { r.i16()? } else { 0 };
        let text = r.cstr()?;
        hints.push(HintData {
            x,
            y,
            direction,
            text,
        });
    }
    Ok(hints)
}

fn read_part(r: &mut Reader<'_>, version: u16) -> Result<PartRecord, String> {
    let part_type = r.u16()?;
    let flags = r.u16()? & 0x8000;
    let flags2 = r.u16()? & 0x0032;
    let flags3 = if version >= 0x101 {
        (r.u16()? & !0x0010) & 0x0140
    } else {
        0
    };
    let saved_frame = r.i16()?;
    let saved_state = r.i16()?;
    let sx = r.i16()?;
    let sy = r.i16()?;
    let dx = r.i16()?;
    let dy = r.i16()?;
    let px = r.i16()?;
    let py = r.i16()?;
    let span_a0 = r.i16()?;

    let has_belt = r.u16()? != 0;
    let mut hub_x = r.u8()?;
    let mut hub_y = r.u8()?;
    let mut radius = r.i16()?;
    if version <= 0x108 {
        radius = (radius + 1) / 2;
        hub_x = hub_x.wrapping_add(radius as u8);
        hub_y = hub_y.wrapping_add(radius as u8);
    }
    let belt = if has_belt {
        let first = r.i16()?;
        let last = r.i16()?;
        Some(BeltData { first, last })
    } else {
        None
    };

    let mut anchors = [(0i8, 0i8); 2];
    let mut ropes: [Option<RopeData>; 2] = [None, None];
    for i in 0..2 {
        let has_rope = r.u16()? != 0;
        let ax = r.u8()? as i8;
        let ay = r.u8()? as i8;
        anchors[i] = (ax, ay);
        if has_rope {
            let first = r.i16()?;
            let last = r.i16()?;
            let first_slot = r.u8()?;
            let last_slot = r.u8()?;
            ropes[i] = Some(RopeData {
                first,
                last,
                first_slot,
                last_slot,
            });
        }
    }

    let p0 = r.i16()?;
    let p1 = r.i16()?;
    let links45 = if version >= 0x101 {
        [r.i16()?, r.i16()?]
    } else {
        [-1, -1]
    };
    let pulley_link = if part_type == PULLEY { r.i16()? } else { -1 };

    if version <= 0x101 {
        let skip = r.u16()? as usize;
        r.pos = r.pos.saturating_add(skip * 2);
    }

    let material = if part_type == MATERIAL && version >= 0x111 {
        Some(MaterialData {
            density: r.i16()?,
            bounce: r.i16()?,
            friction: r.i16()?,
            acceleration: r.i16()?,
            mass: r.i16()?,
            saved_frame: r.i16()?,
        })
    } else {
        None
    };

    Ok(PartRecord {
        part_type,
        flags,
        flags2,
        flags3,
        saved_frame: material.as_ref().map(|m| m.saved_frame).unwrap_or(saved_frame),
        saved_state,
        size: (sx, sy),
        default_size: (dx, dy),
        saved_pos: (px, py),
        span_a0,
        hub: (hub_x, hub_y),
        radius,
        belt,
        anchors,
        ropes,
        paths: [p0, p1],
        links45,
        pulley_link,
        material,
    })
}

impl LevelData {
    /// Parse a `.LEV` file. Ported from `src/level.c:read_level`,
    /// `src/solve.c:read_goals`, and `src/hintbox.c:read_hints`.
    pub fn from_bytes(data: &[u8]) -> Result<Self, String> {
        let mut r = Reader { data, pos: 0 };
        let magic = r.u16()?;
        if magic != LEVEL_MAGIC {
            return Err(format!("Bad level magic: 0x{:04X}", magic));
        }
        let version = r.u16()?;
        let (status_color, player_color) = if version >= 0x113 {
            (r.u8()?, r.u8()?)
        } else {
            (15, 12)
        };
        let name = r.cstr()?;
        let goal = r.cstr()?;
        let mut hints = if version >= 0x110 {
            read_hints(&mut r, version)?
        } else {
            Vec::new()
        };
        let air_density = r.i16()?;
        let gravity = r.i16()?;
        let _saved_x = r.i16()?;
        let _saved_y = r.i16()?;
        let sound_id = r.i16()?;
        let count_a = r.u16()? as usize;
        let count_b = r.u16()? as usize;
        let _reserved = r.u16()?;

        let mut static_parts = Vec::with_capacity(count_a);
        for _ in 0..count_a {
            static_parts.push(read_part(&mut r, version)?);
        }
        let mut bin_parts = Vec::with_capacity(count_b);
        for _ in 0..count_b {
            bin_parts.push(read_part(&mut r, version)?);
        }

        let (goals_enabled, goals, goal_delay) = if version >= 0x107 && r.pos + 2 <= data.len() {
            let ge = r.u16()?;
            let mut gs = Vec::with_capacity(MAX_GOALS);
            for _ in 0..MAX_GOALS {
                if r.pos + 16 > data.len() {
                    break;
                }
                let part_index = r.i16()?;
                let first = r.i16()?;
                let last = if version > 265 { r.i16()? } else { first };
                let count = r.i16()?;
                let x = r.i16()?;
                let y = r.i16()?;
                let w = r.i16()?;
                let h = r.i16()?;
                gs.push(GoalData {
                    part_index,
                    first,
                    last,
                    count,
                    x,
                    y,
                    w,
                    h,
                });
            }
            let delay = if r.pos + 2 <= data.len() { r.u16()? } else { 0 };
            (ge, gs, delay)
        } else {
            (0, Vec::new(), 0)
        };

        if (0x108..=0x109).contains(&version) && r.pos + 2 <= data.len() {
            hints = read_hints(&mut r, version)?;
        }

        Ok(Self {
            version,
            status_color,
            player_color,
            name,
            goal,
            hints,
            air_density,
            gravity,
            sound_id,
            static_parts,
            bin_parts,
            goals_enabled,
            goals,
            goal_delay,
        })
    }

    /// Serialize to a binary `.LEV` v`0x0113` file compatible with original DOS TIM2.
    /// Ported from `src/level.c:write_level`, `src/level.c:write_part`,
    /// `src/hintbox.c:write_hints`, and `src/solve.c:write_goals`.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(1024);
        write_u16_le(&mut out, LEVEL_MAGIC);
        write_u16_le(&mut out, 0x0113);
        out.push(self.status_color);
        out.push(self.player_color);
        write_cstr_latin1(&mut out, &self.name);
        write_cstr_latin1(&mut out, &self.goal);

        // Hints: count + MAX_HINTS slots.
        let occupied = self.hints.iter().filter(|h| !h.text.is_empty()).count() as u16;
        write_u16_le(&mut out, occupied);
        for i in 0..MAX_HINTS {
            if let Some(h) = self.hints.get(i) {
                write_i16_le(&mut out, h.x);
                write_i16_le(&mut out, h.y);
                write_i16_le(&mut out, h.direction);
                write_cstr_latin1(&mut out, &h.text);
            } else {
                write_i16_le(&mut out, 0);
                write_i16_le(&mut out, 0);
                write_i16_le(&mut out, 0);
                out.push(0);
            }
        }

        write_i16_le(&mut out, self.air_density);
        write_i16_le(&mut out, self.gravity);
        write_i16_le(&mut out, 0); // saved_x
        write_i16_le(&mut out, 0); // saved_y
        write_i16_le(&mut out, self.sound_id);
        write_u16_le(&mut out, self.static_parts.len() as u16);
        write_u16_le(&mut out, self.bin_parts.len() as u16);
        write_u16_le(&mut out, 0); // reserved

        for rec in &self.static_parts {
            write_part(&mut out, rec);
        }
        for rec in &self.bin_parts {
            write_part(&mut out, rec);
        }

        // Goals: enabled flag + MAX_GOALS slots + delay.
        write_u16_le(&mut out, self.goals_enabled);
        for i in 0..MAX_GOALS {
            if let Some(g) = self.goals.get(i) {
                write_i16_le(&mut out, g.part_index);
                write_i16_le(&mut out, g.first);
                write_i16_le(&mut out, g.last);
                write_i16_le(&mut out, g.count);
                write_i16_le(&mut out, g.x);
                write_i16_le(&mut out, g.y);
                write_i16_le(&mut out, g.w);
                write_i16_le(&mut out, g.h);
            } else {
                write_i16_le(&mut out, -1);
                for _ in 0..7 {
                    write_i16_le(&mut out, 0);
                }
            }
        }
        write_u16_le(&mut out, self.goal_delay);
        out
    }
}

#[inline]
fn write_u16_le(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}

#[inline]
fn write_i16_le(out: &mut Vec<u8>, v: i16) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn write_cstr_latin1(out: &mut Vec<u8>, s: &str) {
    for ch in s.chars() {
        let b = ch as u32;
        if b == 0 {
            continue;
        }
        out.push(if b <= 0xFF { b as u8 } else { b'?' });
    }
    out.push(0);
}

fn write_part(out: &mut Vec<u8>, rec: &PartRecord) {
    write_u16_le(out, rec.part_type);
    write_u16_le(out, rec.flags);
    write_u16_le(out, rec.flags2);
    let flags3 = if (rec.flags3 & 0x1000) != 0 {
        rec.flags3 | 0x0040
    } else {
        rec.flags3
    };
    write_u16_le(out, flags3);
    write_i16_le(out, rec.saved_frame);
    write_i16_le(out, rec.saved_state);
    write_i16_le(out, rec.size.0);
    write_i16_le(out, rec.size.1);
    write_i16_le(out, rec.default_size.0);
    write_i16_le(out, rec.default_size.1);
    write_i16_le(out, rec.saved_pos.0);
    write_i16_le(out, rec.saved_pos.1);
    write_i16_le(out, rec.span_a0);

    let has_belt = rec.part_type == BELT;
    write_u16_le(out, if has_belt { 1 } else { 0 });
    out.push(rec.hub.0);
    out.push(rec.hub.1);
    write_i16_le(out, rec.radius);
    if has_belt {
        let b = rec.belt.as_ref();
        write_i16_le(out, b.map(|x| x.first).unwrap_or(-1));
        write_i16_le(out, b.map(|x| x.last).unwrap_or(-1));
    }

    for i in 0..2 {
        let has_rope = i == 0 && (rec.part_type == ROPE || rec.part_type == PULLEY || rec.part_type == 76);
        write_u16_le(out, if has_rope { 1 } else { 0 });
        out.push(rec.anchors[i].0 as u8);
        out.push(rec.anchors[i].1 as u8);
        if has_rope {
            let r = rec.ropes[0].as_ref();
            write_i16_le(out, r.map(|x| x.first).unwrap_or(-1));
            write_i16_le(out, r.map(|x| x.last).unwrap_or(-1));
            out.push(r.map(|x| x.first_slot).unwrap_or(0));
            out.push(r.map(|x| x.last_slot).unwrap_or(0));
        }
    }

    write_i16_le(out, rec.paths[0]);
    write_i16_le(out, rec.paths[1]);
    write_i16_le(out, rec.links45[0]);
    write_i16_le(out, rec.links45[1]);

    if rec.part_type == PULLEY {
        write_i16_le(out, rec.pulley_link);
    }

    if rec.part_type == MATERIAL {
        let m = rec.material.clone().unwrap_or_default();
        write_i16_le(out, m.density);
        write_i16_le(out, m.bounce);
        write_i16_le(out, m.friction);
        write_i16_le(out, m.acceleration);
        write_i16_le(out, m.mass);
        write_i16_le(out, m.saved_frame);
    }
}
