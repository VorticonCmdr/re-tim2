use super::engine::{ScreenMode, Tim2Engine, BIN_NAMES, BIN_STARTS, TOTAL_PUZZLES};
use super::musicbox::VOLUME_STEPS;
use crate::gfx::framebuffer::SoundEvent;

pub const SAV_CHECKSUM_TARGET: u8 = 0x4D;
pub const SAV_HEADER: &str = "TIM2 SAVE FILE";

pub const LANGUAGES: &[(&str, &str)] = &[
    ("English", "ENGLISH.DAT"),
    ("German", "GERMAN.DAT"),
    ("French", "FRENCH.DAT"),
    ("Spanish", "SPANISH.DAT"),
];

#[derive(Clone, Debug)]
pub struct PlayerProfile {
    pub name: String,
    pub current_puzzle: usize,
    pub solved: [bool; TOTAL_PUZZLES],
    pub volume: u8,
    pub music_enabled: bool,
    pub sfx_enabled: bool,
    pub render_flags: u16,
}

impl Default for PlayerProfile {
    fn default() -> Self {
        Self {
            name: "Player 1".into(),
            current_puzzle: 0,
            solved: [false; TOTAL_PUZZLES],
            volume: 10,
            music_enabled: true,
            sfx_enabled: true,
            render_flags: 0x0007,
        }
    }
}

impl PlayerProfile {
    /// Export binary `TIM.SAV` compatible with `src/progress.c:save_progress`.
    pub fn to_sav_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(280);
        out.extend_from_slice(SAV_HEADER.as_bytes());
        out.push(0);
        let body_start = out.len();
        out.push(0x1A);
        out.extend_from_slice(self.name.as_bytes());
        out.push(0);
        out.push(0); // second_name
        out.extend_from_slice(&1u32.to_le_bytes()); // id
        out.extend_from_slice(&(TOTAL_PUZZLES as u16).to_le_bytes());
        out.extend_from_slice(&(self.current_puzzle as u16).to_le_bytes());
        out.push(self.volume.min(15));
        out.push(if self.music_enabled { 1 } else { 0 });
        out.push(if self.sfx_enabled { 1 } else { 0 });
        out.extend_from_slice(&0u16.to_le_bytes()); // option (advanced goals)
        out.extend_from_slice(&self.render_flags.to_le_bytes());
        for &gs in &BIN_STARTS {
            out.extend_from_slice(&(gs as u16).to_le_bytes());
        }
        for &b in &self.solved {
            out.push(if b { 1 } else { 0 });
        }
        let sum = out[body_start..]
            .iter()
            .fold(0u8, |acc, &x| acc.wrapping_add(x));
        out.push(SAV_CHECKSUM_TARGET.wrapping_sub(sum));
        out
    }

    /// Parse binary `TIM.SAV` (`src/progress.c:load_progress` / `valid_progress`).
    pub fn from_sav_bytes(data: &[u8]) -> Option<Self> {
        let nul = data.iter().position(|&b| b == 0)?;
        let body_start = nul + 1;
        if body_start >= data.len() || data[body_start] != 0x1A {
            return None;
        }
        let mut p = body_start + 1;
        let read_cstr = |pos: &mut usize| -> Option<String> {
            let end = data[*pos..].iter().position(|&b| b == 0)?;
            let s = data[*pos..*pos + end].iter().map(|&b| b as char).collect();
            *pos += end + 1;
            Some(s)
        };
        let name = read_cstr(&mut p)?;
        let _second = read_cstr(&mut p)?;
        if p + 15 > data.len() {
            return None;
        }
        p += 4; // id
        let count = u16::from_le_bytes([data[p], data[p + 1]]) as usize;
        p += 2;
        let current = u16::from_le_bytes([data[p], data[p + 1]]) as usize;
        p += 2;
        let volume = data[p].min(15);
        let music_enabled = data[p + 1] != 0;
        let sfx_enabled = data[p + 2] != 0;
        p += 3;
        p += 2; // option
        let render_flags = u16::from_le_bytes([data[p], data[p + 1]]);
        p += 2;
        if p + 14 > data.len() {
            return None;
        }
        p += 14; // group_start[7]
        let mut solved = [false; TOTAL_PUZZLES];
        for i in 0..count.min(TOTAL_PUZZLES) {
            if p + i >= data.len() {
                break;
            }
            solved[i] = (data[p + i] & 1) != 0;
        }
        Some(Self {
            name: if name.is_empty() { "Player 1".into() } else { name },
            current_puzzle: current.min(TOTAL_PUZZLES - 1),
            solved,
            volume,
            music_enabled,
            sfx_enabled,
            render_flags,
        })
    }
}

