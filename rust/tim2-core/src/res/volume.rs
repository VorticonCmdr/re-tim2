use std::collections::HashMap;

pub const KEY_WEIGHTS: &[u8] = b"RichRayl@JTP";
pub const NAME_BYTES: usize = 13;

#[inline]
pub fn read_u16_le(data: &[u8], off: usize) -> Option<u16> {
    data.get(off..off + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
}

#[inline]
pub fn read_i16_le(data: &[u8], off: usize) -> Option<i16> {
    data.get(off..off + 2)
        .map(|s| i16::from_le_bytes([s[0], s[1]]))
}

#[inline]
pub fn read_u32_le(data: &[u8], off: usize) -> Option<u32> {
    data.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

#[inline]
pub fn read_i32_le(data: &[u8], off: usize) -> Option<i32> {
    data.get(off..off + 4)
        .map(|s| i32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

pub fn read_cstr(data: &[u8], off: usize) -> (&str, usize) {
    let mut end = off;
    while end < data.len() && data[end] != 0 {
        end += 1;
    }
    let s = std::str::from_utf8(&data[off..end]).unwrap_or("");
    let next = if end < data.len() { end + 1 } else { end };
    (s, next)
}

pub fn read_cstr_latin1(data: &[u8], off: usize) -> (String, usize) {
    let mut end = off;
    while end < data.len() && data[end] != 0 {
        end += 1;
    }
    let s: String = data[off..end].iter().map(|&b| b as char).collect();
    let next = if end < data.len() { end + 1 } else { end };
    (s, next)
}

/// Exact hash function ported from `src/resfile.c:resource_key`.
pub fn resource_key(name: &str, key_indices: [u8; 4]) -> u32 {
    let mut bytes: Vec<u8> = name.bytes().collect();
    let mut sum: i32 = 0;
    let mut parity: i32 = 0;
    let mut base_start = 0usize;
    let mut wi = 0usize;

    for i in 0..bytes.len() {
        let mut b = bytes[i];
        if b.is_ascii_lowercase() {
            b ^= 0x20;
            bytes[i] = b;
        }
        let w = *KEY_WEIGHTS.get(wi).unwrap_or(&0) as i32;
        wi += 1;
        sum = sum.wrapping_add((b as i32).wrapping_mul(w));
        parity ^= b as i32;
        if b == b'\\' || b == b':' {
            sum = 0;
            parity = 0;
            base_start = i + 1;
        }
    }

    let mut base = [0u8; NAME_BYTES];
    let slice = &bytes[base_start..];
    let n = slice.len().min(NAME_BYTES);
    base[..n].copy_from_slice(&slice[..n]);

    let mut key: i32 = 0;
    for &idx in &key_indices {
        let idx = idx as usize;
        let b = if idx < NAME_BYTES { base[idx] } else { 0 };
        key = key.wrapping_shl(8).wrapping_add(b as i32);
    }
    key = key.wrapping_add(sum.wrapping_mul(parity));
    key as u32
}

/// Parsed Dynamix chunk (4-byte ASCII tag + 32-bit length with bit 31 = container).
#[derive(Clone, Debug)]
pub struct Chunk<'a> {
    pub tag: [u8; 4],
    pub is_container: bool,
    pub data: &'a [u8],
}

impl<'a> Chunk<'a> {
    pub fn tag_str(&self) -> &str {
        std::str::from_utf8(&self.tag).unwrap_or("????")
    }
}

/// Iterate immediate sibling chunks inside `data`.
pub fn iter_chunks<'a>(data: &'a [u8]) -> Vec<Chunk<'a>> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos + 8 <= data.len() {
        let tag = [data[pos], data[pos + 1], data[pos + 2], data[pos + 3]];
        let raw_len = read_u32_le(data, pos + 4).unwrap_or(0);
        let is_container = (raw_len & 0x8000_0000) != 0;
        let len = (raw_len & 0x7FFF_FFFF) as usize;
        let start = pos + 8;
        let end = start.saturating_add(len).min(data.len());
        out.push(Chunk {
            tag,
            is_container,
            data: &data[start..end],
        });
        pos = start.saturating_add(len);
        if len == 0 && !tag.iter().all(|b| b.is_ascii_graphic() || *b == b' ') {
            break;
        }
    }
    out
}

