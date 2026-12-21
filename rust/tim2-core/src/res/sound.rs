use super::volume::{ResourceArchive, read_u16_le, read_u32_le};

#[derive(Clone, Debug)]
pub struct SoundIndexEntry {
    pub id: u16,
    pub offset: u32,
}

/// Parse the `TIM2.SX` header (`SND:INF:` index table).
pub fn parse_sx_index(data: &[u8]) -> Vec<SoundIndexEntry> {
    let inf = match super::volume::find_chunk(data, "SND:INF:") {
        Some(c) => c,
        None => return Vec::new(),
    };
    if inf.len() < 4 {
        return Vec::new();
    }
    let _version = read_u16_le(inf, 0).unwrap_or(0);
    let count = read_u16_le(inf, 2).unwrap_or(0) as usize;
    let mut out = Vec::with_capacity(count);
    let mut pos = 5usize; // matches `drvload.c`: rows start at offset 9 from sound_index (4 + 5)
    for _ in 0..count {
        if pos + 6 > inf.len() {
            break;
        }
        let id = read_u16_le(inf, pos).unwrap();
        let offset = read_u32_le(inf, pos + 2).unwrap();
        pos += 6;
        out.push(SoundIndexEntry { id, offset });
    }
    out
}

/// Load raw 8-bit unsigned PCM audio for sound ID `id` (`SX_{id}.RAW` inside `RESOURCE.001`).
pub fn load_raw_sfx<'a>(archive: &'a ResourceArchive, id: u32) -> Option<&'a [u8]> {
    let name = format!("SX_{}.RAW", id);
    archive.get(&name)
}
