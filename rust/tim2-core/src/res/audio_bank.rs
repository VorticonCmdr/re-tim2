/// CD Audio, SSM/MIDI Score, Sound Bank, and `.VOC` Stream Parsers.
/// Ported from `src/cdaudio.c`, `src/resdata.c`, `src/score.c`,
/// `src/sndblock.c`, `src/sndentry.c`, and `src/stream.c`.

pub const CD_SECTOR_SIZE: u64 = 2352;
pub const CD_SECTORS_PER_SEC: u64 = 75;

/// Exact mapping table from `src/resdata.c:5-12` (`cd_tracks[]`).
pub const CD_SOUND_TRACK_MAP: &[(i32, u8)] = &[
    (1001, 2),
    (1007, 3),
    (1002, 4),
    (1003, 5),
    (1004, 6),
    (1005, 7),
    (1006, 8),
    (1013, 9),
    (1011, 10),
    (1021, 11),
    (1014, 12),
    (1012, 13),
    (1017, 14),
    (1015, 15),
    (1016, 16),
    (1018, 17),
    (1019, 18),
    (1020, 19),
    (1000, 20),
    (1008, 12),
    (1009, 17),
    (1010, 7),
    (1023, 15),
];

pub fn cd_track_for_sound_id(sound_id: i32) -> Option<u8> {
    CD_SOUND_TRACK_MAP
        .iter()
        .find(|&&(id, _)| id == sound_id)
        .map(|&(_, tr)| tr)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CdTrackSpan {
    pub track: u8,
    pub start_sector: u64,
    pub end_sector: u64,
    pub start_byte: u64,
    pub end_byte: u64,
}

impl CdTrackSpan {
    pub fn duration_secs(&self) -> f64 {
        self.end_sector.saturating_sub(self.start_sector) as f64 / CD_SECTORS_PER_SEC as f64
    }
}

/// Parse Red Book `TRACK NN AUDIO` spans from `game/cd/tim2.cue`.
pub fn parse_cue_tracks(cue_text: &str, bin_size_bytes: u64) -> Vec<CdTrackSpan> {
    let total_sectors = bin_size_bytes / CD_SECTOR_SIZE;
    let mut raw: Vec<(u8, bool, u64)> = Vec::new();
    let mut cur_track: Option<(u8, bool)> = None;

    for line in cue_text.lines() {
        let trimmed = line.trim();
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.len() >= 3 && parts[0].eq_ignore_ascii_case("TRACK") {
            if let Ok(num) = parts[1].parse::<u8>() {
                let is_audio = parts[2].eq_ignore_ascii_case("AUDIO");
                cur_track = Some((num, is_audio));
            }
        } else if parts.len() >= 3
            && parts[0].eq_ignore_ascii_case("INDEX")
            && parts[1] == "01"
        {
            if let Some((num, is_audio)) = cur_track {
                if let Some(sector) = parse_msf(parts[2]) {
                    raw.push((num, is_audio, sector));
                    cur_track = None;
                }
            }
        }
    }

    let mut out = Vec::new();
    for i in 0..raw.len() {
        let (track, is_audio, start_sector) = raw[i];
        if !is_audio {
            continue;
        }
        let end_sector = raw
            .get(i + 1)
            .map(|x| x.2)
            .unwrap_or(total_sectors)
            .min(total_sectors);
        if end_sector > start_sector {
            out.push(CdTrackSpan {
                track,
                start_sector,
                end_sector,
                start_byte: start_sector * CD_SECTOR_SIZE,
                end_byte: end_sector * CD_SECTOR_SIZE,
            });
        }
    }
    out
}

fn parse_msf(msf: &str) -> Option<u64> {
    let mut it = msf.split(':');
    let m: u64 = it.next()?.parse().ok()?;
    let s: u64 = it.next()?.parse().ok()?;
    let f: u64 = it.next()?.parse().ok()?;
    Some((m * 60 + s) * CD_SECTORS_PER_SEC + f)
}

/// Parse `MUSIC.RES`, `MUSIC2.RES`, or `SOUND.RES` (`"1001 Unplugged\r\n"` lines).
pub fn parse_id_name_res(data: &[u8]) -> Vec<(i32, String)> {
    let text: String = data.iter().map(|&b| b as char).collect();
    let mut out = Vec::new();
    for line in text.replace('\r', "").split('\n') {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(sp) = trimmed.find(|c: char| c.is_whitespace()) {
            if let Ok(id) = trimmed[..sp].trim().parse::<i32>() {
                let name = trimmed[sp..].trim().to_string();
                if !name.is_empty() {
                    out.push((id, name));
                }
            }
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CdAudioCmd {
    PlayTrack { sound_id: i32, track: u8 },
    Stop,
    SetMusicVolume(u8), // 0..=15 matching `volume_steps`
    SetSfxVolume(u8),   // 0..=15 matching `volume_steps`
}

/// CD audio playback state machine ported from `src/cdaudio.c`.
#[derive(Clone, Debug)]
pub struct CdAudioState {
    pub enabled: bool,
    pub mode: u8, // 1 = single/loop, 2 = sequential, 3 = shuffle
    pub current_id: Option<i32>,
    pub current_track: Option<u8>,
    pub requested_id: Option<i32>,
    pub suspended: bool,
    pub volume: u8, // 0..=15 (from `volume_steps`)
    rng: u32,
}

impl Default for CdAudioState {
    fn default() -> Self {
        Self {
            enabled: true,
            mode: 2, // sequential by default on web
            current_id: None,
            current_track: None,
            requested_id: None,
            suspended: false,
            volume: 10,
            rng: 0x3C6E_F372,
        }
    }
}

impl CdAudioState {
    pub fn play(&mut self, sound_id: i32) -> Option<CdAudioCmd> {
        let track = cd_track_for_sound_id(sound_id)?;
        self.requested_id = Some(sound_id);
        if !self.enabled || self.suspended {
            return None;
        }
        if self.current_id == Some(sound_id) {
            return None;
        }
        self.current_id = Some(sound_id);
        self.current_track = Some(track);
        Some(CdAudioCmd::PlayTrack { sound_id, track })
    }

    pub fn pause(&mut self) -> Option<CdAudioCmd> {
        if self.current_id.is_some() {
            self.current_id = None;
            self.current_track = None;
            return Some(CdAudioCmd::Stop);
        }
        None
    }

    pub fn set_suspended(&mut self, suspend: bool) -> Option<CdAudioCmd> {
        self.suspended = suspend;
        if suspend {
            self.pause()
        } else if let Some(req) = self.requested_id {
            self.play(req)
        } else {
            None
        }
    }

    pub fn on_track_ended(&mut self) -> Option<CdAudioCmd> {
        let prev = self.current_id.or(self.requested_id)?;
        self.current_id = None;
        self.current_track = None;
        if !self.enabled || self.suspended {
            return None;
        }
        match self.mode {
            1 => self.play(prev),
            2 => {
                // Sequential: advance to next unique track.
                let cur_tr = cd_track_for_sound_id(prev).unwrap_or(2);
                let next_tr = if cur_tr >= 20 { 2 } else { cur_tr + 1 };
                let next_id = CD_SOUND_TRACK_MAP
                    .iter()
                    .find(|&&(_, tr)| tr == next_tr)
                    .map(|&(id, _)| id)
                    .unwrap_or(1001);
                self.play(next_id)
            }
            _ => {
                // Shuffle without immediately repeating previous track.
                let prev_tr = cd_track_for_sound_id(prev).unwrap_or(0);
                for _ in 0..8 {
                    self.rng = self.rng.wrapping_mul(1103515245).wrapping_add(12345);
                    let tr = 2 + (((self.rng >> 16) as u8) % 19);
                    if tr != prev_tr {
                        if let Some(&(id, _)) = CD_SOUND_TRACK_MAP.iter().find(|&&(_, t)| t == tr) {
                            return self.play(id);
                        }
                    }
                }
                self.play(1001)
            }
        }
    }
}

/// Parsed SSM/MIDI sound entry header (`src/sndentry.c`).
#[derive(Clone, Debug)]
pub struct SoundBankEntry {
    pub id: u16,
    pub priority: u8,
    pub flags: u8,
    pub data: Vec<u8>,
}

/// Parse a sound bank entry (`src/sndentry.c:read_sound_entry` + `src/sndblock.c:read_sound_block`).
pub fn read_sound_entry(bytes: &[u8], offset: usize) -> Option<(SoundBankEntry, usize)> {
    if offset + 8 > bytes.len() {
        return None;
    }
    let len = u32::from_le_bytes(bytes[offset..offset + 4].try_into().ok()?) as usize;
    let id = u16::from_le_bytes(bytes[offset + 4..offset + 6].try_into().ok()?);
    let priority = bytes[offset + 6];
    let flags = bytes[offset + 7];
    let payload_len = len.checked_sub(4)?;
    let start = offset + 8;
    let end = start.checked_add(payload_len)?;
    if end > bytes.len() {
        return None;
    }
    Some((
        SoundBankEntry {
            id,
            priority,
            flags,
            data: bytes[start..end].to_vec(),
        },
        end,
    ))
}

/// Parsed SSM score track descriptor (`src/score.c:read_score`).
#[derive(Clone, Debug)]
pub struct ScoreTrack {
    pub device_id: u8,
    pub channel: u8,
    pub data: Vec<u8>,
}

/// Parse Dynamix SSM score (`0x84` header magic, `src/score.c:find_score_device`/`read_track_list`).
pub fn read_score(data: &[u8], preferred_device: u8) -> Option<Vec<ScoreTrack>> {
    if data.len() < 3 || data[0] != 0x84 {
        return None;
    }
    let mut pos = 2usize;
    let mut tracks = Vec::new();
    while pos < data.len() {
        let dev = data[pos];
        pos += 1;
        if dev == 0xFF {
            break;
        }
        while pos < data.len() {
            let ch = data[pos];
            pos += 1;
            if ch == 0xFF {
                break;
            }
            if pos + 4 > data.len() {
                break;
            }
            let off = u16::from_le_bytes([data[pos], data[pos + 1]]) as usize;
            let len = u16::from_le_bytes([data[pos + 2], data[pos + 3]]) as usize;
            pos += 4;
            if (dev == preferred_device || preferred_device == 0xFF) && off + len <= data.len() {
                tracks.push(ScoreTrack {
                    device_id: dev,
                    channel: ch,
                    data: data[off..off + len].to_vec(),
                });
            }
        }
    }
    if tracks.is_empty() {
        None
    } else {
        Some(tracks)
    }
}

/// Decoded Creative Voice (`.VOC`) audio stream (`src/stream.c`).
#[derive(Clone, Debug)]
pub struct VocStream {
    pub sample_rate: u32,
    pub samples: Vec<u8>,
}

/// Parse a Creative Voice File (`.VOC`) into 8-bit unsigned PCM samples.
pub fn parse_voc_stream(data: &[u8]) -> Option<VocStream> {
    if data.len() < 26 || !data.starts_with(b"Creative Voice File") {
        return None;
    }
    let mut pos = u16::from_le_bytes([data[20], data[21]]) as usize;
    let mut sample_rate = 11025u32;
    let mut samples = Vec::new();
    while pos < data.len() {
        let block_type = data[pos];
        pos += 1;
        if block_type == 0 {
            break;
        }
        if pos + 3 > data.len() {
            break;
        }
        let blen = (data[pos] as usize)
            | ((data[pos + 1] as usize) << 8)
            | ((data[pos + 2] as usize) << 16);
        pos += 3;
        if pos + blen > data.len() {
            break;
        }
        let blk = &data[pos..pos + blen];
        pos += blen;
        match block_type {
            1 if blk.len() >= 2 => {
                let tc = blk[0] as u32;
                if tc < 256 {
                    sample_rate = 1_000_000 / (256 - tc);
                }
                samples.extend_from_slice(&blk[2..]);
            }
            2 => {
                samples.extend_from_slice(blk);
            }
            9 if blk.len() >= 12 => {
                let sr = u32::from_le_bytes([blk[0], blk[1], blk[2], blk[3]]);
                if sr > 0 {
                    sample_rate = sr;
                }
                samples.extend_from_slice(&blk[12..]);
            }
            _ => {}
        }
    }
    Some(VocStream {
        sample_rate,
        samples,
    })
}