/// Find a nested chunk path like `"BMP:SCN:"`, `"PAL:VGA:"`, `"ANM:"`, `"TAG:"`.
/// Matches `src/chunk.c` / `find_chunk` (each tag is 4 bytes).
pub fn find_chunk<'a>(data: &'a [u8], path: &str) -> Option<&'a [u8]> {
    find_chunk_index(data, path, 0)
}

pub fn find_chunk_index<'a>(data: &'a [u8], path: &str, index: usize) -> Option<&'a [u8]> {
    let bytes = path.as_bytes();
    if bytes.is_empty() || bytes.len() % 4 != 0 {
        return None;
    }
    let mut cur = data;
    let segments = bytes.len() / 4;
    for seg_i in 0..segments {
        let want = &bytes[seg_i * 4..seg_i * 4 + 4];
        let is_last = seg_i + 1 == segments;
        let mut seen = 0usize;
        let mut found = None;
        for ch in iter_chunks(cur) {
            if &ch.tag == want {
                if is_last {
                    if seen == index {
                        found = Some(ch.data);
                        break;
                    }
                    seen += 1;
                } else {
                    found = Some(ch.data);
                    break;
                }
            }
        }
        cur = found?;
    }
    Some(cur)
}

#[derive(Clone, Debug)]
struct VolumeEntry {
    start: usize,
    length: usize,
    is_lang: bool,
}

#[derive(Clone, Debug)]
struct MapRecord {
    key: u32,
    offset: usize,
}

fn parse_map(map_data: &[u8]) -> Result<([u8; 4], Vec<(String, Vec<MapRecord>)>), String> {
    if map_data.len() < 6 {
        return Err("Map file too short".into());
    }
    let key_indices = [map_data[0], map_data[1], map_data[2], map_data[3]];
    let vol_count = read_u16_le(map_data, 4).unwrap_or(0) as usize;
    let mut pos = 6usize;
    let mut volumes = Vec::with_capacity(vol_count);
    for _ in 0..vol_count {
        if pos + NAME_BYTES + 2 > map_data.len() {
            break;
        }
        let name_slice = &map_data[pos..pos + NAME_BYTES];
        let end = name_slice.iter().position(|&b| b == 0).unwrap_or(NAME_BYTES);
        let name = String::from_utf8_lossy(&name_slice[..end]).into_owned();
        pos += NAME_BYTES;
        let entry_count = read_u16_le(map_data, pos).unwrap_or(0) as usize;
        pos += 2;
        let mut records = Vec::with_capacity(entry_count);
        for _ in 0..entry_count {
            if pos + 8 > map_data.len() {
                break;
            }
            let key = read_u32_le(map_data, pos).unwrap();
            let offset = read_u32_le(map_data, pos + 4).unwrap() as usize;
            pos += 8;
            records.push(MapRecord { key, offset });
        }
        volumes.push((name, records));
    }
    Ok((key_indices, volumes))
}

fn index_volume_data(
    vol_data: &[u8],
    records: &[MapRecord],
    is_lang: bool,
    out_map: &mut HashMap<String, VolumeEntry>,
    out_keys: &mut HashMap<u32, VolumeEntry>,
) {
    for rec in records {
        if rec.offset + NAME_BYTES + 4 > vol_data.len() {
            continue;
        }
        let name_slice = &vol_data[rec.offset..rec.offset + NAME_BYTES];
        let end = name_slice.iter().position(|&b| b == 0).unwrap_or(NAME_BYTES);
        let name = String::from_utf8_lossy(&name_slice[..end])
            .to_ascii_uppercase();
        let len = read_u32_le(vol_data, rec.offset + NAME_BYTES).unwrap_or(0) as usize;
        let start = rec.offset + NAME_BYTES + 4;
        if start + len > vol_data.len() {
            continue;
        }
        let entry = VolumeEntry {
            start,
            length: len,
            is_lang,
        };
        out_map.insert(name, entry.clone());
        out_keys.insert(rec.key, entry);
    }
}