/// Seasonal holiday check ported from `src/calendar.c:init_holidays`.
pub fn holiday_flags_for_date(month: u32, day: u32, unlock_all: bool) -> [bool; 4] {
    if unlock_all {
        return [true, true, true, true];
    }
    [
        month == 2 && day == 14,  // Valentine's (type 33)
        month == 3 && day == 17,  // St. Patrick's (type 65)
        month == 10 && day == 31, // Halloween (type 32)
        month == 12 && day == 25, // Christmas (type 34)
    ]
}

#[derive(Clone, Debug)]
pub struct BinSolvedModal {
    pub bin_index: usize,
    pub gold: bool,
    pub message: String,
}

#[derive(Clone, Debug)]
pub struct PreferencesState {
    pub language_index: usize,
    pub ambient_anim: bool,
    pub info_handles: bool,
    pub holidays_unlocked: bool,
}

impl Default for PreferencesState {
    fn default() -> Self {
        Self {
            language_index: 0,
            ambient_anim: true,
            info_handles: true,
            holidays_unlocked: true,
        }
    }
}

#[derive(Clone, Debug)]
pub struct SignInState {
    pub profiles: Vec<PlayerProfile>,
    pub active_index: usize,
    pub selected: usize,
    pub new_name: String,
    pub editing_name: bool,
}

impl Default for SignInState {
    fn default() -> Self {
        Self {
            profiles: vec![PlayerProfile::default()],
            active_index: 0,
            selected: 0,
            new_name: String::new(),
            editing_name: false,
        }
    }
}

impl Tim2Engine {
    pub fn open_signin(&mut self) {
        self.signin.selected = self.signin.active_index;
        self.signin.editing_name = false;
        self.mode = ScreenMode::SignIn;
        self.fb.palette = self.assets.game_palette.clone();
    }

    pub fn open_preferences(&mut self) {
        self.mode = ScreenMode::Preferences;
        self.fb.palette = self.assets.game_palette.clone();
    }

    pub fn sync_active_profile(&mut self) {
        if let Some(p) = self.signin.profiles.get_mut(self.signin.active_index) {
            p.current_puzzle = self.current_puzzle;
            p.solved = self.solved;
            p.volume = self.cd_audio.volume;
            p.music_enabled = self.cd_audio.enabled;
            p.sfx_enabled = self.sound_enabled;
        }
    }

    pub fn switch_profile(&mut self, index: usize) {
        self.sync_active_profile();
        if let Some(p) = self.signin.profiles.get(index).cloned() {
            self.signin.active_index = index;
            self.current_puzzle = p.current_puzzle.min(TOTAL_PUZZLES - 1);
            self.solved = p.solved;
            self.cd_audio.enabled = p.music_enabled;
            self.sound_enabled = p.sfx_enabled;
            self.set_master_volume(p.volume);
            self.status_message = format!("Signed in as {}", p.name);
        }
    }

    pub fn export_profiles(&mut self) -> String {
        self.sync_active_profile();
        let mut lines = Vec::new();
        lines.push(self.signin.active_index.to_string());
        for prof in &self.signin.profiles {
            let b64 = super::editor::base64_encode(&prof.to_sav_bytes());
            lines.push(b64);
        }
        lines.join("\n")
    }

