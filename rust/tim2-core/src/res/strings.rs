use super::volume::{read_cstr_latin1, read_u16_le};
use std::collections::HashMap;

pub const MAX_HINTS: usize = 8;

/// Parse a `.RES` text table (CRLF lines with optional `\n` escapes).
pub fn parse_res_lines(data: &[u8]) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    let mut i = 0usize;
    while i < data.len() {
        let b = data[i];
        i += 1;
        if b == b'\\' && i < data.len() {
            let next = data[i];
            i += 1;
            if next == b'\r' {
                continue;
            }
            if next == b'r' || next == b'n' {
                cur.push('\n');
                continue;
            }
            cur.push(next as char);
        } else if b == b'\r' {
            lines.push(std::mem::take(&mut cur));
        } else if b == b'\n' {
            // DOS CRLF: LF ignored after CR
        } else {
            cur.push(b as char);
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// Parse an ID-prefixed `.RES` file like `DESCRIPT.RES`, `MUSIC.RES`, `SOUND.RES`, `HELP.RES`.
pub fn parse_res_id_map(data: &[u8]) -> HashMap<u32, String> {
    let mut map = HashMap::new();
    for line in parse_res_lines(data) {
        let trimmed = line.trim_start();
        if trimmed.is_empty() {
            continue;
        }
        let num_end = trimmed
            .bytes()
            .position(|b| !b.is_ascii_digit())
            .unwrap_or(trimmed.len());
        if num_end == 0 {
            continue;
        }
        if let Ok(id) = trimmed[..num_end].parse::<u32>() {
            let rest = trimmed[num_end..].trim_start();
            map.insert(id, rest.to_string());
        }
    }
    map
}

/// Parse `CURSOR.RES` hotspot coordinates (`x,y` per line).
pub fn parse_cursor_points(data: &[u8]) -> Vec<(i32, i32)> {
    parse_res_lines(data)
        .into_iter()
        .map(|line| {
            let mut it = line.split(',');
            let x = it.next().and_then(|s| s.trim().parse().ok()).unwrap_or(0);
            let y = it.next().and_then(|s| s.trim().parse().ok()).unwrap_or(0);
            (x, y)
        })
        .collect()
}

/// Localized level text entry from `LEVELS.INF`.
#[derive(Clone, Debug, Default)]
pub struct LevelText {
    pub name: String,
    pub goal: String,
    pub hints: Vec<String>,
}

/// Parse `LEVELS.INF` (matching `src/level.c:read_level_text`).
pub fn parse_levels_inf(data: &[u8]) -> Vec<LevelText> {
    if data.len() < 2 {
        return Vec::new();
    }
    let count = read_u16_le(data, 0).unwrap_or(0) as usize;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let off = match read_u16_le(data, 2 + i * 2) {
            Some(o) => o as usize,
            None => break,
        };
        if off >= data.len() {
            out.push(LevelText::default());
            continue;
        }
        let (name, mut pos) = read_cstr_latin1(data, off);
        let (goal, next) = read_cstr_latin1(data, pos);
        pos = next;
        let mut hints = Vec::with_capacity(MAX_HINTS);
        for _ in 0..MAX_HINTS {
            if pos >= data.len() {
                hints.push(String::new());
            } else {
                let (h, n) = read_cstr_latin1(data, pos);
                pos = n;
                hints.push(h);
            }
        }
        out.push(LevelText { name, goal, hints });
    }
    out
}

/// Parse `PART{n}` titles from `SOLVE.RES` (lines starting with `!`).
pub fn parse_part_names_from_solve(data: &[u8]) -> Vec<String> {
    parse_res_lines(data)
        .into_iter()
        .filter_map(|l| {
            let t = l.trim();
            t.strip_prefix('!').map(|s| s.to_string())
        })
        .collect()
}

/// Entry parsed from `INFO.RES`: `(title, description)` indexed by part type `0..148`.
pub fn parse_info_res(data: &[u8]) -> Vec<(String, String)> {
    parse_res_lines(data)
        .into_iter()
        .map(|line| {
            let mut parts = line.splitn(3, '\t');
            let _num = parts.next();
            let title = parts.next().unwrap_or("").trim().to_string();
            let desc = parts.next().unwrap_or("").trim().to_string();
            (title, desc)
        })
        .collect()
}

/// Entry parsed from `PROGPART.RES` (`src/progpart.c:234-247`).
#[derive(Clone, Debug)]
pub struct ProgChoice {
    pub frame_tag: i32,
    pub preview_tag: i32,
    pub label: String,
}

/// Parse `PROGPART.RES` into choices grouped by part type ID.
pub fn parse_progpart_res(data: &[u8]) -> HashMap<u16, Vec<ProgChoice>> {
    let mut map: HashMap<u16, Vec<ProgChoice>> = HashMap::new();
    for line in parse_res_lines(data) {
        if line.starts_with('>') || line.trim().is_empty() || line.len() < 12 {
            continue;
        }
        let Ok(ptype) = line[0..4].trim().parse::<u16>() else {
            continue;
        };
        let Ok(frame_tag) = line[4..8].trim().parse::<i32>() else {
            continue;
        };
        let preview_tag = line[8..12].trim().parse::<i32>().unwrap_or(0);
        let label = line[12..].trim().to_string();
        map.entry(ptype).or_default().push(ProgChoice {
            frame_tag,
            preview_tag,
            label,
        });
    }
    map
}