/// Holds the original unmodified game archive bytes in memory (zero extraction).
pub struct ResourceArchive {
    pub key_indices: [u8; 4],
    resource_001: Vec<u8>,
    lang_name: String,
    lang_dat: Vec<u8>,
    resource_cfg: Vec<u8>,
    tim2_sx: Vec<u8>,
    base_entries: HashMap<String, VolumeEntry>,
    base_keys: HashMap<u32, VolumeEntry>,
    lang_entries: HashMap<String, VolumeEntry>,
    lang_keys: HashMap<u32, VolumeEntry>,
}

impl ResourceArchive {
    pub fn from_bytes(
        resource_map: Vec<u8>,
        resource_001: Vec<u8>,
        lang_name: &str,
        lang_dat: Vec<u8>,
        resource_cfg: Vec<u8>,
        tim2_sx: Vec<u8>,
    ) -> Result<Self, String> {
        let (key_indices, vols) = parse_map(&resource_map)?;
        let mut base_entries = HashMap::new();
        let mut base_keys = HashMap::new();
        if let Some((_, records)) = vols.first() {
            index_volume_data(&resource_001, records, false, &mut base_entries, &mut base_keys);
        }

        let mut archive = Self {
            key_indices,
            resource_001,
            lang_name: lang_name.to_string(),
            lang_dat: Vec::new(),
            resource_cfg,
            tim2_sx,
            base_entries,
            base_keys,
            lang_entries: HashMap::new(),
            lang_keys: HashMap::new(),
        };
        if !lang_dat.is_empty() {
            archive.set_language_data(lang_name, lang_dat)?;
        }
        Ok(archive)
    }

    pub fn set_language_data(&mut self, lang_name: &str, lang_dat: Vec<u8>) -> Result<(), String> {
        let (idx, vols) = parse_map(&lang_dat)?;
        if idx != self.key_indices {
            return Err(format!("Language archive {} key indices mismatch", lang_name));
        }
        self.lang_entries.clear();
        self.lang_keys.clear();
        if let Some((_, records)) = vols.first() {
            index_volume_data(
                &lang_dat,
                records,
                true,
                &mut self.lang_entries,
                &mut self.lang_keys,
            );
        }
        self.lang_name = lang_name.to_string();
        self.lang_dat = lang_dat;
        Ok(())
    }

    pub fn language_name(&self) -> &str {
        &self.lang_name
    }

    pub fn resource_cfg(&self) -> &[u8] {
        &self.resource_cfg
    }

    pub fn tim2_sx(&self) -> &[u8] {
        &self.tim2_sx
    }

    fn slice(&self, e: &VolumeEntry) -> &[u8] {
        if e.is_lang {
            &self.lang_dat[e.start..e.start + e.length]
        } else {
            &self.resource_001[e.start..e.start + e.length]
        }
    }

    /// Lookup by filename (case-insensitive, strips leading path/drive), language DAT overrides RESOURCE.001.
    pub fn get(&self, name: &str) -> Option<&[u8]> {
        let upper = name
            .rsplit(|c| c == '\\' || c == '/' || c == ':')
            .next()
            .unwrap_or(name)
            .to_ascii_uppercase();
        if let Some(e) = self.lang_entries.get(&upper) {
            return Some(self.slice(e));
        }
        if let Some(e) = self.base_entries.get(&upper) {
            return Some(self.slice(e));
        }
        let key = resource_key(name, self.key_indices);
        if let Some(e) = self.lang_keys.get(&key) {
            return Some(self.slice(e));
        }
        self.base_keys.get(&key).map(|e| self.slice(e))
    }

    /// Enumerate all unique resource names across base volume and active language volume.
    pub fn list_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .base_entries
            .keys()
            .chain(self.lang_entries.keys())
            .cloned()
            .collect();
        names.sort();
        names.dedup();
        names
    }

    pub fn list_with_ext(&self, ext: &str) -> Vec<String> {
        let suffix = format!(".{}", ext.to_ascii_uppercase());
        self.list_names()
            .into_iter()
            .filter(|n| n.ends_with(&suffix))
            .collect()
    }

    pub fn base_count(&self) -> usize {
        self.base_entries.len()
    }

    pub fn lang_count(&self) -> usize {
        self.lang_entries.len()
    }
}
