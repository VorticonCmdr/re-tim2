use super::engine::{Tim2Engine, FIELD_LEFT, FIELD_RIGHT};
use crate::gfx::framebuffer::SoundEvent;
use std::collections::HashMap;

/// Tab-order keyboard focus ring ported from `src/actions.c`.
#[derive(Clone, Debug, Default)]
pub struct FocusOrder {
    pub ids: Vec<u16>,
    pub active_index: usize,
    pub default_id: Option<u16>,
}

impl FocusOrder {
    pub fn widget_order(&mut self, default_id: u16, ids: Vec<u16>) {
        self.default_id = Some(default_id);
        self.ids = ids;
        self.active_index = self
            .ids
            .iter()
            .position(|&x| x == default_id)
            .unwrap_or(0);
    }

    pub fn clear_order(&mut self) {
        self.ids.clear();
        self.active_index = 0;
        self.default_id = None;
    }

    pub fn move_focus(&mut self, forward: bool) -> Option<u16> {
        if self.ids.is_empty() {
            return None;
        }
        if forward {
            self.active_index = (self.active_index + 1) % self.ids.len();
        } else {
            self.active_index = (self.active_index + self.ids.len() - 1) % self.ids.len();
        }
        self.ids.get(self.active_index).copied()
    }

    pub fn current(&self) -> Option<u16> {
        self.ids.get(self.active_index).copied()
    }

    pub fn in_tab_order(&self, id: u16) -> bool {
        self.ids.contains(&id)
    }
}

/// Configurable keymap table ported from `src/keymap.c`.
#[derive(Clone, Debug, Default)]
pub struct KeymapTable {
    rules: HashMap<String, String>,
}

impl KeymapTable {
    pub fn load_keymap(&mut self, crlf_rules: &str) {
        self.rules.clear();
        for line in crlf_rules.replace('\r', "").split('\n') {
            let t = line.trim();
            if t.is_empty() || t.starts_with(';') || t.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = t.split_once('=') {
                self.rules
                    .insert(k.trim().to_ascii_lowercase(), v.trim().to_ascii_lowercase());
            }
        }
    }

    pub fn free_keymap(&mut self) {
        self.rules.clear();
    }

    pub fn translate_key(&self, key: &str) -> String {
        let lower = key.to_ascii_lowercase();
        self.rules.get(&lower).cloned().unwrap_or(lower)
    }
}

/// Hover tooltip state ported from `src/tooltip.c`.
#[derive(Clone, Debug, Default)]
pub struct TooltipState {
    pub last_text: String,
    pub hover_ticks: u32,
    pub visible: bool,
}

impl TooltipState {
    pub fn update(&mut self, text: Option<&str>) {
        match text {
            Some(t) if !t.is_empty() => {
                if self.last_text == t {
                    self.hover_ticks = self.hover_ticks.saturating_add(1);
                    if self.hover_ticks >= 12 {
                        self.visible = true;
                    }
                } else {
                    self.last_text = t.to_string();
                    self.hover_ticks = 0;
                    self.visible = false;
                }
            }
            _ => {
                self.reset();
            }
        }
    }

    pub fn reset(&mut self) {
        self.last_text.clear();
        self.hover_ticks = 0;
        self.visible = false;
    }
}

/// Help modal state ported from `src/help.c`.
#[derive(Clone, Debug, Default)]
pub struct HelpState {
    pub open: bool,
    pub topic_index: usize,
}

impl Tim2Engine {
    pub fn open_help(&mut self, topic_id: Option<u32>) {
        self.help_state.open = true;
        if let Some(tid) = topic_id {
            if let Some(pos) = self.assets.help_entries.iter().position(|(id, _)| *id == tid) {
                self.help_state.topic_index = pos;
            }
        }
        self.sound_queue.push(SoundEvent::PlaySfx(3611));
    }

    pub fn handle_help_click(&mut self, x: i32, y: i32) -> bool {
        if !self.help_state.open {
            return false;
        }
        if !(128..=512).contains(&x) || !(70..=342).contains(&y) {
            self.help_state.open = false;
            return true;
        }
        let n = self.assets.help_entries.len().max(1);
        if (298..=328).contains(&y) {
            if (148..=226).contains(&x) {
                self.help_state.topic_index = (self.help_state.topic_index + n - 1) % n;
                self.sound_queue.push(SoundEvent::PlaySfx(3611));
            } else if (234..=312).contains(&x) {
                self.help_state.topic_index = (self.help_state.topic_index + 1) % n;
                self.sound_queue.push(SoundEvent::PlaySfx(3611));
            } else if (404..=492).contains(&x) {
                self.help_state.open = false;
            }
        }
        true
    }

    pub fn render_help_modal(&mut self) {
        if !self.help_state.open {
            return;
        }
        self.fb.draw_bevel_box(128, 70, 384, 272, 7, 15, 0);
        self.fb.draw_bevel_box(136, 78, 368, 256, 9, 11, 0);
        let (tid, body) = self
            .assets
            .help_entries
            .get(self.help_state.topic_index)
            .cloned()
            .unwrap_or((0, "Space: Run/Stop | R: Reset | Z: Rewind | D: Duplicate | H: Hints | F: Flip | Q/E: Rotate | +/-: Resize | Del: Remove | M: Music Box | F1: Help | F12: Screenshot (.LBM)".into()));
        let hdr = format!(
            "TIM2 Help  ({}/{})",
            self.help_state.topic_index + 1,
            self.assets.help_entries.len().max(1)
        );
        self.fb.draw_text_wrapped(&self.assets.title_font, &hdr, 144, 86, 352, 22, 14, Some(0), true, true);
        let id_lbl = if tid > 0 { format!("Topic #{}", tid) } else { "Quick Keys".into() };
        self.fb.draw_text_shadow(&self.assets.small_font, &id_lbl, 148, 114, 11, 0);
        self.fb.draw_bevel_box(146, 130, 348, 158, 0, 8, 15);
        self.fb.draw_text_wrapped(&self.assets.sys_font, &body, 156, 140, 328, 138, 15, Some(0), false, false);

        self.fb.draw_bevel_box(148, 298, 78, 28, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.small_font, "PREV", 148, 305, 78, 14, 15, Some(0), true, true);
        self.fb.draw_bevel_box(234, 298, 78, 28, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.small_font, "NEXT", 234, 305, 78, 14, 15, Some(0), true, true);
        self.fb.draw_bevel_box(404, 298, 88, 28, 2, 10, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "CLOSE", 404, 304, 88, 16, 15, Some(0), true, true);
    }