    pub fn import_profiles(&mut self, data: &str) {
        let mut lines = data.lines();
        let active: usize = lines.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        let mut loaded = Vec::new();
        for l in lines {
            if let Some(bytes) = super::editor::base64_decode(l) {
                if let Some(prof) = PlayerProfile::from_sav_bytes(&bytes) {
                    loaded.push(prof);
                }
            }
        }
        if !loaded.is_empty() {
            self.signin.profiles = loaded;
            let idx = active.min(self.signin.profiles.len() - 1);
            self.signin.active_index = idx;
            let p = self.signin.profiles[idx].clone();
            self.current_puzzle = p.current_puzzle;
            self.solved = p.solved;
            self.cd_audio.enabled = p.music_enabled;
            self.sound_enabled = p.sfx_enabled;
            self.cd_audio.volume = p.volume;
        }
    }

    pub fn check_bin_solved_trophy(&mut self, puzzle_idx: usize) {
        let all_done = self.solved.iter().all(|&b| b);
        if all_done {
            let msg = self
                .assets
                .binsolve_lines
                .get(5)
                .cloned()
                .unwrap_or_else(|| "Congratulations! You solved ALL 206 puzzles and won the GOLD CUP!".into());
            self.bin_solved_modal = Some(BinSolvedModal {
                bin_index: 5,
                gold: true,
                message: msg,
            });
            return;
        }
        let mut bin = 0;
        while bin < 5 && puzzle_idx >= BIN_STARTS[bin + 1] {
            bin += 1;
        }
        let bin_done = (BIN_STARTS[bin]..BIN_STARTS[bin + 1]).all(|i| self.solved[i]);
        if bin_done {
            let msg = self
                .assets
                .binsolve_lines
                .get(bin)
                .cloned()
                .unwrap_or_else(|| format!("You solved all puzzles in the {} bin!", BIN_NAMES[bin]));
            self.bin_solved_modal = Some(BinSolvedModal {
                bin_index: bin,
                gold: false,
                message: msg,
            });
        }
    }

    pub fn handle_signin_click(&mut self, x: i32, y: i32) {
        // Player list (`x = 132..508, y = 112..252`).
        if (132..=508).contains(&x) && (112..=252).contains(&y) {
            let row = ((y - 112) / 22) as usize;
            if row < self.signin.profiles.len() {
                self.signin.selected = row;
                self.signin.editing_name = false;
                self.sound_queue.push(SoundEvent::PlaySfx(3611));
            }
            return;
        }
        // New player name edit box (`x = 220..420, y = 264..290`).
        if (220..=420).contains(&x) && (264..=290).contains(&y) {
            self.signin.editing_name = true;
            return;
        }
        self.signin.editing_name = false;
        // Add button (`x = 428..508, y = 264..290`).
        if (428..=508).contains(&x) && (264..=290).contains(&y) {
            let name = self.signin.new_name.trim().to_string();
            if !name.is_empty() && self.signin.profiles.len() < 8 {
                let mut prof = PlayerProfile::default();
                prof.name = name;
                self.signin.profiles.push(prof);
                self.signin.selected = self.signin.profiles.len() - 1;
                self.signin.new_name.clear();
                self.profiles_dirty = true;
                self.sound_queue.push(SoundEvent::PlaySfx(3611));
            }
            return;
        }
        // Bottom action buttons (`y = 318..352`).
        if (318..=352).contains(&y) {
            if (132..=236).contains(&x) {
                // SIGN IN -> open Puzzle Picker.
                self.switch_profile(self.signin.selected);
                self.profiles_dirty = true;
                self.mode = ScreenMode::PuzzlePicker;
                self.picker_scroll = 0;
            } else if (246..=342).contains(&x) {
                // DELETE selected (keep at least 1).
                if self.signin.profiles.len() > 1 && self.signin.selected < self.signin.profiles.len() {
                    self.signin.profiles.remove(self.signin.selected);
                    self.signin.selected = self.signin.selected.min(self.signin.profiles.len() - 1);
                    self.signin.active_index = self.signin.active_index.min(self.signin.profiles.len() - 1);
                    self.profiles_dirty = true;
                    self.sound_queue.push(SoundEvent::PlaySfx(3610));
                }
            } else if (352..=436).contains(&x) {
                // EXPORT .SAV
                self.sync_active_profile();
                let bytes = self.signin.profiles[self.signin.active_index].to_sav_bytes();
                self.pending_download = Some(("TIM.SAV".into(), bytes));
            } else if (444..=508).contains(&x) {
                // BACK
                self.mode = ScreenMode::MainMenu;
                self.fb.palette = self.assets.game_palette.clone();
            }
        }
    }

