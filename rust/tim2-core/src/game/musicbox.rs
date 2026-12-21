use super::engine::Tim2Engine;
use crate::gfx::framebuffer::SoundEvent;
use crate::res::audio_bank::{cd_track_for_sound_id, CdAudioCmd};

/// Exact volume steps from `src/musicbox.c:33`.
pub const VOLUME_STEPS: [u8; 7] = [0, 3, 5, 8, 10, 13, 15];

#[derive(Clone, Debug, Default)]
pub struct MusicBoxState {
    pub open: bool,
    pub track_index: usize,
    pub effect_index: usize,
}

impl Tim2Engine {
    pub fn open_music_box(&mut self) {
        self.music_box.open = true;
        self.show_gravity = false;
        self.info_part = None;
        self.prog_part = None;
        if let Some(pos) = self
            .assets
            .music_tracks
            .iter()
            .position(|(id, _)| *id == self.world.sound_id)
        {
            self.music_box.track_index = pos;
        }
        self.sound_queue.push(SoundEvent::PlaySfx(3611));
    }

    pub fn play_level_music(&mut self, sound_id: i32) {
        if let Some(cmd) = self.cd_audio.play(sound_id) {
            self.cd_cmd_queue.push(cmd);
        }
    }

    pub fn on_cd_track_ended(&mut self) {
        if let Some(cmd) = self.cd_audio.on_track_ended() {
            self.cd_cmd_queue.push(cmd);
        }
    }

    pub fn drain_cd_commands(&mut self) -> Vec<CdAudioCmd> {
        std::mem::take(&mut self.cd_cmd_queue)
    }

    pub fn set_master_volume(&mut self, vol: u8) {
        let clamped = vol.min(15);
        self.cd_audio.volume = clamped;
        self.cd_cmd_queue.push(CdAudioCmd::SetMusicVolume(clamped));
        self.cd_cmd_queue.push(CdAudioCmd::SetSfxVolume(clamped));
    }

    pub fn toggle_music_enabled(&mut self) {
        self.cd_audio.enabled = !self.cd_audio.enabled;
        if self.cd_audio.enabled {
            let sid = self.cd_audio.requested_id.unwrap_or(self.world.sound_id);
            if let Some(cmd) = self.cd_audio.play(sid) {
                self.cd_cmd_queue.push(cmd);
            }
        } else if let Some(cmd) = self.cd_audio.pause() {
            self.cd_cmd_queue.push(cmd);
        }
    }

    pub fn handle_music_box_click(&mut self, x: i32, y: i32) -> bool {
        if !self.music_box.open {
            return false;
        }
        if !(148..=492).contains(&x) || !(72..=342).contains(&y) {
            self.music_box.open = false;
            return true;
        }
        // Music On/Off + Mode row (`y = 112..138`).
        if (112..=138).contains(&y) {
            if (164..=292).contains(&x) {
                self.toggle_music_enabled();
                self.sound_queue.push(SoundEvent::PlaySfx(3611));
            } else if (302..=476).contains(&x) {
                self.cd_audio.mode = match self.cd_audio.mode {
                    1 => 2,
                    2 => 3,
                    _ => 1,
                };
                self.sound_queue.push(SoundEvent::PlaySfx(3611));
            }
            return true;
        }
        // Music Track selector (`y = 148..178`).
        if (148..=178).contains(&y) && !self.assets.music_tracks.is_empty() {
            let n = self.assets.music_tracks.len();
            if (164..=200).contains(&x) {
                self.music_box.track_index = (self.music_box.track_index + n - 1) % n;
            } else if (440..=476).contains(&x) {
                self.music_box.track_index = (self.music_box.track_index + 1) % n;
            } else if (206..=434).contains(&x) {
                // Click track name to preview immediately.
            } else {
                return true;
            }
            let (id, _) = self.assets.music_tracks[self.music_box.track_index].clone();
            self.world.sound_id = id;
            self.play_level_music(id);
            return true;
        }
        // SFX On/Off row (`y = 192..218`).
        if (192..=218).contains(&y) && (164..=292).contains(&x) {
            self.sound_enabled = !self.sound_enabled;
            if self.sound_enabled {
                self.sound_queue.push(SoundEvent::PlaySfx(3611));
            }
            return true;
        }
        // SFX Preview selector (`y = 226..256`).
        if (226..=256).contains(&y) && !self.assets.sound_names.is_empty() {
            let n = self.assets.sound_names.len();
            if (164..=200).contains(&x) {
                self.music_box.effect_index = (self.music_box.effect_index + n - 1) % n;
            } else if (440..=476).contains(&x) {
                self.music_box.effect_index = (self.music_box.effect_index + 1) % n;
            } else if !(206..=434).contains(&x) {
                return true;
            }
            let (eid, _) = self.assets.sound_names[self.music_box.effect_index].clone();
            self.sound_queue.push(SoundEvent::PlaySfx(eid as u32));
            return true;
        }
        // Volume bar (`y = 268..294`, `VOLUME_STEPS`).
        if (268..=294).contains(&y) {
            let cur = self.cd_audio.volume;
            if (348..=382).contains(&x) {
                let next = VOLUME_STEPS
                    .iter()
                    .rev()
                    .copied()
                    .find(|&v| v < cur)
                    .unwrap_or(0);
                self.set_master_volume(next);
            } else if (390..=424).contains(&x) {
                let next = VOLUME_STEPS
                    .iter()
                    .copied()
                    .find(|&v| v > cur)
                    .unwrap_or(15);
                self.set_master_volume(next);
            } else if (232..=340).contains(&x) {
                let frac = (x - 232) as f32 / 108.0;
                let idx = ((frac * 6.0).round() as usize).min(6);
                self.set_master_volume(VOLUME_STEPS[idx]);
            }
            return true;
        }
        // Close button (`y = 304..332`).
        if (304..=332).contains(&y) && (266..=374).contains(&x) {
            self.music_box.open = false;
            return true;
        }
        true
    }

