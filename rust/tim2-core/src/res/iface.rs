use super::volume::{find_chunk_index, read_cstr, read_i16_le, read_u16_le};

#[derive(Clone, Debug)]
pub struct WidgetRecord {
    pub widget_type: u16,
    pub id: u16,
    pub cursor: i16,
    pub x: i16,
    pub y: i16,
    pub w: i16,
    pub h: i16,
    pub animated: bool,
    pub tag: u16,
    pub anim_x: i16,
    pub anim_y: i16,
    /// Optional edit box fields (widget_type == 4, version > 1100).
    pub edit_box: Option<EditBoxSpec>,
}

#[derive(Clone, Debug)]
pub struct EditBoxSpec {
    pub active_style: i16,
    pub active_color: i16,
    pub style: i16,
    pub x: i16,
    pub y: i16,
    pub w: i16,
    pub h: i16,
    pub flags: i16,
    pub color: i16,
}

#[derive(Clone, Debug)]
pub struct InterfaceAsset {
    pub version: u16,
    pub anim_name: String,
    pub widgets: Vec<WidgetRecord>,
}

impl InterfaceAsset {
    /// Parse a Dynamix `.ITF` resource. Ported from `src/iface.c` and `src/editbox.c`.
    pub fn from_bytes(data: &[u8]) -> Result<Self, String> {
        let itf = find_chunk_index(data, "ITF:", 0).ok_or("Missing ITF: chunk")?;
        if itf.len() < 8 || itf[0] != b'T' || itf[1] != b'B' {
            return Err("Invalid ITF: TB header".into());
        }
        let version = read_u16_le(itf, 2).unwrap();
        if version > 1103 {
            return Err(format!("Unsupported ITF version: {}", version));
        }
        let (anim_name, mut pos) = read_cstr(itf, 4);
        let anim_name = anim_name.to_string();
        let count = read_u16_le(itf, pos).ok_or("ITF count OOB")? as usize;
        pos += 2;

        // Skip type table (`count` u16 values).
        pos += count * 2;

        let mut widgets = Vec::with_capacity(count);
        for _ in 0..count {
            if pos + 14 > itf.len() {
                break;
            }
            let widget_type = read_u16_le(itf, pos).unwrap();
            let id = read_u16_le(itf, pos + 2).unwrap();
            let cursor = read_i16_le(itf, pos + 4).unwrap();
            let x = read_i16_le(itf, pos + 6).unwrap();
            let y = read_i16_le(itf, pos + 8).unwrap();
            let w = read_i16_le(itf, pos + 10).unwrap();
            let h = read_i16_le(itf, pos + 12).unwrap();
            pos += 14;

            let animated = if version >= 1103 {
                let a = read_u16_le(itf, pos).unwrap_or(1) != 0;
                pos += 2;
                a
            } else {
                true
            };
            let tag = read_u16_le(itf, pos).unwrap_or(0);
            pos += 2;

            let (anim_x, anim_y) = if version >= 1102 {
                let ax = read_i16_le(itf, pos).unwrap_or(-x);
                let ay = read_i16_le(itf, pos + 2).unwrap_or(-y);
                pos += 4;
                (ax, ay)
            } else {
                (-x, -y)
            };

            let edit_box = if widget_type == 4 && version > 1100 && pos + 18 <= itf.len() {
                let spec = EditBoxSpec {
                    active_style: read_i16_le(itf, pos).unwrap(),
                    active_color: read_i16_le(itf, pos + 2).unwrap(),
                    style: read_i16_le(itf, pos + 4).unwrap(),
                    x: read_i16_le(itf, pos + 6).unwrap(),
                    y: read_i16_le(itf, pos + 8).unwrap(),
                    w: read_i16_le(itf, pos + 10).unwrap(),
                    h: read_i16_le(itf, pos + 12).unwrap(),
                    flags: read_i16_le(itf, pos + 14).unwrap(),
                    color: read_i16_le(itf, pos + 16).unwrap(),
                };
                pos += 18;
                Some(spec)
            } else {
                None
            };

            widgets.push(WidgetRecord {
                widget_type,
                id,
                cursor,
                x,
                y,
                w,
                h,
                animated,
                tag,
                anim_x,
                anim_y,
                edit_box,
            });
        }

        Ok(Self {
            version,
            anim_name,
            widgets,
        })
    }
}
