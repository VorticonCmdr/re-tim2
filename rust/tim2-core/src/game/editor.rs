use super::engine::{
    Tim2Engine, BIN_NAMES, BIN_STARTS, FIELD_BOTTOM, FIELD_LEFT, FIELD_RIGHT, FIELD_TOP,
};
use crate::gfx::framebuffer::SoundEvent;
use crate::res::level::LevelData;
use crate::sim::part::{Goal, Hint, PartId};

#[derive(Clone, Debug)]
pub struct CustomLevelEntry {
    pub filename: String,
    pub title: String,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditModal {
    None,
    FileDialog {
        saving: bool,
        tab_builtin: bool,
        selected: usize,
        scroll: usize,
        filename: String,
        title: String,
        /// `0` = none, `1` = filename, `2` = title
        focus_field: u8,
        bin: usize,
    },
    GoalEditor {
        part_id: PartId,
        /// `0` = None, `1` = In Area, `2` = Above Top, `3` = Below Bottom, `4` = Gone, `5` = Frame Range
        mode_kind: u8,
        rect: (i32, i32, i32, i32),
        frame_first: i32,
        frame_last: i32,
        count: i32,
        delay: u32,
        /// `0` = none, `1` = level name, `2` = goal text
        editing_text: u8,
    },
    HintLockDialog {
        selected_hint: usize,
        editing_text: bool,
        placing_hint: bool,
    },
    SelectingGoalArea {
        part_id: PartId,
        drag_start: Option<(i32, i32)>,
        saved_mode: u8,
        saved_frame_first: i32,
        saved_frame_last: i32,
        saved_count: i32,
        saved_delay: u32,
    },
}

const B64_CHARS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(input: &[u8]) -> String {
    let mut out = String::with_capacity((input.len() + 2) / 3 * 4);
    let mut i = 0;
    while i < input.len() {
        let b0 = input[i] as u32;
        let b1 = if i + 1 < input.len() { input[i + 1] as u32 } else { 0 };
        let b2 = if i + 2 < input.len() { input[i + 2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64_CHARS[((triple >> 18) & 0x3F) as usize] as char);
        out.push(B64_CHARS[((triple >> 12) & 0x3F) as usize] as char);
        if i + 1 < input.len() {
            out.push(B64_CHARS[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if i + 2 < input.len() {
            out.push(B64_CHARS[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        i += 3;
    }
    out
}

pub fn base64_decode(input: &str) -> Option<Vec<u8>> {
    let mut val = [0xFFu8; 128];
    for (i, &c) in B64_CHARS.iter().enumerate() {
        val[c as usize] = i as u8;
    }
    let clean: Vec<u8> = input
        .bytes()
        .filter(|&b| !b.is_ascii_whitespace())
        .collect();
    if clean.len() % 4 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(clean.len() / 4 * 3);
    for chunk in clean.chunks(4) {
        let a = *val.get(chunk[0] as usize)?;
        let b = *val.get(chunk[1] as usize)?;
        if a == 0xFF || b == 0xFF {
            return None;
        }
        let c = if chunk[2] == b'=' { 0 } else { *val.get(chunk[2] as usize)? };
        let d = if chunk[3] == b'=' { 0 } else { *val.get(chunk[3] as usize)? };
        if (chunk[2] != b'=' && c == 0xFF) || (chunk[3] != b'=' && d == 0xFF) {
            return None;
        }
        let triple = ((a as u32) << 18) | ((b as u32) << 12) | ((c as u32) << 6) | (d as u32);
        out.push(((triple >> 16) & 0xFF) as u8);
        if chunk[2] != b'=' {
            out.push(((triple >> 8) & 0xFF) as u8);
        }
        if chunk[3] != b'=' {
            out.push((triple & 0xFF) as u8);
        }
    }
    Some(out)
}

pub fn sanitize_lev_filename(name: &str) -> String {
    let base: String = name
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-' || *c == '.')
        .collect();
    let stem = base
        .strip_suffix(".LEV")
        .or_else(|| base.strip_suffix(".lev"))
        .unwrap_or(&base);
    let clean = if stem.is_empty() { "CUSTOM" } else { stem };
    let truncated: String = clean.chars().take(12).collect();
    format!("{}.LEV", truncated.to_ascii_uppercase())
}

impl Tim2Engine {
    pub fn is_editing_mode(&self) -> bool {
        self.world.workshop_mode && self.test_snapshot.is_none()
    }

    /// Serialize custom levels as newline-delimited `filename\ttitle\tbase64` records for `localStorage`.
    pub fn export_custom_levels(&self) -> String {
        self.custom_levels
            .iter()
            .map(|e| {
                let fn_clean = e.filename.replace(['\t', '\n', '\r'], "_");
                let title_clean = e.title.replace(['\t', '\n', '\r'], " ");
                format!("{}\t{}\t{}", fn_clean, title_clean, base64_encode(&e.bytes))
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Load custom levels from newline-delimited `filename\ttitle\tbase64` records.
    pub fn import_custom_levels(&mut self, data: &str) {
        self.custom_levels.clear();
        for line in data.lines() {
            let mut parts = line.splitn(3, '\t');
            let (Some(fname), Some(title), Some(b64)) = (parts.next(), parts.next(), parts.next()) else {
                continue;
            };
            if let Some(bytes) = base64_decode(b64) {
                if LevelData::from_bytes(&bytes).is_ok() {
                    self.custom_levels.push(CustomLevelEntry {
                        filename: sanitize_lev_filename(fname),
                        title: title.to_string(),
                        bytes,
                    });
                }
            }
        }
    }

    /// Import an uploaded `.LEV` file into the custom library and open it in the Editor.
    pub fn import_level_bytes(&mut self, filename: &str, bytes: &[u8]) -> Result<(), String> {
        let lev = LevelData::from_bytes(bytes)?;
        let fname = sanitize_lev_filename(filename);
        let title = if lev.name.is_empty() {
            fname.clone()
        } else {
            lev.name.clone()
        };
        if let Some(existing) = self.custom_levels.iter_mut().find(|e| e.filename == fname) {
            existing.title = title;
            existing.bytes = bytes.to_vec();
        } else {
            self.custom_levels.push(CustomLevelEntry {
                filename: fname.clone(),
                title,
                bytes: bytes.to_vec(),
            });
        }
        self.test_snapshot = None;
        self.world.load_level(&lev, &self.assets.part_anims, false);
        self.selected = None;
        self.bin_scroll = 0;
        self.edit_modal = EditModal::None;
        self.fb.palette = self.assets.game_palette.clone();
        self.mode = super::engine::ScreenMode::Playfield;
        self.status_message = format!("Imported {}", fname);
        self.sound_queue.push(SoundEvent::PlaySfx(3611));
        Ok(())
    }

    pub fn take_download_request(&mut self) -> Option<(String, Vec<u8>)> {
        self.pending_download.take()
    }

    pub fn open_file_dialog(&mut self, saving: bool) {
        let suggested = sanitize_lev_filename(&if self.world.name.is_empty() {
            format!("MYLEV{}", self.custom_levels.len() + 1)
        } else {
            self.world.name.clone()
        });
        let title = if self.world.name.is_empty() {
            "My Custom Level".into()
        } else {
            self.world.name.clone()
        };
        self.edit_modal = EditModal::FileDialog {
            saving,
            tab_builtin: false,
            selected: 0,
            scroll: 0,
            filename: suggested,
            title,
            focus_field: if saving { 2 } else { 0 },
            bin: 0,
        };
        self.show_gravity = false;
        self.info_part = None;
        self.prog_part = None;
    }

    pub fn open_goal_editor(&mut self, part_id: PartId) {
        let existing = self.world.goals.iter().find(|g| g.part_id == Some(part_id)).cloned();
        let (mode_kind, rect, frame_first, frame_last, count) = if let Some(g) = existing {
            let kind = if g.w == -1 {
                4
            } else if g.w > 0 && g.h > 0 {
                if g.y <= 0 && g.h <= 40 && g.w >= 480 {
                    2
                } else if g.y >= 340 && g.w >= 480 {
                    3
                } else {
                    1
                }
            } else {
                5
            };
            (kind, (g.x, g.y, g.w.max(40), g.h.max(40)), g.first, g.last, g.count)
        } else {
            let (px, py) = self
                .world
                .part(part_id)
                .map(|p| p.pos)
                .unwrap_or((160, 140));
            (0, (px, py, 80, 64), 0, 0, 0)
        };
        self.edit_modal = EditModal::GoalEditor {
            part_id,
            mode_kind,
            rect,
            frame_first,
            frame_last,
            count,
            delay: self.world.goal_delay,
            editing_text: 0,
        };
    }

    pub fn open_hint_lock_dialog(&mut self) {
        let sel = if self.world.hints.is_empty() { 0 } else { 0 };
        self.edit_modal = EditModal::HintLockDialog {
            selected_hint: sel,
            editing_text: false,
            placing_hint: false,
        };
    }

    /// Authentic Test Puzzle toggle (`mode == 8`, `src/panel.c:216-245`).
    pub fn toggle_test_puzzle(&mut self) {
        if self.world.running {
            self.world.end_run();
        }
        self.selected = None;
        self.edit_modal = EditModal::None;
        if let Some(snap) = self.test_snapshot.take() {
            // Restore full editable level.
            self.world.load_level(&snap, &self.assets.part_anims, false);
            self.bin_scroll = 0;
            self.show_solved_banner = false;
            self.status_message = "Returned to Edit Mode".into();
            self.sound_queue.push(SoundEvent::PlaySfx(3611));
        } else if self.world.workshop_mode {
            // Snapshot editor state and playtest with locked parts fixed & unlocked parts in bin.
            let snap = self.world.export_level_data();
            self.world.load_level(&snap, &self.assets.part_anims, true);
            self.test_snapshot = Some(snap);
            self.bin_scroll = 0;
            self.show_solved_banner = false;
            self.status_message = "TEST MODE — Unlocked parts moved to bin (click EDIT to return)".into();
            self.sound_queue.push(SoundEvent::PlaySfx(3611));
        }
    }

    fn apply_goal_editor(&mut self) {
        if let EditModal::GoalEditor {
            part_id,
            mode_kind,
            rect,
            frame_first,
            frame_last,
            count,
            delay,
            ..
        } = self.edit_modal.clone()
        {
            self.world.goal_delay = delay;
            self.world.goals.retain(|g| g.part_id != Some(part_id));
            let ptype = self.world.part(part_id).map(|p| p.part_type).unwrap_or(0);
            let goal = match mode_kind {
                1 => Some(Goal {
                    part_id: Some(part_id),
                    part_type: ptype,
                    first: 0,
                    last: 0,
                    count,
                    x: rect.0,
                    y: rect.1,
                    w: rect.2.max(16),
                    h: rect.3.max(16),
                }),
                2 => Some(Goal {
                    part_id: Some(part_id),
                    part_type: ptype,
                    first: 0,
                    last: 0,
                    count,
                    x: -64,
                    y: -64,
                    w: 640,
                    h: 80,
                }),
                3 => Some(Goal {
                    part_id: Some(part_id),
                    part_type: ptype,
                    first: 0,
                    last: 0,
                    count,
                    x: -64,
                    y: 350,
                    w: 640,
                    h: 120,
                }),
                4 => Some(Goal {
                    part_id: Some(part_id),
                    part_type: ptype,
                    first: 0,
                    last: 0,
                    count,
                    x: 0,
                    y: 0,
                    w: -1,
                    h: -1,
                }),
                5 => Some(Goal {
                    part_id: Some(part_id),
                    part_type: ptype,
                    first: frame_first,
                    last: frame_last.max(frame_first),
                    count,
                    x: 0,
                    y: 0,
                    w: 0,
                    h: 0,
                }),
                _ => None,
            };
            if let Some(g) = goal {
                self.world.goals.push(g);
            }
            self.world.goals_enabled = if self.world.goals.is_empty() { 0 } else { 1 };
        }
    }

    pub fn save_current_to_custom(&mut self, filename: &str, title: &str) -> String {
        let fname = sanitize_lev_filename(filename);
        let t = if title.trim().is_empty() {
            fname.clone()
        } else {
            title.trim().to_string()
        };
        self.world.name = t.clone();
        let lev = self.world.export_level_data();
        let bytes = lev.to_bytes();
        if let Some(existing) = self.custom_levels.iter_mut().find(|e| e.filename == fname) {
            existing.title = t;
            existing.bytes = bytes;
        } else {
            self.custom_levels.push(CustomLevelEntry {
                filename: fname.clone(),
                title: t,
                bytes,
            });
        }
        self.custom_levels_dirty = true;
        fname
    }

    pub fn handle_edit_modal_click(&mut self, x: i32, y: i32) -> bool {
        match self.edit_modal.clone() {
            EditModal::None => false,
            EditModal::SelectingGoalArea {
                part_id,
                saved_mode,
                saved_frame_first,
                saved_frame_last,
                saved_count,
                saved_delay,
                ..
            } => {
                if x >= FIELD_LEFT && x <= FIELD_RIGHT && y >= FIELD_TOP && y <= FIELD_BOTTOM {
                    let wx = x - FIELD_LEFT + self.origin_x;
                    let wy = y - FIELD_TOP + self.origin_y;
                    self.edit_modal = EditModal::SelectingGoalArea {
                        part_id,
                        drag_start: Some((wx, wy)),
                        saved_mode,
                        saved_frame_first,
                        saved_frame_last,
                        saved_count,
                        saved_delay,
                    };
                } else {
                    self.edit_modal = EditModal::GoalEditor {
                        part_id,
                        mode_kind: saved_mode,
                        rect: (100, 100, 80, 64),
                        frame_first: saved_frame_first,
                        frame_last: saved_frame_last,
                        count: saved_count,
                        delay: saved_delay,
                        editing_text: 0,
                    };
                }
                true
            }
            EditModal::FileDialog {
                mut saving,
                mut tab_builtin,
                mut selected,
                mut scroll,
                mut filename,
                mut title,
                mut focus_field,
                mut bin,
            } => {
                // Outside dialog closes it.
                if !(100..=540).contains(&x) || !(36..=366).contains(&y) {
                    self.edit_modal = EditModal::None;
                    return true;
                }
                // Tabs: Custom / Built-in (`y = 66..90`).
                if (66..=90).contains(&y) {
                    if (116..=226).contains(&x) {
                        tab_builtin = false;
                        selected = 0;
                        scroll = 0;
                    } else if (232..=342).contains(&x) {
                        tab_builtin = true;
                        selected = 0;
                        scroll = 0;
                    } else if (356..=436).contains(&x) {
                        saving = false;
                    } else if (442..=524).contains(&x) {
                        saving = true;
                        focus_field = 2;
                    }
                    self.edit_modal = EditModal::FileDialog {
                        saving,
                        tab_builtin,
                        selected,
                        scroll,
                        filename,
                        title,
                        focus_field,
                        bin,
                    };
                    return true;
                }
                // Built-in bin selector (`y = 94..116`).
                if tab_builtin && (94..=116).contains(&y) {
                    for b in 0..6 {
                        let tx = 116 + b as i32 * 68;
                        if x >= tx && x < tx + 66 {
                            bin = b;
                            selected = 0;
                            scroll = 0;
                            break;
                        }
                    }
                    self.edit_modal = EditModal::FileDialog {
                        saving,
                        tab_builtin,
                        selected,
                        scroll,
                        filename,
                        title,
                        focus_field,
                        bin,
                    };
                    return true;
                }
                // Scroll buttons (`x = 486..526`).
                let list_top = if tab_builtin { 120 } else { 98 };
                let list_rows = if tab_builtin { 7 } else { 8 };
                let total_items = if tab_builtin {
                    BIN_STARTS[bin + 1] - BIN_STARTS[bin]
                } else {
                    self.custom_levels.len()
                };
                if x >= 486 && x <= 526 {
                    if y >= list_top && y <= list_top + 28 && scroll > 0 {
                        scroll -= 1;
                    } else if y >= list_top + 112 && y <= list_top + 140 && scroll + list_rows < total_items {
                        scroll += 1;
                    }
                    self.edit_modal = EditModal::FileDialog {
                        saving,
                        tab_builtin,
                        selected,
                        scroll,
                        filename,
                        title,
                        focus_field,
                        bin,
                    };
                    return true;
                }
                // List rows (`x = 116..480`).
                if x >= 116 && x <= 480 && y >= list_top && y < list_top + (list_rows as i32) * 18 {
                    let row = ((y - list_top) / 18) as usize;
                    let idx = scroll + row;
                    if idx < total_items {
                        selected = idx;
                        if !tab_builtin {
                            if let Some(e) = self.custom_levels.get(idx) {
                                filename = e.filename.clone();
                                title = e.title.clone();
                            }
                        }
                    }
                    self.edit_modal = EditModal::FileDialog {
                        saving,
                        tab_builtin,
                        selected,
                        scroll,
                        filename,
                        title,
                        focus_field,
                        bin,
                    };
                    return true;
                }
                // Text input boxes (`y = 258..280` filename, `y = 286..308` title).
                if (258..=280).contains(&y) && (184..=522).contains(&x) {
                    focus_field = 1;
                    self.edit_modal = EditModal::FileDialog {
                        saving,
                        tab_builtin,
                        selected,
                        scroll,
                        filename,
                        title,
                        focus_field,
                        bin,
                    };
                    return true;
                }
                if (286..=308).contains(&y) && (184..=522).contains(&x) {
                    focus_field = 2;
                    self.edit_modal = EditModal::FileDialog {
                        saving,
                        tab_builtin,
                        selected,
                        scroll,
                        filename,
                        title,
                        focus_field,
                        bin,
                    };
                    return true;
                }
                // Bottom action buttons (`y = 322..352`).
                if (322..=352).contains(&y) {
                    if (116..=188).contains(&x) {
                        // Primary SAVE or LOAD button.
                        if saving && !tab_builtin {
                            let saved_name = self.save_current_to_custom(&filename, &title);
                            self.status_message = format!("Saved {}", saved_name);
                            self.sound_queue.push(SoundEvent::PlaySfx(3611));
                            self.edit_modal = EditModal::None;
                        } else if tab_builtin {
                            let gi = BIN_STARTS[bin] + selected;
                            let _ = self.load_puzzle(gi, false);
                            self.test_snapshot = None;
                            self.edit_modal = EditModal::None;
                            self.status_message = format!("Loaded built-in #{} into Editor", gi + 1);
                            self.sound_queue.push(SoundEvent::PlaySfx(3611));
                        } else if let Some(entry) = self.custom_levels.get(selected).cloned() {
                            if let Ok(lev) = LevelData::from_bytes(&entry.bytes) {
                                self.test_snapshot = None;
                                self.world.load_level(&lev, &self.assets.part_anims, false);
                                self.selected = None;
                                self.bin_scroll = 0;
                                self.edit_modal = EditModal::None;
                                self.status_message = format!("Loaded {}", entry.filename);
                                self.sound_queue.push(SoundEvent::PlaySfx(3611));
                            }
                        } else {
                            self.sound_queue.push(SoundEvent::PlaySfx(3620));
                        }
                    } else if (194..=264).contains(&x) {
                        // Export `.LEV` download.
                        let fname = sanitize_lev_filename(&filename);
                        let bytes = self.world.export_level_data().to_bytes();
                        self.pending_download = Some((fname.clone(), bytes));
                        self.status_message = format!("Exported {}", fname);
                        self.sound_queue.push(SoundEvent::PlaySfx(3611));
                    } else if (270..=340).contains(&x) {
                        // Import `.LEV` upload request (handled by JS hook).
                        self.pending_upload_request = true;
                        self.sound_queue.push(SoundEvent::PlaySfx(3611));
                    } else if (346..=418).contains(&x) && !tab_builtin {
                        // Delete selected custom level.
                        if selected < self.custom_levels.len() {
                            let removed = self.custom_levels.remove(selected);
                            self.custom_levels_dirty = true;
                            self.status_message = format!("Deleted {}", removed.filename);
                            self.sound_queue.push(SoundEvent::PlaySfx(3610));
                            let new_sel = selected.min(self.custom_levels.len().saturating_sub(1));
                            self.edit_modal = EditModal::FileDialog {
                                saving,
                                tab_builtin,
                                selected: new_sel,
                                scroll,
                                filename,
                                title,
                                focus_field,
                                bin,
                            };
                        }
                    } else if (452..=524).contains(&x) {
                        // Cancel / Close.
                        self.edit_modal = EditModal::None;
                    }
                    return true;
                }
                true
            }
            EditModal::GoalEditor {
                part_id,
                mut mode_kind,
                rect,
                mut frame_first,
                mut frame_last,
                mut count,
                mut delay,
                mut editing_text,
            } => {
                if !(110..=530).contains(&x) || !(52..=356).contains(&y) {
                    self.edit_modal = EditModal::None;
                    return true;
                }
                // Level name box (`y = 86..108`).
                if (86..=108).contains(&y) && (196..=512).contains(&x) {
                    editing_text = 1;
                // Goal description box (`y = 114..136`).
                } else if (114..=136).contains(&y) && (196..=512).contains(&x) {
                    editing_text = 2;
                // Goal type buttons (`y = 152..178` & `182..208`).
                } else if (152..=178).contains(&y) {
                    editing_text = 0;
                    if (126..=248).contains(&x) {
                        mode_kind = 0;
                    } else if (256..=378).contains(&x) {
                        mode_kind = 1;
                    } else if (386..=512).contains(&x) {
                        mode_kind = 2;
                    }
                } else if (182..=208).contains(&y) {
                    editing_text = 0;
                    if (126..=248).contains(&x) {
                        mode_kind = 3;
                    } else if (256..=378).contains(&x) {
                        mode_kind = 4;
                    } else if (386..=512).contains(&x) {
                        mode_kind = 5;
                    }
                // Pick area button (`y = 216..242`).
                } else if (216..=242).contains(&y) && (126..=276).contains(&x) {
                    self.edit_modal = EditModal::SelectingGoalArea {
                        part_id,
                        drag_start: None,
                        saved_mode: 1,
                        saved_frame_first: frame_first,
                        saved_frame_last: frame_last,
                        saved_count: count,
                        saved_delay: delay,
                    };
                    self.status_message = "Drag on the playfield to define the Goal Area".into();
                    return true;
                // Frame / Count / Delay rows (`y = 250..274`, `y = 280..304`).
                } else if (250..=274).contains(&y) {
                    if (210..=236).contains(&x) {
                        frame_first = (frame_first - 1).max(0);
                    } else if (242..=268).contains(&x) {
                        frame_first = (frame_first + 1).min(99);
                    } else if (356..=382).contains(&x) {
                        frame_last = (frame_last - 1).max(frame_first);
                    } else if (388..=414).contains(&x) {
                        frame_last = (frame_last + 1).min(99);
                    }
                } else if (280..=304).contains(&y) {
                    if (210..=236).contains(&x) {
                        count = (count - 1).max(0);
                    } else if (242..=268).contains(&x) {
                        count = (count + 1).min(20);
                    } else if (356..=382).contains(&x) {
                        delay = delay.saturating_sub(24);
                    } else if (388..=414).contains(&x) {
                        delay = (delay + 24).min(600);
                    }
                // OK / Cancel (`y = 316..344`).
                } else if (316..=344).contains(&y) {
                    if (220..=312).contains(&x) {
                        self.edit_modal = EditModal::GoalEditor {
                            part_id,
                            mode_kind,
                            rect,
                            frame_first,
                            frame_last,
                            count,
                            delay,
                            editing_text: 0,
                        };
                        self.apply_goal_editor();
                        self.edit_modal = EditModal::None;
                        self.sound_queue.push(SoundEvent::PlaySfx(3611));
                        return true;
                    } else if (326..=418).contains(&x) {
                        self.edit_modal = EditModal::None;
                        return true;
                    }
                }
                self.edit_modal = EditModal::GoalEditor {
                    part_id,
                    mode_kind,
                    rect,
                    frame_first,
                    frame_last,
                    count,
                    delay,
                    editing_text,
                };
                true
            }
            EditModal::HintLockDialog {
                mut selected_hint,
                mut editing_text,
                placing_hint,
            } => {
                if placing_hint {
                    if x >= FIELD_LEFT && x <= FIELD_RIGHT && y >= FIELD_TOP && y <= FIELD_BOTTOM {
                        let wx = x - FIELD_LEFT + self.origin_x;
                        let wy = y - FIELD_TOP + self.origin_y;
                        if self.world.hints.len() < 8 {
                            self.world.hints.push(Hint {
                                x: wx - 11,
                                y: wy - 11,
                                direction: 0,
                                text: "Hint...".into(),
                            });
                            selected_hint = self.world.hints.len() - 1;
                            self.show_hints = true;
                            editing_text = true;
                        }
                        self.edit_modal = EditModal::HintLockDialog {
                            selected_hint,
                            editing_text,
                            placing_hint: false,
                        };
                    } else {
                        self.edit_modal = EditModal::HintLockDialog {
                            selected_hint,
                            editing_text: false,
                            placing_hint: false,
                        };
                    }
                    return true;
                }
                if !(130..=510).contains(&x) || !(54..=350).contains(&y) {
                    self.edit_modal = EditModal::None;
                    return true;
                }
                // Bulk Lock / Unlock All buttons (`y = 88..116`).
                if (88..=116).contains(&y) {
                    if (148..=312).contains(&x) {
                        let n = self.world.lock_all_parts();
                        self.status_message = format!("Locked {} foreground parts", n);
                        self.sound_queue.push(SoundEvent::PlaySfx(3611));
                    } else if (326..=492).contains(&x) {
                        let n = self.world.unlock_all_parts();
                        self.status_message = format!("Unlocked {} foreground parts", n);
                        self.sound_queue.push(SoundEvent::PlaySfx(3611));
                    }
                    return true;
                }
                // Hints list (`y = 140..236`, 8 rows max at 12px? Use 20px rows with prev/next or 4 rows? Let's show 8 compact 12px? Better: 14px rows -> 8*14=112px).
                if (138..=250).contains(&y) && (148..=492).contains(&x) {
                    let row = ((y - 138) / 14) as usize;
                    if row < self.world.hints.len() {
                        selected_hint = row;
                        editing_text = true;
                    }
                    self.edit_modal = EditModal::HintLockDialog {
                        selected_hint,
                        editing_text,
                        placing_hint: false,
                    };
                    return true;
                }
                // Hint text edit box (`y = 256..278`).
                if (256..=278).contains(&y) && (148..=492).contains(&x) {
                    editing_text = true;
                    self.edit_modal = EditModal::HintLockDialog {
                        selected_hint,
                        editing_text,
                        placing_hint: false,
                    };
                    return true;
                }
                // Action buttons (`y = 286..312`).
                if (286..=312).contains(&y) {
                    if (148..=236).contains(&x) {
                        if self.world.hints.len() < 8 {
                            self.edit_modal = EditModal::HintLockDialog {
                                selected_hint,
                                editing_text: false,
                                placing_hint: true,
                            };
                            self.status_message = "Click on the playfield to place hint marker".into();
                        } else {
                            self.sound_queue.push(SoundEvent::PlaySfx(3620));
                        }
                        return true;
                    } else if (244..=332).contains(&x) {
                        if selected_hint < self.world.hints.len() {
                            self.world.hints.remove(selected_hint);
                            selected_hint = selected_hint.min(self.world.hints.len().saturating_sub(1));
                            self.sound_queue.push(SoundEvent::PlaySfx(3610));
                        }
                    } else if (340..=426).contains(&x) {
                        self.show_hints = !self.show_hints;
                    } else if (434..=492).contains(&x) {
                        self.edit_modal = EditModal::None;
                        return true;
                    }
                }
                if (318..=342).contains(&y) && (270..=370).contains(&x) {
                    self.edit_modal = EditModal::None;
                    return true;
                }
                self.edit_modal = EditModal::HintLockDialog {
                    selected_hint,
                    editing_text,
                    placing_hint: false,
                };
                true
            }
        }
    }

    pub fn handle_edit_modal_mouse_up(&mut self, x: i32, y: i32) -> bool {
        if let EditModal::SelectingGoalArea {
            part_id,
            drag_start: Some((sx, sy)),
            saved_mode,
            saved_frame_first,
            saved_frame_last,
            saved_count,
            saved_delay,
        } = self.edit_modal.clone()
        {
            let ex = x - FIELD_LEFT + self.origin_x;
            let ey = y - FIELD_TOP + self.origin_y;
            let rx = sx.min(ex);
            let ry = sy.min(ey);
            let rw = (ex - sx).abs().max(24);
            let rh = (ey - sy).abs().max(24);
            self.edit_modal = EditModal::GoalEditor {
                part_id,
                mode_kind: saved_mode,
                rect: (rx, ry, rw, rh),
                frame_first: saved_frame_first,
                frame_last: saved_frame_last,
                count: saved_count,
                delay: saved_delay,
                editing_text: 0,
            };
            self.status_message = format!("Goal area set: {}x{} at ({},{})", rw, rh, rx, ry);
            return true;
        }
        false
    }

    pub fn render_edit_modal(&mut self) {
        match self.edit_modal.clone() {
            EditModal::None => {}
            EditModal::SelectingGoalArea { drag_start, .. } => {
                if let Some((sx, sy)) = drag_start {
                    let x0 = (sx - self.origin_x + FIELD_LEFT).min(self.mouse_x);
                    let y0 = (sy - self.origin_y + FIELD_TOP).min(self.mouse_y);
                    let w = (self.mouse_x - (sx - self.origin_x + FIELD_LEFT)).abs().max(2);
                    let h = (self.mouse_y - (sy - self.origin_y + FIELD_TOP)).abs().max(2);
                    self.fb.draw_rect_outline(x0, y0, w, h, 14);
                }
                self.fb.draw_bevel_box(160, 6, 320, 22, 1, 14, 0);
                self.fb.draw_text_wrapped(
                    &self.assets.small_font,
                    "Drag Goal Area on Playfield (click outside to cancel)",
                    162, 11, 316, 12, 14, Some(0), true, true,
                );
            }
            EditModal::HintLockDialog {
                selected_hint,
                editing_text,
                placing_hint,
            } => {
                if placing_hint {
                    self.fb.draw_bevel_box(170, 6, 300, 22, 1, 14, 0);
                    self.fb.draw_text_wrapped(
                        &self.assets.small_font,
                        "Click Playfield to place Hint marker",
                        172, 11, 296, 12, 14, Some(0), true, true,
                    );
                    return;
                }
                self.fb.draw_bevel_box(130, 54, 380, 296, 7, 15, 0);
                self.fb.draw_bevel_box(136, 60, 368, 284, 9, 11, 0);
                self.fb.draw_text_wrapped(&self.assets.title_font, "Locks & Hints", 140, 64, 360, 22, 14, Some(0), true, true);

                self.fb.draw_bevel_box(148, 88, 164, 26, 2, 10, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "LOCK ALL PARTS", 148, 94, 164, 14, 15, Some(0), true, true);
                self.fb.draw_bevel_box(326, 88, 166, 26, 6, 14, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "UNLOCK ALL PARTS", 326, 94, 166, 14, 15, Some(0), true, true);

                self.fb.draw_text_shadow(&self.assets.small_font, "Hints (up to 8):", 148, 122, 14, 0);
                self.fb.draw_bevel_box(148, 138, 344, 114, 0, 8, 15);
                for i in 0..self.world.hints.len().min(8) {
                    let ry = 138 + i as i32 * 14;
                    if i == selected_hint {
                        self.fb.fill_box(150, ry + 1, 340, 13, 1);
                    }
                    let txt = format!("{}: {}", i + 1, self.world.hints[i].text);
                    self.fb.draw_text(&self.assets.small_font, &txt.chars().take(42).collect::<String>(), 154, ry + 3, 15);
                }

                let cur_text = self
                    .world
                    .hints
                    .get(selected_hint)
                    .map(|h| h.text.clone())
                    .unwrap_or_default();
                let disp = if editing_text { format!("{}_", cur_text) } else { cur_text };
                self.fb.draw_bevel_box(148, 256, 344, 22, 0, if editing_text { 14 } else { 8 }, 15);
                self.fb.draw_text(&self.assets.small_font, &disp.chars().take(44).collect::<String>(), 154, 263, 15);

                self.fb.draw_bevel_box(148, 286, 88, 24, 2, 10, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "ADD HINT", 148, 291, 88, 14, 15, Some(0), true, true);
                self.fb.draw_bevel_box(244, 286, 88, 24, 4, 12, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "DEL HINT", 244, 291, 88, 14, 15, Some(0), true, true);
                self.fb.draw_bevel_box(340, 286, 86, 24, if self.show_hints { 10 } else { 8 }, 15, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, if self.show_hints { "HIDE" } else { "SHOW" }, 340, 291, 86, 14, 15, Some(0), true, true);
                self.fb.draw_bevel_box(434, 286, 58, 24, 8, 15, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "DONE", 434, 291, 58, 14, 15, Some(0), true, true);
                self.fb.draw_bevel_box(270, 318, 100, 24, 8, 15, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "CLOSE", 270, 323, 100, 14, 15, Some(0), true, true);
            }
            EditModal::GoalEditor {
                part_id,
                mode_kind,
                rect,
                frame_first,
                frame_last,
                count,
                delay,
                editing_text,
            } => {
                self.fb.draw_bevel_box(110, 52, 420, 304, 7, 15, 0);
                self.fb.draw_bevel_box(116, 58, 408, 292, 9, 11, 0);
                let pname = self
                    .world
                    .part(part_id)
                    .map(|p| self.assets.part_name(p.part_type))
                    .unwrap_or_else(|| "Part".into());
                let title = format!("Goal Editor: {}", pname);
                self.fb.draw_text_wrapped(&self.assets.title_font, &title, 122, 62, 396, 20, 14, Some(0), true, true);

                self.fb.draw_text_shadow(&self.assets.small_font, "Level Name:", 124, 92, 15, 0);
                let ntxt = if editing_text == 1 { format!("{}_", self.world.name) } else { self.world.name.clone() };
                self.fb.draw_bevel_box(196, 86, 316, 22, 0, if editing_text == 1 { 14 } else { 8 }, 15);
                self.fb.draw_text(&self.assets.small_font, &ntxt.chars().take(42).collect::<String>(), 202, 93, 15);

                self.fb.draw_text_shadow(&self.assets.small_font, "Goal Text:", 124, 120, 15, 0);
                let gtxt = if editing_text == 2 { format!("{}_", self.world.goal_text) } else { self.world.goal_text.clone() };
                self.fb.draw_bevel_box(196, 114, 316, 22, 0, if editing_text == 2 { 14 } else { 8 }, 15);
                self.fb.draw_text(&self.assets.small_font, &gtxt.chars().take(42).collect::<String>(), 202, 121, 15);

                let labels = [
                    (0u8, 126, 152, "No Goal"),
                    (1, 256, 152, "In Area"),
                    (2, 386, 152, "Above Top"),
                    (3, 126, 182, "Below Bottom"),
                    (4, 256, 182, "Off-Screen"),
                    (5, 386, 182, "Frame Range"),
                ];
                for (mk, bx, by, lbl) in labels {
                    let active = mk == mode_kind;
                    self.fb.draw_bevel_box(bx, by, 122, 24, if active { 10 } else { 8 }, 15, 0);
                    self.fb.draw_text_wrapped(&self.assets.small_font, lbl, bx, by + 5, 122, 14, 15, Some(0), true, true);
                }

                self.fb.draw_bevel_box(126, 216, 150, 24, 6, 14, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "PICK AREA ON FIELD", 126, 221, 150, 14, 15, Some(0), true, true);
                let rinfo = format!("Area: ({},{}) {}x{}", rect.0, rect.1, rect.2, rect.3);
                self.fb.draw_text_shadow(&self.assets.small_font, &rinfo, 286, 223, 14, 0);

                // Frame range row.
                let fl1 = format!("F1:{}", frame_first);
                self.fb.draw_text_shadow(&self.assets.small_font, &fl1, 126, 257, 15, 0);
                self.fb.draw_bevel_box(210, 250, 26, 22, 8, 15, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "-", 210, 254, 26, 14, 15, Some(0), true, true);
                self.fb.draw_bevel_box(242, 250, 26, 22, 8, 15, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "+", 242, 254, 26, 14, 15, Some(0), true, true);

                let fl2 = format!("F2:{}", frame_last);
                self.fb.draw_text_shadow(&self.assets.small_font, &fl2, 286, 257, 15, 0);
                self.fb.draw_bevel_box(356, 250, 26, 22, 8, 15, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "-", 356, 254, 26, 14, 15, Some(0), true, true);
                self.fb.draw_bevel_box(388, 250, 26, 22, 8, 15, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "+", 388, 254, 26, 14, 15, Some(0), true, true);

                // Count & Delay row.
                let clbl = format!("Count:{}", count);
                self.fb.draw_text_shadow(&self.assets.small_font, &clbl, 126, 287, 15, 0);
                self.fb.draw_bevel_box(210, 280, 26, 22, 8, 15, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "-", 210, 284, 26, 14, 15, Some(0), true, true);
                self.fb.draw_bevel_box(242, 280, 26, 22, 8, 15, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "+", 242, 284, 26, 14, 15, Some(0), true, true);

                let dlbl = format!("Delay:{}s", delay / 24);
                self.fb.draw_text_shadow(&self.assets.small_font, &dlbl, 286, 287, 15, 0);
                self.fb.draw_bevel_box(356, 280, 26, 22, 8, 15, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "-", 356, 284, 26, 14, 15, Some(0), true, true);
                self.fb.draw_bevel_box(388, 280, 26, 22, 8, 15, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "+", 388, 284, 26, 14, 15, Some(0), true, true);

                // Live animated goal preview (`src/solve.c:draw_goal_preview`).
                self.fb.draw_bevel_box(430, 214, 82, 88, 0, 8, 15);
                if let Some(pt) = self.world.part(part_id).map(|p| p.part_type) {
                    if let Some(anim) = self.assets.part_anims.get(&pt) {
                        if anim.count() > 0 {
                            let lo = frame_first.max(0) as usize;
                            let hi = (frame_last.max(frame_first).max(0) as usize).min(anim.count() - 1);
                            let span = (hi.saturating_sub(lo)) + 1;
                            let fi = (lo + ((self.tick_count / 5) as usize % span)).min(anim.count() - 1);
                            let (bx, by, bw, bh) = anim.anim_bounds(fi).unwrap_or((0, 0, 32, 32));
                            self.fb.set_clip(432, 216, 509, 299);
                            self.fb.draw_anim(
                                anim,
                                &self.assets.bitmaps,
                                fi,
                                430 + (82 - bw) / 2 - bx,
                                214 + (88 - bh) / 2 - by,
                                0,
                                false,
                            );
                            self.fb.reset_clip();
                        }
                    }
                }

                self.fb.draw_bevel_box(220, 316, 92, 26, 2, 10, 0);
                self.fb.draw_text_wrapped(&self.assets.sys_font, "OK", 220, 321, 92, 16, 15, Some(0), true, true);
                self.fb.draw_bevel_box(326, 316, 92, 26, 4, 12, 0);
                self.fb.draw_text_wrapped(&self.assets.sys_font, "CANCEL", 326, 321, 92, 16, 15, Some(0), true, true);
            }
            EditModal::FileDialog {
                saving,
                tab_builtin,
                selected,
                scroll,
                filename,
                title,
                focus_field,
                bin,
            } => {
                self.fb.draw_bevel_box(100, 36, 440, 330, 7, 15, 0);
                self.fb.draw_bevel_box(106, 42, 428, 318, 9, 11, 0);
                let hdr = if saving { "Save Level (.LEV)" } else { "Load Level (.LEV)" };
                self.fb.draw_text_wrapped(&self.assets.title_font, hdr, 116, 44, 408, 20, 14, Some(0), true, true);

                // Source & Mode tabs.
                self.fb.draw_bevel_box(116, 66, 110, 22, if !tab_builtin { 10 } else { 8 }, 15, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "CUSTOM", 116, 71, 110, 12, 15, Some(0), true, true);
                self.fb.draw_bevel_box(232, 66, 110, 22, if tab_builtin { 10 } else { 8 }, 15, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "BUILT-IN", 232, 71, 110, 12, 15, Some(0), true, true);
                self.fb.draw_bevel_box(356, 66, 80, 22, if !saving { 2 } else { 8 }, 15, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "LOAD", 356, 71, 80, 12, 15, Some(0), true, true);
                self.fb.draw_bevel_box(442, 66, 82, 22, if saving { 2 } else { 8 }, 15, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "SAVE", 442, 71, 82, 12, 15, Some(0), true, true);

                if tab_builtin {
                    for b in 0..6 {
                        let tx = 116 + b as i32 * 68;
                        self.fb.draw_bevel_box(tx, 94, 66, 20, if b == bin { 10 } else { 8 }, 15, 0);
                        let lbl = BIN_NAMES[b].split('-').next().unwrap_or(BIN_NAMES[b]);
                        self.fb.draw_text_wrapped(&self.assets.small_font, lbl, tx, 98, 66, 12, 15, Some(0), true, true);
                    }
                }

                let list_top = if tab_builtin { 120 } else { 98 };
                let list_rows = if tab_builtin { 7 } else { 8 };
                self.fb.draw_bevel_box(116, list_top, 364, 150, 0, 8, 15);
                if tab_builtin {
                    let start = BIN_STARTS[bin];
                    let count = BIN_STARTS[bin + 1] - start;
                    for r in 0..list_rows {
                        let idx = scroll + r;
                        if idx >= count { break; }
                        let ry = list_top + r as i32 * 18;
                        if idx == selected {
                            self.fb.fill_box(118, ry + 1, 360, 17, 1);
                        }
                        let txt = format!("{:2}. {}", idx + 1, self.puzzle_title(start + idx));
                        self.fb.draw_text(&self.assets.small_font, &txt.chars().take(46).collect::<String>(), 122, ry + 5, 15);
                    }
                } else if self.custom_levels.is_empty() {
                    self.fb.draw_text_wrapped(&self.assets.small_font, "No saved levels yet. Enter a name and click SAVE, or IMPORT .LEV.", 126, list_top + 56, 344, 32, 7, Some(0), true, true);
                } else {
                    for r in 0..list_rows {
                        let idx = scroll + r;
                        if idx >= self.custom_levels.len() { break; }
                        let ry = list_top + r as i32 * 18;
                        if idx == selected {
                            self.fb.fill_box(118, ry + 1, 360, 17, 1);
                        }
                        let e = &self.custom_levels[idx];
                        let txt = format!("{:<12}  {}", e.filename, e.title);
                        self.fb.draw_text(&self.assets.small_font, &txt.chars().take(46).collect::<String>(), 122, ry + 5, 15);
                    }
                }

                // Scroll buttons.
                self.fb.draw_bevel_box(486, list_top, 40, 28, 8, 15, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "UP", 486, list_top + 7, 40, 14, 15, Some(0), true, true);
                self.fb.draw_bevel_box(486, list_top + 112, 40, 28, 8, 15, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "DN", 486, list_top + 119, 40, 14, 15, Some(0), true, true);

                // Filename & Title inputs.
                self.fb.draw_text_shadow(&self.assets.small_font, "File:", 116, 264, 15, 0);
                let ftxt = if focus_field == 1 { format!("{}_", filename) } else { filename };
                self.fb.draw_bevel_box(184, 258, 338, 22, 0, if focus_field == 1 { 14 } else { 8 }, 15);
                self.fb.draw_text(&self.assets.small_font, &ftxt, 190, 265, 15);

                self.fb.draw_text_shadow(&self.assets.small_font, "Title:", 116, 292, 15, 0);
                let ttxt = if focus_field == 2 { format!("{}_", title) } else { title };
                self.fb.draw_bevel_box(184, 286, 338, 22, 0, if focus_field == 2 { 14 } else { 8 }, 15);
                self.fb.draw_text(&self.assets.small_font, &ttxt, 190, 293, 15);

                // Action buttons.
                let primary_lbl = if saving && !tab_builtin { "SAVE" } else { "LOAD" };
                self.fb.draw_bevel_box(116, 322, 72, 28, 2, 10, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, primary_lbl, 116, 329, 72, 14, 15, Some(0), true, true);
                self.fb.draw_bevel_box(194, 322, 70, 28, 6, 14, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "EXPORT", 194, 329, 70, 14, 15, Some(0), true, true);
                self.fb.draw_bevel_box(270, 322, 70, 28, 6, 14, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "IMPORT", 270, 329, 70, 14, 15, Some(0), true, true);
                if !tab_builtin {
                    self.fb.draw_bevel_box(346, 322, 72, 28, 4, 12, 0);
                    self.fb.draw_text_wrapped(&self.assets.small_font, "DELETE", 346, 329, 72, 14, 15, Some(0), true, true);
                }
                self.fb.draw_bevel_box(452, 322, 72, 28, 8, 15, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "CLOSE", 452, 329, 72, 14, 15, Some(0), true, true);
            }
        }
    }
}