    pub fn render_music_box(&mut self) {
        if !self.music_box.open {
            return;
        }
        self.fb.draw_bevel_box(148, 72, 344, 270, 7, 15, 0);
        self.fb.draw_bevel_box(156, 80, 328, 254, 9, 11, 0);
        self.fb.draw_text_wrapped(
            &self.assets.title_font,
            "Music & Sound",
            160, 86, 320, 22, 14, Some(0), true, true,
        );

        // Music toggle + mode.
        let m_lbl = if self.cd_audio.enabled { "Music: ON" } else { "Music: OFF" };
        self.fb.draw_bevel_box(164, 112, 128, 26, if self.cd_audio.enabled { 2 } else { 4 }, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.small_font, m_lbl, 164, 118, 128, 14, 15, Some(0), true, true);
        let mode_lbl = match self.cd_audio.mode {
            1 => "Mode: Loop Track",
            2 => "Mode: Sequential",
            _ => "Mode: Shuffle",
        };
        self.fb.draw_bevel_box(302, 112, 174, 26, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.small_font, mode_lbl, 302, 118, 174, 14, 15, Some(0), true, true);

        // Music track selector.
        self.fb.draw_bevel_box(164, 148, 36, 28, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "<", 164, 154, 36, 16, 15, Some(0), true, true);
        self.fb.draw_bevel_box(440, 148, 36, 28, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, ">", 440, 154, 36, 16, 15, Some(0), true, true);
        let tlabel = self
            .assets
            .music_tracks
            .get(self.music_box.track_index)
            .map(|(id, name)| {
                let cd = cd_track_for_sound_id(*id).map(|t| format!(" [CD {}]", t)).unwrap_or_default();
                format!("{}{}", name, cd)
            })
            .unwrap_or_else(|| "No Tracks".into());
        self.fb.draw_bevel_box(206, 148, 228, 28, 0, 8, 15);
        self.fb.draw_text_wrapped(&self.assets.small_font, &tlabel, 208, 155, 224, 14, 14, Some(0), true, true);

        // SFX toggle.
        let s_lbl = if self.sound_enabled { "SFX: ON" } else { "SFX: OFF" };
        self.fb.draw_bevel_box(164, 192, 128, 26, if self.sound_enabled { 2 } else { 4 }, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.small_font, s_lbl, 164, 198, 128, 14, 15, Some(0), true, true);
        self.fb.draw_text_shadow(&self.assets.small_font, "Click arrows to preview SFX:", 302, 200, 15, 0);

        // SFX preview selector.
        self.fb.draw_bevel_box(164, 226, 36, 28, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "<", 164, 232, 36, 16, 15, Some(0), true, true);
        self.fb.draw_bevel_box(440, 226, 36, 28, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, ">", 440, 232, 36, 16, 15, Some(0), true, true);
        let elabel = self
            .assets
            .sound_names
            .get(self.music_box.effect_index)
            .map(|(id, name)| format!("{} ({})", name, id))
            .unwrap_or_else(|| "SFX".into());
        self.fb.draw_bevel_box(206, 226, 228, 28, 0, 8, 15);
        self.fb.draw_text_wrapped(&self.assets.small_font, &elabel, 208, 233, 224, 14, 15, Some(0), true, true);

        // Volume bar.
        self.fb.draw_text_shadow(&self.assets.small_font, "Volume:", 168, 276, 15, 0);
        self.fb.draw_bevel_box(232, 271, 108, 20, 0, 8, 15);
        let vw = ((self.cd_audio.volume.min(15) as i32) * 104) / 15;
        if vw > 0 {
            self.fb.fill_box(234, 273, vw, 16, 10);
        }
        let vtxt = format!("{}%", ((self.cd_audio.volume as u32) * 100) / 15);
        self.fb.draw_text_wrapped(&self.assets.small_font, &vtxt, 232, 275, 108, 12, 15, Some(0), true, true);
        self.fb.draw_bevel_box(348, 268, 34, 26, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "-", 348, 272, 34, 16, 15, Some(0), true, true);
        self.fb.draw_bevel_box(390, 268, 34, 26, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "+", 390, 272, 34, 16, 15, Some(0), true, true);

        // Close button.
        self.fb.draw_bevel_box(266, 304, 108, 26, 2, 10, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "DONE", 266, 309, 108, 16, 15, Some(0), true, true);
    }
}