    pub fn render_signin(&mut self) {
        self.fb.palette = self.assets.game_palette.clone();
        if let Some(bmp) = self.assets.bitmaps.get("SIGN_IN.BMP") {
            if let Some(tile) = bmp.frames.get(2).or_else(|| bmp.frames.first()) {
                self.fb.draw_backdrop(tile, 0, 0, 639, 479, 0, 0);
            }
        } else {
            self.fb.clear(1);
        }
        self.fb.draw_bevel_box(112, 62, 416, 316, 7, 15, 0);
        self.fb.draw_bevel_box(120, 70, 400, 300, 9, 11, 0);
        self.fb.draw_text_wrapped(&self.assets.title_font, "Player Sign-In", 128, 80, 384, 24, 14, Some(0), true, true);

        self.fb.draw_bevel_box(132, 112, 376, 140, 0, 8, 15);
        for (i, prof) in self.signin.profiles.iter().enumerate().take(6) {
            let ry = 112 + i as i32 * 22;
            if i == self.signin.selected {
                self.fb.fill_box(134, ry + 1, 372, 20, 1);
            }
            let done = prof.solved.iter().filter(|&&b| b).count();
            let active_mark = if i == self.signin.active_index { "*" } else { " " };
            let txt = format!("{} {:<16}  {}/{} solved", active_mark, prof.name, done, TOTAL_PUZZLES);
            self.fb.draw_text(&self.assets.sys_font, &txt, 142, ry + 4, 15);
        }

        self.fb.draw_text_shadow(&self.assets.small_font, "New Player:", 134, 272, 15, 0);
        let nt = if self.signin.editing_name {
            format!("{}_", self.signin.new_name)
        } else {
            self.signin.new_name.clone()
        };
        self.fb.draw_bevel_box(220, 264, 200, 26, 0, if self.signin.editing_name { 14 } else { 8 }, 15);
        self.fb.draw_text(&self.assets.sys_font, &nt, 226, 270, 15);
        self.fb.draw_bevel_box(428, 264, 80, 26, 2, 10, 0);
        self.fb.draw_text_wrapped(&self.assets.small_font, "CREATE", 428, 271, 80, 14, 15, Some(0), true, true);

        self.fb.draw_bevel_box(132, 318, 104, 34, 2, 10, 0);
        self.fb.draw_text_wrapped(&self.assets.small_font, "SIGN IN", 132, 327, 104, 16, 15, Some(0), true, true);
        self.fb.draw_bevel_box(246, 318, 96, 34, 4, 12, 0);
        self.fb.draw_text_wrapped(&self.assets.small_font, "DELETE", 246, 327, 96, 16, 15, Some(0), true, true);
        self.fb.draw_bevel_box(352, 318, 84, 34, 6, 14, 0);
        self.fb.draw_text_wrapped(&self.assets.small_font, "SAVE .SAV", 352, 327, 84, 16, 15, Some(0), true, true);
        self.fb.draw_bevel_box(444, 318, 64, 34, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.small_font, "BACK", 444, 327, 64, 16, 15, Some(0), true, true);
    }