    pub fn current_tooltip_text(&self) -> Option<&'static str> {
        if self.mode != super::engine::ScreenMode::Playfield || self.world.running {
            return None;
        }
        let x = self.mouse_x;
        let y = self.mouse_y;
        if x < FIELD_LEFT {
            if self.world.workshop_mode || self.test_snapshot.is_some() {
                if y < 38 { return Some("Main Menu"); }
                if y < 90 { return Some("Save / Load .LEV"); }
                if y < 140 { return Some("Gravity, Air & Color"); }
                if y < 190 { return Some("Lock All & Hints"); }
                if y < 240 { return Some("Test / Edit Puzzle"); }
                if y < 290 { return Some("New Empty Level"); }
                if y < 340 { return Some("Music & Sound"); }
                return Some("Professor Tim Tips");
            } else {
                if y < 38 { return Some("Main Menu"); }
                if y < 86 { return Some("Puzzle List"); }
                if y < 130 { return Some("Reset Puzzle"); }
                if y < 174 { return Some("Toggle Hints"); }
                if y < 218 { return Some("Gravity & Color"); }
                if y < 262 { return Some("Music & Sound"); }
                if y < 318 { return Some("Previous Puzzle"); }
                return Some("Next Puzzle");
            }
        }
        if x >= FIELD_RIGHT {
            if y < 70 { return Some("Run / Stop (Space)"); }
            if y >= 312 && y <= 336 {
                return if self.world.workshop_mode && x < 600 {
                    Some("Foreground / Scenery")
                } else {
                    Some("Show / Hide Scenery")
                };
            }
            if y >= 340 {
                return if x < 600 { Some("Scroll Bin Up") } else { Some("Scroll Bin Down") };
            }
        }
        None
    }

    pub fn render_tooltip(&mut self) {
        if !self.tooltip.visible || self.tooltip.last_text.is_empty() {
            return;
        }
        let text = self.tooltip.last_text.clone();
        let w = (self.assets.small_font.measure_text(&text) + 12).clamp(64, 210);
        let h = 18;
        let x = (self.mouse_x + 14).clamp(4, 636 - w);
        let y = (self.mouse_y - 22).clamp(4, 476 - h);
        self.fb.fill_rect_outlined(x, y, w, h, 14, 0);
        self.fb.draw_text(&self.assets.small_font, &text, x + 6, y + 5, 0);
    }

    /// Duplicate currently selected unlocked part (`src/tools.c:duplicate_part`).
    pub fn duplicate_selected_part(&mut self) -> bool {
        if self.world.running {
            return false;
        }
        let Some(id) = self.selected else {
            return false;
        };
        let Some(orig) = self.world.part(id).cloned() else {
            return false;
        };
        if (orig.flags & 0x8000) != 0 || matches!(orig.part_type, 8 | 10 | 76) {
            self.sound_queue.push(SoundEvent::PlaySfx(3620));
            return false;
        }
        if !self.h2h.can_pick_from_bin() {
            self.sound_queue.push(SoundEvent::PlaySfx(3620));
            return false;
        }
        if !self.world.workshop_mode {
            let lookup_type = if orig.part_type == 55 { 22 } else { orig.part_type };
            let slot_idx = self
                .world
                .bin_slots
                .iter()
                .position(|s| s.part_type == lookup_type);
            let Some(si) = slot_idx else {
                self.sound_queue.push(SoundEvent::PlaySfx(3620));
                return false;
            };
            let new_id = self.world.spawn_part_from_bin(
                si,
                orig.pos.0 + 16,
                orig.pos.1 + 16,
                &self.assets.part_anims,
            );
            if let Some(nid) = new_id {
                if lookup_type == 22 {
                    self.spawn_paired_explosives(nid, false);
                }
                self.selected = Some(nid);
                self.h2h.record_bin_pick(nid);
                self.sound_queue.push(SoundEvent::PlaySfx(3611));
                return true;
            }
            return false;
        }
        let is_static = (orig.flags & 0x4000) != 0;
        let spawn_type = if orig.part_type == 55 { 22 } else { orig.part_type };
        let nid = self.world.spawn_created_part(
            spawn_type,
            orig.pos.0 + 16,
            orig.pos.1 + 16,
            Some(is_static),
        );
        if let Some(np) = self.world.part_mut(nid) {
            if orig.part_type != 55 {
                np.size = orig.size;
                np.default_size = orig.default_size;
                np.extent = orig.extent;
                np.frame = orig.frame;
                np.saved_frame = orig.saved_frame;
                np.flags2 = orig.flags2;
                np.saved_flags2 = orig.saved_flags2;
                np.span_a = orig.span_a;
            }
        }
        self.world.reset_part(nid, &self.assets.part_anims);
        if spawn_type == 22 {
            self.spawn_paired_explosives(nid, false);
        }
        self.selected = Some(nid);
        self.sound_queue.push(SoundEvent::PlaySfx(3611));
        true
    }
}