    pub fn handle_preferences_click(&mut self, x: i32, y: i32) {
        if (148..=492).contains(&x) {
            if (114..=142).contains(&y) {
                self.sound_enabled = !self.sound_enabled;
                self.profiles_dirty = true;
            } else if (150..=178).contains(&y) {
                self.toggle_music_enabled();
                self.profiles_dirty = true;
            } else if (186..=214).contains(&y) {
                let cur = self.cd_audio.volume;
                if (356..=390).contains(&x) {
                    let next = VOLUME_STEPS.iter().rev().copied().find(|&v| v < cur).unwrap_or(0);
                    self.set_master_volume(next);
                } else if (400..=434).contains(&x) {
                    let next = VOLUME_STEPS.iter().copied().find(|&v| v > cur).unwrap_or(15);
                    self.set_master_volume(next);
                }
                self.profiles_dirty = true;
            } else if (222..=250).contains(&y) {
                self.prefs.holidays_unlocked = !self.prefs.holidays_unlocked;
                self.world.holiday_flags = holiday_flags_for_date(1, 1, self.prefs.holidays_unlocked);
                if self.world.workshop_mode {
                    self.world.rebuild_workshop_bin();
                }
                self.sound_queue.push(SoundEvent::PlaySfx(3611));
            } else if (258..=286).contains(&y) {
                self.prefs.ambient_anim = !self.prefs.ambient_anim;
                self.sound_queue.push(SoundEvent::PlaySfx(3611));
            } else if (294..=324).contains(&y) {
                let n = LANGUAGES.len();
                if (164..=200).contains(&x) {
                    self.prefs.language_index = (self.prefs.language_index + n - 1) % n;
                    self.pending_language = Some(LANGUAGES[self.prefs.language_index].1.to_string());
                } else if (440..=476).contains(&x) {
                    self.prefs.language_index = (self.prefs.language_index + 1) % n;
                    self.pending_language = Some(LANGUAGES[self.prefs.language_index].1.to_string());
                }
                self.sound_queue.push(SoundEvent::PlaySfx(3611));
            } else if (342..=374).contains(&y) && (266..=374).contains(&x) {
                self.mode = ScreenMode::MainMenu;
                self.fb.palette = self.assets.game_palette.clone();
            }
        }
    }

    pub fn render_preferences(&mut self) {
        self.fb.palette = self.assets.game_palette.clone();
        if let Some(bmp) = self.assets.bitmaps.get("SIGN_IN.BMP") {
            if let Some(tile) = bmp.frames.get(2).or_else(|| bmp.frames.first()) {
                self.fb.draw_backdrop(tile, 0, 0, 639, 479, 0, 0);
            }
        } else {
            self.fb.clear(1);
        }
        self.fb.draw_bevel_box(140, 66, 360, 322, 7, 15, 0);
        self.fb.draw_bevel_box(148, 74, 344, 306, 9, 11, 0);
        self.fb.draw_text_wrapped(&self.assets.title_font, "Preferences", 156, 82, 328, 24, 14, Some(0), true, true);

        let sfx = if self.sound_enabled { "Sound Effects: ON" } else { "Sound Effects: OFF" };
        self.fb.draw_bevel_box(164, 114, 312, 28, if self.sound_enabled { 2 } else { 4 }, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, sfx, 164, 120, 312, 16, 15, Some(0), true, true);

        let mus = if self.cd_audio.enabled { "CD Music: ON" } else { "CD Music: OFF" };
        self.fb.draw_bevel_box(164, 150, 312, 28, if self.cd_audio.enabled { 2 } else { 4 }, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, mus, 164, 156, 312, 16, 15, Some(0), true, true);

        self.fb.draw_text_shadow(&self.assets.sys_font, "Volume:", 168, 193, 15, 0);
        let pct = format!("{}%", (self.cd_audio.volume as u32) * 100 / 15);
        self.fb.draw_bevel_box(248, 186, 98, 28, 0, 8, 15);
        self.fb.draw_text_wrapped(&self.assets.sys_font, &pct, 248, 192, 98, 16, 14, Some(0), true, true);
        self.fb.draw_bevel_box(356, 186, 34, 28, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "-", 356, 192, 34, 16, 15, Some(0), true, true);
        self.fb.draw_bevel_box(400, 186, 34, 28, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "+", 400, 192, 34, 16, 15, Some(0), true, true);

        let hol = if self.prefs.holidays_unlocked { "Holiday Parts: ALL" } else { "Holiday Parts: DATE" };
        self.fb.draw_bevel_box(164, 222, 312, 28, if self.prefs.holidays_unlocked { 10 } else { 8 }, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, hol, 164, 228, 312, 16, 15, Some(0), true, true);

        let amb = if self.prefs.ambient_anim { "Ambient Anims: ON" } else { "Ambient Anims: OFF" };
        self.fb.draw_bevel_box(164, 258, 312, 28, if self.prefs.ambient_anim { 2 } else { 8 }, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, amb, 164, 264, 312, 16, 15, Some(0), true, true);

        // Language picker.
        self.fb.draw_bevel_box(164, 294, 36, 30, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "<", 164, 301, 36, 16, 15, Some(0), true, true);
        self.fb.draw_bevel_box(440, 294, 36, 30, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, ">", 440, 301, 36, 16, 15, Some(0), true, true);
        let lang_lbl = format!("Language: {}", LANGUAGES[self.prefs.language_index].0);
        self.fb.draw_bevel_box(206, 294, 228, 30, 0, 8, 15);
        self.fb.draw_text_wrapped(&self.assets.sys_font, &lang_lbl, 206, 301, 228, 16, 14, Some(0), true, true);

        self.fb.draw_bevel_box(266, 342, 108, 30, 2, 10, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "DONE", 266, 349, 108, 16, 15, Some(0), true, true);
    }

    pub fn render_bin_solved_modal(&mut self) {
        let Some(m) = self.bin_solved_modal.clone() else { return };
        self.fb.draw_bevel_box(130, 106, 380, 210, 7, 15, 0);
        self.fb.draw_bevel_box(138, 114, 364, 194, 9, 11, 0);
        let title = if m.gold { "GOLD TROPHY!" } else { "SILVER TROPHY!" };
        self.fb.draw_text_wrapped(
            &self.assets.title_font,
            title,
            146, 124, 348, 26, if m.gold { 14 } else { 15 }, Some(0), true, true,
        );
        // Simple crisp cup icon (gold = 14, silver = 7).
        let cup_col = if m.gold { 14 } else { 7 };
        self.fb.draw_bevel_box(294, 156, 52, 34, cup_col, 15, 6);
        self.fb.fill_box(312, 190, 16, 14, cup_col);
        self.fb.draw_bevel_box(298, 204, 44, 10, cup_col, 15, 6);

        self.fb.draw_text_wrapped(&self.assets.small_font, &m.message, 152, 222, 336, 44, 15, Some(0), true, true);
        self.fb.draw_bevel_box(270, 272, 100, 28, 2, 10, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "OK", 270, 278, 100, 16, 15, Some(0), true, true);
    }

    pub fn render_puzzle_splash(&mut self) {
        if self.puzzle_splash_ticks == 0 {
            return;
        }
        let mut bin = 0;
        while bin < 5 && self.current_puzzle >= BIN_STARTS[bin + 1] {
            bin += 1;
        }
        let num = self.current_puzzle - BIN_STARTS[bin] + 1;
        self.fb.draw_bevel_box(164, 134, 280, 96, 7, 15, 0);
        self.fb.draw_bevel_box(170, 140, 268, 84, 1, 11, 0);
        let hdr = format!("{}  #{}", BIN_NAMES[bin], num);
        self.fb.draw_text_wrapped(&self.assets.small_font, &hdr, 176, 150, 256, 16, 11, Some(0), true, true);
        self.fb.draw_text_wrapped(&self.assets.title_font, &self.world.name, 176, 172, 256, 26, 14, Some(0), true, true);
        self.fb.draw_text_wrapped(&self.assets.small_font, "Click or wait to begin", 176, 202, 256, 14, 7, Some(0), true, true);
    }
}
