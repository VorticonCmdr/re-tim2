use super::assets::AssetCache;
use crate::gfx::framebuffer::{Framebuffer, SoundEvent, SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::gfx::render::render_world;
use crate::res::ResourceArchive;
use crate::sim::part::PartId;
use crate::sim::world::SimWorld;

/// Puzzle bin ranges matching `src/progress.c:new_progress` and `bin_names`.
pub const BIN_NAMES: [&str; 6] = [
    "Tutorial",
    "Easy",
    "Medium",
    "Hard",
    "Genius",
    "Head-to-Head",
];
pub const BIN_PREFIXES: [&str; 6] = ["TLEV", "ELEV", "MLEV", "HLEV", "RLEV", "HH"];
pub const BIN_STARTS: [usize; 7] = [0, 40, 66, 96, 127, 156, 206];
pub const TOTAL_PUZZLES: usize = 206;

pub const FIELD_LEFT: i32 = 48;
pub const FIELD_RIGHT: i32 = 559;
pub const FIELD_TOP: i32 = 0;
pub const FIELD_BOTTOM: i32 = 376;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenMode {
    IntroSierra,
    IntroTitle,
    MainMenu,
    PuzzlePicker,
    Credits,
    Playfield,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyAction {
    Escape,
    Enter,
    Space,
    Reset,
    Hint,
    Flip,
    Rotate,
    Delete,
    NextPuzzle,
    PrevPuzzle,
    Left,
    Right,
    Up,
    Down,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum DragMode {
    None,
    MovingPart(PartId, i32, i32),
    ResizingPart(PartId, i32, i32, i32, i32),
    FromBin(usize),
    /// Interactive Belt (`8`) connection mode: `(bin_slot_idx, optional first part)`.
    ConnectBelt(usize, Option<PartId>),
    /// Interactive Rope (`10`) / Steel Cable (`76`) connection mode.
    ConnectRope {
        bin_slot: usize,
        rope_type: u16,
        first: Option<(PartId, u8)>,
        pulleys: Vec<PartId>,
    },
}

pub struct Tim2Engine {
    pub assets: AssetCache,
    pub world: SimWorld,
    pub fb: Framebuffer,
    pub mode: ScreenMode,
    pub tick_count: u32,
    pub mouse_x: i32,
    pub mouse_y: i32,
    pub mouse_down: bool,
    pub current_puzzle: usize,
    pub picker_bin: usize,
    pub picker_scroll: usize,
    pub bin_scroll: usize,
    pub solved: [bool; TOTAL_PUZZLES],
    pub selected: Option<PartId>,
    pub show_hints: bool,
    pub show_gravity: bool,
    pub show_solved_banner: bool,
    pub credits_scroll: i32,
    pub origin_x: i32,
    pub origin_y: i32,
    pub status_message: String,
    pub sound_enabled: bool,
    drag: DragMode,
    hovered_menu_id: Option<u16>,
    sound_queue: Vec<SoundEvent>,
}

impl Tim2Engine {
    pub fn new(archive: ResourceArchive) -> Result<Self, String> {
        let assets = AssetCache::load(archive)?;
        let world = SimWorld::new(&assets.part_pars);
        let mut fb = Framebuffer::new();
        fb.palette = assets.sierra_palette.clone();
        Ok(Self {
            assets,
            world,
            fb,
            mode: ScreenMode::IntroSierra,
            tick_count: 0,
            mouse_x: 320,
            mouse_y: 240,
            mouse_down: false,
            current_puzzle: 0,
            picker_bin: 0,
            picker_scroll: 0,
            bin_scroll: 0,
            solved: [false; TOTAL_PUZZLES],
            selected: None,
            show_hints: false,
            show_gravity: false,
            show_solved_banner: false,
            credits_scroll: 0,
            origin_x: 0,
            origin_y: 0,
            status_message: String::new(),
            sound_enabled: true,
            drag: DragMode::None,
            hovered_menu_id: None,
            sound_queue: Vec::new(),
        })
    }

    pub fn puzzle_filename(index: usize) -> String {
        let idx = index.min(TOTAL_PUZZLES - 1);
        let mut bin = 0;
        while bin < 5 && idx >= BIN_STARTS[bin + 1] {
            bin += 1;
        }
        let num = idx - BIN_STARTS[bin] + 1;
        format!("{}{}.LEV", BIN_PREFIXES[bin], num)
    }

    pub fn puzzle_title(&self, index: usize) -> String {
        self.assets
            .levels_inf
            .get(index)
            .map(|t| t.name.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| Self::puzzle_filename(index))
    }

    pub fn load_puzzle(&mut self, index: usize, puzzle_mode: bool) -> Result<(), String> {
        let idx = index.min(TOTAL_PUZZLES - 1);
        let fname = Self::puzzle_filename(idx);
        let lev = self.assets.load_level(&fname)?;
        self.current_puzzle = idx;
        self.world
            .load_level(&lev, &self.assets.part_anims, puzzle_mode);
        // Apply localized title/goal/hints from LEVELS.INF if present.
        if let Some(info) = self.assets.levels_inf.get(idx) {
            if !info.name.is_empty() {
                self.world.name = info.name.clone();
            }
            if !info.goal.is_empty() {
                self.world.goal_text = info.goal.clone();
            }
            for (i, h) in self.world.hints.iter_mut().enumerate() {
                if let Some(txt) = info.hints.get(i) {
                    if !txt.is_empty() {
                        h.text = txt.clone();
                    }
                }
            }
        }
        self.selected = None;
        self.show_hints = false;
        self.show_gravity = false;
        self.show_solved_banner = false;
        self.bin_scroll = 0;
        self.origin_x = 0;
        self.origin_y = 0;
        self.drag = DragMode::None;
        self.fb.palette = self.assets.game_palette.clone();
        self.mode = ScreenMode::Playfield;
        self.status_message = if puzzle_mode {
            format!("Puzzle {}: {}", idx + 1, self.world.name)
        } else {
            "Workshop — Freeform Mode".into()
        };
        Ok(())
    }

    pub fn start_workshop(&mut self) {
        let _ = self.load_puzzle(0, false);
        self.world.parts.clear();
        self.world.static_ids.clear();
        self.world.dynamic_ids.clear();
        self.world.goals.clear();
        self.world.goals_enabled = 0;
        self.world.name = "Freeform Workshop".into();
        self.world.goal_text = "Drag parts from the bin on the right to build your own contraption!".into();
    }

    pub fn export_progress(&self) -> String {
        let bits: String = self
            .solved
            .iter()
            .map(|&b| if b { '1' } else { '0' })
            .collect();
        format!("{}:{}", self.current_puzzle, bits)
    }

    pub fn import_progress(&mut self, saved: &str) {
        let mut parts = saved.splitn(2, ':');
        if let Some(cur) = parts.next().and_then(|s| s.parse::<usize>().ok()) {
            self.current_puzzle = cur.min(TOTAL_PUZZLES - 1);
        }
        if let Some(bits) = parts.next() {
            for (i, ch) in bits.chars().enumerate().take(TOTAL_PUZZLES) {
                self.solved[i] = ch == '1';
            }
        }
    }

    pub fn switch_language(&mut self, lang_name: &str, lang_dat: Vec<u8>) -> Result<(), String> {
        self.assets.reload_language(lang_name, lang_dat)?;
        if self.mode == ScreenMode::Playfield && !self.world.workshop_mode {
            if let Some(info) = self.assets.levels_inf.get(self.current_puzzle) {
                if !info.name.is_empty() {
                    self.world.name = info.name.clone();
                }
                if !info.goal.is_empty() {
                    self.world.goal_text = info.goal.clone();
                }
            }
        }
        self.status_message = format!("Language: {}", lang_name);
        Ok(())
    }

    pub fn drain_sounds(&mut self) -> Vec<SoundEvent> {
        let mut raw = Vec::new();
        raw.append(&mut self.sound_queue);
        raw.append(&mut self.fb.sound_queue);
        raw.append(&mut self.world.sound_queue);
        if !self.sound_enabled {
            return Vec::new();
        }
        // Deduplicate PlaySfx IDs within the same tick to prevent stacking distortion.
        let mut seen = Vec::new();
        let mut out = Vec::with_capacity(raw.len());
        for ev in raw {
            match ev {
                SoundEvent::PlaySfx(id) => {
                    if !seen.contains(&id) {
                        seen.push(id);
                        out.push(SoundEvent::PlaySfx(id));
                    }
                }
                other => out.push(other),
            }
        }
        out
    }

    pub fn toggle_run(&mut self) {
        if self.mode != ScreenMode::Playfield {
            return;
        }
        self.selected = None;
        self.drag = DragMode::None;
        if self.world.running {
            self.world.end_run();
            self.show_solved_banner = false;
            self.sound_queue.push(SoundEvent::PlaySfx(3611));
        } else {
            self.show_solved_banner = false;
            self.world.begin_run();
            self.sound_queue.push(SoundEvent::PlaySfx(3611));
        }
    }

    pub fn on_mouse_move(&mut self, x: i32, y: i32) {
        self.mouse_x = x.clamp(0, SCREEN_WIDTH as i32 - 1);
        self.mouse_y = y.clamp(0, SCREEN_HEIGHT as i32 - 1);

        if self.mode == ScreenMode::MainMenu {
            self.hovered_menu_id = self.hit_test_menu(self.mouse_x, self.mouse_y);
        } else if self.mode == ScreenMode::Playfield && self.mouse_down && !self.world.running {
            let wx = self.mouse_x - FIELD_LEFT + self.origin_x;
            let wy = self.mouse_y - FIELD_TOP + self.origin_y;
            match self.drag {
                DragMode::MovingPart(id, ox, oy) => {
                    let locked = self
                        .world
                        .part(id)
                        .map(|p| (p.flags & 0x8000) != 0)
                        .unwrap_or(true);
                    if locked {
                        self.drag = DragMode::None;
                        return;
                    }
                    if let Some(p) = self.world.part_mut(id) {
                        p.pos = (wx - ox, wy - oy);
                        p.saved_pos = p.pos;
                        p.sync_fixed_from_pos();
                    }
                    let flags3 = self.world.part(id).map(|p| p.flags3).unwrap_or(0);
                    if (flags3 & 1) != 0 {
                        crate::sim::belts_ropes::attach_socket(&mut self.world, id);
                    } else if (flags3 & 2) != 0 {
                        crate::sim::belts_ropes::detach_socket(&mut self.world, id);
                    }
                    crate::sim::belts_ropes::update_pulleys(&mut self.world, id);
                    crate::sim::belts_ropes::update_all_belts_and_ropes(&mut self.world);
                }
                DragMode::ResizingPart(id, sx, sy, _orig_w, _orig_h) => {
                    let locked = self
                        .world
                        .part(id)
                        .map(|p| (p.flags & 0x8000) != 0)
                        .unwrap_or(true);
                    if locked {
                        self.drag = DragMode::None;
                        return;
                    }
                    let dw = wx - sx;
                    let dh = wy - sy;
                    self.world
                        .resize_part(id, dw, dh, &self.assets.part_anims);
                    // Re-anchor start so drag delta applies cleanly.
                    if let Some(p) = self.world.part(id) {
                        self.drag = DragMode::ResizingPart(id, wx, wy, p.size.0, p.size.1);
                    }
                }
                _ => {}
            }
        }
    }

    pub fn on_mouse_down(&mut self, x: i32, y: i32, right_button: bool) {
        self.mouse_x = x.clamp(0, SCREEN_WIDTH as i32 - 1);
        self.mouse_y = y.clamp(0, SCREEN_HEIGHT as i32 - 1);
        self.mouse_down = true;

        match self.mode {
            ScreenMode::IntroSierra => {
                self.mode = ScreenMode::IntroTitle;
                self.tick_count = 0;
                self.fb.palette = self.assets.title_palette.clone();
            }
            ScreenMode::IntroTitle => {
                self.mode = ScreenMode::MainMenu;
                self.tick_count = 0;
                self.fb.palette = self.assets.game_palette.clone();
            }
            ScreenMode::MainMenu => {
                if let Some(id) = self.hit_test_menu(self.mouse_x, self.mouse_y) {
                    self.handle_menu_click(id);
                }
            }
            ScreenMode::PuzzlePicker => {
                self.handle_picker_click(self.mouse_x, self.mouse_y);
            }
            ScreenMode::Credits => {
                self.mode = ScreenMode::MainMenu;
                self.fb.palette = self.assets.game_palette.clone();
            }
            ScreenMode::Playfield => {
                self.handle_playfield_click(self.mouse_x, self.mouse_y, right_button);
            }
        }
    }

    pub fn on_mouse_up(&mut self, x: i32, y: i32) {
        self.mouse_x = x.clamp(0, SCREEN_WIDTH as i32 - 1);
        self.mouse_y = y.clamp(0, SCREEN_HEIGHT as i32 - 1);
        self.mouse_down = false;

        if self.mode == ScreenMode::Playfield && !self.world.running {
            if let DragMode::FromBin(slot_idx) = self.drag.clone() {
                if self.mouse_x >= FIELD_LEFT && self.mouse_x <= FIELD_RIGHT && self.mouse_y <= FIELD_BOTTOM {
                    let ptype = self.world.bin_slots.get(slot_idx).map(|s| s.part_type);
                    match ptype {
                        Some(8) => {
                            // Enter interactive Belt connection mode.
                            self.drag = DragMode::ConnectBelt(slot_idx, None);
                            self.status_message = "Click first part to attach Belt (ESC to cancel)".into();
                            return;
                        }
                        Some(rt @ (10 | 76)) => {
                            // Enter interactive Rope / Steel Cable connection mode.
                            self.drag = DragMode::ConnectRope {
                                bin_slot: slot_idx,
                                rope_type: rt,
                                first: None,
                                pulleys: Vec::new(),
                            };
                            self.status_message = "Click first part to attach Rope (ESC to cancel)".into();
                            return;
                        }
                        _ => {
                            let wx = self.mouse_x - FIELD_LEFT + self.origin_x - 16;
                            let wy = self.mouse_y - FIELD_TOP + self.origin_y - 16;
                            if let Some(id) = self
                                .world
                                .spawn_part_from_bin(slot_idx, wx, wy, &self.assets.part_anims)
                            {
                                let flags3 = self.world.part(id).map(|p| p.flags3).unwrap_or(0);
                                if (flags3 & 1) != 0 {
                                    crate::sim::belts_ropes::attach_socket(&mut self.world, id);
                                }
                                // Paired Remote Control (`22`) spawns linked Explosives (`55`) (`src/tools.c:486-495`).
                                if ptype == Some(22) {
                                    let exp_id = self.world.spawn_created_part(55, wx + 48, wy, Some(true));
                                    if let Some(rc) = self.world.part_mut(id) {
                                        rc.links[1] = Some(exp_id);
                                        rc.links[3] = Some(exp_id);
                                    }
                                    if let Some(ex) = self.world.part_mut(exp_id) {
                                        ex.links[1] = Some(id);
                                        ex.links[3] = Some(id);
                                    }
                                }
                                self.selected = Some(id);
                                self.sound_queue.push(SoundEvent::PlaySfx(3611));
                            }
                        }
                    }
                }
            } else if let DragMode::MovingPart(id, _, _) = self.drag.clone() {
                // Dragging into the parts bin returns the part!
                if self.mouse_x >= FIELD_RIGHT {
                    if let Some(p) = self.world.part(id) {
                        if (p.flags & 0x8000) == 0 {
                            self.world.return_part_to_bin(id);
                            self.selected = None;
                            self.sound_queue.push(SoundEvent::PlaySfx(3610));
                        } else {
                            self.sound_queue.push(SoundEvent::PlaySfx(3620));
                        }
                    }
                } else {
                    crate::sim::behaviors::reset_all_links(&mut self.world);
                    crate::sim::belts_ropes::update_all_belts_and_ropes(&mut self.world);
                }
            } else if matches!(self.drag, DragMode::ConnectBelt(..) | DragMode::ConnectRope { .. }) {
                // Stay in interactive connection mode across mouse up.
                return;
            }
        }
        self.drag = DragMode::None;
    }

    pub fn on_wheel(&mut self, delta_y: i32) {
        if self.mode == ScreenMode::Playfield {
            if delta_y > 0 && self.bin_scroll > 0 {
                self.bin_scroll -= 1;
            } else if delta_y < 0 && self.bin_scroll + 5 < self.world.bin_slots.len() {
                self.bin_scroll += 1;
            }
        } else if self.mode == ScreenMode::PuzzlePicker {
            let count = BIN_STARTS[self.picker_bin + 1] - BIN_STARTS[self.picker_bin];
            if delta_y > 0 && self.picker_scroll > 0 {
                self.picker_scroll -= 1;
            } else if delta_y < 0 && self.picker_scroll + 10 < count {
                self.picker_scroll += 1;
            }
        }
    }

    pub fn on_key(&mut self, action: KeyAction) {
        match self.mode {
            ScreenMode::IntroSierra => {
                self.mode = ScreenMode::IntroTitle;
                self.tick_count = 0;
                self.fb.palette = self.assets.title_palette.clone();
            }
            ScreenMode::IntroTitle => {
                self.mode = ScreenMode::MainMenu;
                self.tick_count = 0;
                self.fb.palette = self.assets.game_palette.clone();
            }
            ScreenMode::MainMenu => {
                if matches!(action, KeyAction::Enter | KeyAction::Space) {
                    let _ = self.load_puzzle(self.current_puzzle, true);
                }
            }
            ScreenMode::PuzzlePicker | ScreenMode::Credits => {
                if matches!(action, KeyAction::Escape) {
                    self.mode = ScreenMode::MainMenu;
                    self.fb.palette = self.assets.game_palette.clone();
                }
            }
            ScreenMode::Playfield => match action {
                KeyAction::Escape => {
                    if !matches!(self.drag, DragMode::None) {
                        self.drag = DragMode::None;
                        self.status_message.clear();
                    } else if self.show_gravity {
                        self.show_gravity = false;
                    } else if self.world.running {
                        self.toggle_run();
                    } else {
                        self.mode = ScreenMode::MainMenu;
                        self.fb.palette = self.assets.game_palette.clone();
                    }
                }
                KeyAction::Space | KeyAction::Enter => self.toggle_run(),
                KeyAction::Reset => {
                    if self.world.running {
                        self.world.end_run();
                    } else {
                        let idx = self.current_puzzle;
                        let ws = self.world.workshop_mode;
                        if ws {
                            self.start_workshop();
                        } else {
                            let _ = self.load_puzzle(idx, true);
                        }
                    }
                }
                KeyAction::Hint => self.show_hints = !self.show_hints,
                KeyAction::Flip => {
                    if let Some(id) = self.selected {
                        if !self.world.running {
                            let locked = self.world.part(id).map(|p| (p.flags & 0x8000) != 0).unwrap_or(true);
                            if !locked {
                                self.world.flip_part(id, 1, &self.assets.part_anims);
                                self.sound_queue.push(SoundEvent::PlaySfx(3608));
                            } else {
                                self.sound_queue.push(SoundEvent::PlaySfx(3620));
                            }
                        }
                    }
                }
                KeyAction::Rotate => {
                    if let Some(id) = self.selected {
                        if !self.world.running {
                            let locked = self.world.part(id).map(|p| (p.flags & 0x8000) != 0).unwrap_or(true);
                            if !locked {
                                self.world.flip_part(id, 15, &self.assets.part_anims);
                                self.sound_queue.push(SoundEvent::PlaySfx(3608));
                            } else {
                                self.sound_queue.push(SoundEvent::PlaySfx(3620));
                            }
                        }
                    }
                }
                KeyAction::Delete => {
                    if let Some(id) = self.selected {
                        if !self.world.running {
                            let locked = self.world.part(id).map(|p| p.flags & 0x8000 != 0).unwrap_or(true);
                            if !locked {
                                self.world.return_part_to_bin(id);
                                self.selected = None;
                                self.sound_queue.push(SoundEvent::PlaySfx(3610));
                            } else {
                                self.sound_queue.push(SoundEvent::PlaySfx(3620));
                            }
                        }
                    }
                }
                KeyAction::NextPuzzle => {
                    let next = (self.current_puzzle + 1) % TOTAL_PUZZLES;
                    let _ = self.load_puzzle(next, true);
                }
                KeyAction::PrevPuzzle => {
                    let prev = (self.current_puzzle + TOTAL_PUZZLES - 1) % TOTAL_PUZZLES;
                    let _ = self.load_puzzle(prev, true);
                }
                KeyAction::Left => self.origin_x = (self.origin_x - 24).max(-100),
                KeyAction::Right => self.origin_x = (self.origin_x + 24).min(320),
                KeyAction::Up => self.origin_y = (self.origin_y - 24).max(-60),
                KeyAction::Down => self.origin_y = (self.origin_y + 24).min(240),
            },
        }
    }

    pub fn tick(&mut self) {
        self.tick_count = self.tick_count.wrapping_add(1);
        match self.mode {
            ScreenMode::IntroSierra => {
                if self.tick_count > 72 {
                    self.mode = ScreenMode::IntroTitle;
                    self.tick_count = 0;
                    self.fb.palette = self.assets.title_palette.clone();
                }
            }
            ScreenMode::IntroTitle => {
                if self.tick_count > 192 {
                    self.mode = ScreenMode::MainMenu;
                    self.tick_count = 0;
                    self.fb.palette = self.assets.game_palette.clone();
                }
            }
            ScreenMode::Credits => {
                self.credits_scroll += 1;
            }
            ScreenMode::Playfield => {
                if self.world.running {
                    self.world.step();
                    // Emit any ANIM_PLAY opcodes for parts whose animation frame changed.
                    for p in &self.world.parts {
                        if p.frame != p.prev_frame && (p.flags2 & 0x2000) == 0 {
                            if let Some(anim) = self.assets.part_anims.get(&p.part_type) {
                                if p.frame >= 0 {
                                    for sid in anim.frame_sounds(p.frame as usize) {
                                        self.sound_queue.push(SoundEvent::PlaySfx(sid));
                                    }
                                }
                            }
                        }
                    }
                    if self.world.goal_status == 2 && !self.show_solved_banner {
                        self.show_solved_banner = true;
                        if !self.world.workshop_mode && self.current_puzzle < TOTAL_PUZZLES {
                            self.solved[self.current_puzzle] = true;
                        }
                        // Authentic puzzle-solved sound (`src/solved.c:39`).
                        self.sound_queue.push(SoundEvent::PlaySfx(3617));
                    }
                }
            }
            _ => {}
        }
    }

    fn hit_test_menu(&self, x: i32, y: i32) -> Option<u16> {
        let itf = self.assets.interfaces.get("MAINMENU.ITF")?;
        for w in &itf.widgets {
            if matches!(w.widget_type, 1 | 2)
                && x >= w.x as i32
                && x < (w.x + w.w) as i32
                && y >= w.y as i32
                && y < (w.y + w.h) as i32
            {
                return Some(w.id);
            }
        }
        None
    }

    fn handle_menu_click(&mut self, id: u16) {
        self.sound_queue.push(SoundEvent::PlaySfx(3611));
        match id {
            16010 => {
                // Play next unsolved puzzle.
                let next = (0..TOTAL_PUZZLES)
                    .find(|&i| !self.solved[i])
                    .unwrap_or(self.current_puzzle);
                let _ = self.load_puzzle(next, true);
            }
            16011 | 16015 => self.start_workshop(),
            16012 => {
                // Head-to-Head puzzles (bin 5).
                let _ = self.load_puzzle(BIN_STARTS[5], true);
            }
            16013 | 16014 => {
                self.mode = ScreenMode::PuzzlePicker;
                self.picker_scroll = 0;
            }
            16016 => {
                self.mode = ScreenMode::Credits;
                self.credits_scroll = 0;
            }
            16008 => {
                self.status_message = "Space: Run/Stop | R: Reset | H: Hints | F: Flip | Del: Remove".into();
            }
            16018 => {
                self.sound_enabled = !self.sound_enabled;
                self.status_message = if self.sound_enabled {
                    "Sound: ON".into()
                } else {
                    "Sound: OFF".into()
                };
            }
            _ => {}
        }
    }

    fn handle_picker_click(&mut self, x: i32, y: i32) {
        // Back button.
        if x >= 24 && x <= 120 && y >= 425 && y <= 460 {
            self.mode = ScreenMode::MainMenu;
            return;
        }
        // Bin tabs across top.
        if y >= 50 && y <= 80 {
            for b in 0..6 {
                let tx = 24 + b as i32 * 98;
                if x >= tx && x < tx + 94 {
                    self.picker_bin = b;
                    self.picker_scroll = 0;
                    return;
                }
            }
        }
        // Scroll buttons.
        let count = BIN_STARTS[self.picker_bin + 1] - BIN_STARTS[self.picker_bin];
        if x >= 560 && x <= 616 && y >= 96 && y <= 130 && self.picker_scroll > 0 {
            self.picker_scroll -= 1;
            return;
        }
        if x >= 560 && x <= 616 && y >= 370 && y <= 404 && self.picker_scroll + 10 < count {
            self.picker_scroll += 1;
            return;
        }
        // Puzzle rows.
        if x >= 28 && x <= 548 && y >= 96 && y < 396 {
            let row = ((y - 96) / 30) as usize;
            let local_idx = self.picker_scroll + row;
            if local_idx < count {
                let global_idx = BIN_STARTS[self.picker_bin] + local_idx;
                let _ = self.load_puzzle(global_idx, true);
            }
        }
    }

    fn handle_playfield_click(&mut self, x: i32, y: i32, right_button: bool) {
        // Solved banner buttons.
        if self.show_solved_banner {
            if x >= 210 && x <= 320 && y >= 220 && y <= 252 {
                let next = (self.current_puzzle + 1) % TOTAL_PUZZLES;
                let _ = self.load_puzzle(next, true);
                return;
            }
            if x >= 332 && x <= 430 && y >= 220 && y <= 252 {
                self.show_solved_banner = false;
                self.toggle_run();
                return;
            }
        }

        // Gravity dialog clicks.
        if self.show_gravity {
            if x >= 190 && x <= 450 && y >= 110 && y <= 270 {
                if y >= 150 && y <= 180 {
                    if x < 310 {
                        self.world.gravity = (self.world.gravity - 40).max(0);
                    } else {
                        self.world.gravity = (self.world.gravity + 40).min(600);
                    }
                    crate::sim::physics::update_part_forces(&mut self.world);
                } else if y >= 195 && y <= 225 {
                    if x < 310 {
                        self.world.air_density = (self.world.air_density - 15).max(0);
                    } else {
                        self.world.air_density = (self.world.air_density + 15).min(200);
                    }
                    crate::sim::physics::update_part_forces(&mut self.world);
                } else if y >= 235 && y <= 262 {
                    self.show_gravity = false;
                }
                return;
            } else {
                self.show_gravity = false;
            }
        }

        // Left Control Panel (`x < 48`).
        if x < FIELD_LEFT {
            if y < 38 {
                self.mode = ScreenMode::MainMenu;
                self.fb.palette = self.assets.game_palette.clone();
            } else if y < 102 {
                self.mode = ScreenMode::PuzzlePicker;
            } else if y < 146 {
                let idx = self.current_puzzle;
                if self.world.workshop_mode {
                    self.start_workshop();
                } else {
                    let _ = self.load_puzzle(idx, true);
                }
            } else if y < 198 {
                self.show_hints = !self.show_hints;
            } else if y < 252 {
                self.show_gravity = !self.show_gravity;
            } else if y < 308 {
                let prev = (self.current_puzzle + TOTAL_PUZZLES - 1) % TOTAL_PUZZLES;
                let _ = self.load_puzzle(prev, true);
            } else if y < 376 {
                let next = (self.current_puzzle + 1) % TOTAL_PUZZLES;
                let _ = self.load_puzzle(next, true);
            }
            return;
        }

        // Right Parts Bin (`x >= 560`).
        if x >= FIELD_RIGHT {
            // Go/Stop button at top (`y < 70`).
            if y < 70 {
                self.toggle_run();
                return;
            }
            // Scroll arrows at bottom (`y >= 332`).
            if y >= 332 {
                if x < 596 && self.bin_scroll > 0 {
                    self.bin_scroll -= 1;
                } else if x >= 596 && self.bin_scroll + 5 < self.world.bin_slots.len() {
                    self.bin_scroll += 1;
                }
                return;
            }
            // Start dragging from bin slot.
            if !self.world.running && y >= 78 && y < 328 {
                let row = ((y - 78) / 50) as usize;
                let slot_idx = self.bin_scroll + row;
                if slot_idx < self.world.bin_slots.len() {
                    self.drag = DragMode::FromBin(slot_idx);
                    self.selected = None;
                }
            }
            return;
        }

        // Bottom Goal Bar (`y > FIELD_BOTTOM`).
        if y > FIELD_BOTTOM {
            return;
        }

        // Playfield interaction.
        if self.world.running {
            return;
        }
        let wx = x - FIELD_LEFT + self.origin_x;
        let wy = y - FIELD_TOP + self.origin_y;

        // Handle interactive Belt / Rope connection clicks.
        match self.drag.clone() {
            DragMode::ConnectBelt(slot_idx, first_opt) => {
                if right_button {
                    self.drag = DragMode::None;
                    self.status_message.clear();
                    return;
                }
                if let Some(hit_id) = self.world.hit_test(wx, wy) {
                    if crate::sim::belts_ropes::can_attach_belt(&self.world, hit_id) {
                        if let Some(first_id) = first_opt {
                            if first_id != hit_id
                                && crate::sim::belts_ropes::connect_belt(&mut self.world, first_id, hit_id).is_some()
                            {
                                if !self.world.workshop_mode {
                                    if let Some(s) = self.world.bin_slots.get_mut(slot_idx) {
                                        s.count -= 1;
                                        if s.count <= 0 {
                                            self.world.bin_slots.remove(slot_idx);
                                        }
                                    }
                                }
                                self.sound_queue.push(SoundEvent::PlaySfx(3611));
                                self.drag = DragMode::None;
                                self.status_message.clear();
                                return;
                            }
                        } else {
                            self.drag = DragMode::ConnectBelt(slot_idx, Some(hit_id));
                            self.sound_queue.push(SoundEvent::PlaySfx(3611));
                            self.status_message = "Click second part to complete Belt".into();
                            return;
                        }
                    }
                }
                self.sound_queue.push(SoundEvent::PlaySfx(3620));
                return;
            }
            DragMode::ConnectRope {
                bin_slot,
                rope_type,
                first,
                mut pulleys,
            } => {
                if right_button {
                    self.drag = DragMode::None;
                    self.status_message.clear();
                    return;
                }
                if let Some(hit_id) = self.world.hit_test(wx, wy) {
                    let hit_type = self.world.part(hit_id).map(|p| p.part_type).unwrap_or(0);
                    if let Some((fid, fslot)) = first {
                        if hit_type == 7 && !pulleys.contains(&hit_id) && hit_id != fid {
                            if crate::sim::belts_ropes::free_rope_slot(&self.world, hit_id).is_some() {
                                pulleys.push(hit_id);
                                self.drag = DragMode::ConnectRope {
                                    bin_slot,
                                    rope_type,
                                    first: Some((fid, fslot)),
                                    pulleys,
                                };
                                self.sound_queue.push(SoundEvent::PlaySfx(3611));
                                return;
                            }
                        } else if hit_id != fid {
                            if let Some(lslot) = crate::sim::belts_ropes::free_rope_slot(&self.world, hit_id) {
                                if crate::sim::belts_ropes::connect_rope(
                                    &mut self.world,
                                    rope_type,
                                    fid,
                                    fslot,
                                    &pulleys,
                                    hit_id,
                                    lslot,
                                )
                                .is_some()
                                {
                                    if !self.world.workshop_mode {
                                        if let Some(s) = self.world.bin_slots.get_mut(bin_slot) {
                                            s.count -= 1;
                                            if s.count <= 0 {
                                                self.world.bin_slots.remove(bin_slot);
                                            }
                                        }
                                    }
                                    self.sound_queue.push(SoundEvent::PlaySfx(3611));
                                    self.drag = DragMode::None;
                                    self.status_message.clear();
                                    return;
                                }
                            }
                        }
                    } else if hit_type != 7 {
                        if let Some(fslot) = crate::sim::belts_ropes::free_rope_slot(&self.world, hit_id) {
                            self.drag = DragMode::ConnectRope {
                                bin_slot,
                                rope_type,
                                first: Some((hit_id, fslot)),
                                pulleys,
                            };
                            self.sound_queue.push(SoundEvent::PlaySfx(3611));
                            self.status_message = "Click Pulley or second part to attach Rope".into();
                            return;
                        }
                    }
                }
                self.sound_queue.push(SoundEvent::PlaySfx(3620));
                return;
            }
            _ => {}
        }

        // Check quick action toolbar on selected part (Flip/Rotate/Trash).
        if let Some(sel_id) = self.selected {
            if let Some(p) = self.world.part(sel_id) {
                let px = p.pos.0;
                let py = p.pos.1;
                let pw = p.size.0.max(p.default_size.0);
                let ph = p.size.1.max(p.default_size.1);
                if (p.flags & 0x8000) == 0 {
                    // Bottom-right corner resizes if resizable (`flags2 & 0x80`).
                    if (p.flags2 & 0x80) != 0
                        && wx >= px + pw - 14
                        && wx <= px + pw + 8
                        && wy >= py + ph - 14
                        && wy <= py + ph + 8
                    {
                        self.drag = DragMode::ResizingPart(sel_id, wx, wy, p.size.0, p.size.1);
                        return;
                    }
                    if right_button {
                        self.world.flip_part(sel_id, 15, &self.assets.part_anims);
                        return;
                    }
                }
            }
        }

        if let Some(hit_id) = self.world.hit_test(wx, wy) {
            let locked = self
                .world
                .part(hit_id)
                .map(|p| (p.flags & 0x8000) != 0)
                .unwrap_or(true);
            if locked {
                // Pre-placed puzzle parts cannot be selected, moved, flipped, or deleted (`src/tools.c:78-79`).
                self.selected = None;
                self.drag = DragMode::None;
                self.sound_queue.push(SoundEvent::PlaySfx(3620));
                return;
            }
            self.selected = Some(hit_id);
            if right_button {
                self.world.flip_part(hit_id, 15, &self.assets.part_anims);
            } else if let Some(p) = self.world.part(hit_id) {
                self.drag = DragMode::MovingPart(hit_id, wx - p.pos.0, wy - p.pos.1);
            }
        } else {
            self.selected = None;
        }
    }

    /// Render the entire 640×480 screen into `rgba_out` (`640 * 480 * 4` bytes).
    pub fn render(&mut self, rgba_out: &mut [u8]) {
        self.fb.reset_clip();
        match self.mode {
            ScreenMode::IntroSierra => {
                self.fb.palette = self.assets.sierra_palette.clone();
                if let Some(scr) = &self.assets.sierra_screen {
                    self.fb.clear(0);
                    self.fb.blit_screen(scr, 0, 0);
                } else {
                    self.fb.clear(0);
                }
            }
            ScreenMode::IntroTitle => {
                self.fb.palette = self.assets.title_palette.clone();
                self.fb.clear(0);
                if let Some(scr) = &self.assets.title_screen {
                    self.fb.blit_screen(scr, 0, 0);
                }
                self.fb.draw_bevel_box(0, 377, 640, 103, 1, 11, 0);
                self.fb.draw_text_wrapped(
                    &self.assets.title_font,
                    "The Incredible Machine 2",
                    20,
                    392,
                    600,
                    30,
                    14,
                    Some(0),
                    true,
                    true,
                );
                self.fb.draw_text_wrapped(
                    &self.assets.sys_font,
                    "Click or press any key to begin",
                    20,
                    430,
                    600,
                    30,
                    15,
                    Some(0),
                    true,
                    true,
                );
            }
            ScreenMode::MainMenu => self.render_main_menu(),
            ScreenMode::PuzzlePicker => self.render_puzzle_picker(),
            ScreenMode::Credits => self.render_credits(),
            ScreenMode::Playfield => self.render_playfield(),
        }

        // Software cursor matching original TIM2 look.
        self.draw_cursor();
        self.fb.write_rgba(rgba_out);
    }

    fn render_main_menu(&mut self) {
        self.fb.palette = self.assets.game_palette.clone();
        self.fb.clear(0);

        // Tiled backdrop (`MAINBUTN.BMP` frame 4) matching `src/menu.c`.
        if let Some(bmp) = self.assets.bitmaps.get("MAINBUTN.BMP") {
            if let Some(tile) = bmp.frames.get(4).or_else(|| bmp.frames.first()) {
                self.fb.draw_backdrop(tile, 0, 0, 639, 479, -16, -23);
            }
        }

        // Render original `MAINMENU.ITF` artwork using `MAINMENU.ANM`.
        // Matches `src/iface.c:89`: only animated widgets draw their animation frame.
        if let (Some(itf), Some(anm)) = (
            self.assets.interfaces.get("MAINMENU.ITF"),
            self.assets.ui_anims.get("MAINMENU.ANM"),
        ) {
            for w in itf.widgets.iter().rev() {
                if !w.animated {
                    match w.id {
                        16001 => {
                            self.fb.draw_bevel_box(
                                w.x as i32,
                                w.y as i32,
                                w.w as i32,
                                w.h as i32,
                                7,
                                15,
                                8,
                            );
                        }
                        16002..=16007 => {
                            self.fb.draw_bevel_box(
                                w.x as i32,
                                w.y as i32,
                                w.w as i32,
                                w.h as i32,
                                8,
                                5,
                                15,
                            );
                        }
                        16017 => {
                            self.fb.draw_bevel_box(
                                w.x as i32,
                                w.y as i32,
                                w.w as i32,
                                w.h as i32,
                                8,
                                5,
                                15,
                            );
                        }
                        _ => {}
                    }
                    continue;
                }
                if w.tag == 0 {
                    continue;
                }
                let start = anm.anim_start(w.tag as i32).max(0) as usize;
                let hovered = self.hovered_menu_id == Some(w.id);
                let frame = if hovered && start + 1 < anm.count() && anm.frame_end((start + 1) as i32) == 0 {
                    start + 1
                } else {
                    start
                };
                self.fb.draw_anim(
                    anm,
                    &self.assets.bitmaps,
                    frame,
                    w.x as i32 + w.anim_x as i32,
                    w.y as i32 + w.anim_y as i32,
                    0,
                    false,
                );
            }
        }

        // Bottom goal bar showing hover description from `DESCRIPT.RES`.
        self.fb.draw_bevel_box(0, 377, 640, 103, 7, 15, 8);
        self.fb.draw_bevel_box(16, 390, 608, 76, 8, 5, 15);
        let desc = self
            .hovered_menu_id
            .and_then(|id| {
                let key = id as u32 + 100;
                self.assets
                    .descript_res
                    .get(&key)
                    .or_else(|| self.assets.descript_res.get(&(id as u32)))
                    .cloned()
            })
            .unwrap_or_else(|| {
                let done = self.solved.iter().filter(|&&b| b).count();
                format!(
                    "The Incredible Machine 2 — Web Port (Rust/WASM/Bevy)\nSolved: {} / {} puzzles. Click a button above to start!",
                    done, TOTAL_PUZZLES
                )
            });
        self.fb.draw_text_wrapped(
            &self.assets.sys_font,
            &desc,
            26,
            398,
            588,
            60,
            15,
            Some(0),
            true,
            true,
        );
    }

    fn render_puzzle_picker(&mut self) {
        self.fb.palette = self.assets.game_palette.clone();
        self.fb.clear(1);
        self.fb.draw_bevel_box(12, 10, 616, 460, 7, 15, 8);
        self.fb.draw_text_shadow(
            &self.assets.title_font,
            "Select a Puzzle",
            24,
            20,
            14,
            0,
        );

        // Bin tabs.
        for b in 0..6 {
            let tx = 24 + b as i32 * 98;
            let active = b == self.picker_bin;
            self.fb.draw_bevel_box(
                tx,
                50,
                94,
                28,
                if active { 9 } else { 8 },
                15,
                0,
            );
            let count = BIN_STARTS[b + 1] - BIN_STARTS[b];
            let done = (BIN_STARTS[b]..BIN_STARTS[b + 1])
                .filter(|&i| self.solved[i])
                .count();
            let label = format!("{} {}/{}", BIN_NAMES[b].split('-').next().unwrap(), done, count);
            self.fb.draw_text_wrapped(
                &self.assets.small_font,
                &label,
                tx + 2,
                54,
                90,
                20,
                if active { 14 } else { 15 },
                Some(0),
                true,
                true,
            );
        }

        // Puzzle list (10 visible rows).
        self.fb.draw_bevel_box(24, 90, 528, 314, 0, 8, 15);
        let start = BIN_STARTS[self.picker_bin];
        let count = BIN_STARTS[self.picker_bin + 1] - start;
        for row in 0..10 {
            let li = self.picker_scroll + row;
            if li >= count {
                break;
            }
            let gi = start + li;
            let ry = 96 + row as i32 * 30;
            let hovered = self.mouse_x >= 28 && self.mouse_x <= 548 && self.mouse_y >= ry && self.mouse_y < ry + 28;
            self.fb.draw_bevel_box(
                28,
                ry,
                520,
                26,
                if hovered { 9 } else { 8 },
                15,
                0,
            );
            let mark = if self.solved[gi] { "[OK]" } else { "    " };
            let title = format!("{} {:2}. {}", mark, li + 1, self.puzzle_title(gi));
            self.fb.draw_text_shadow(
                &self.assets.sys_font,
                &title,
                36,
                ry + 6,
                if self.solved[gi] { 10 } else { 15 },
                0,
            );
        }

        // Scroll arrows.
        self.fb.draw_bevel_box(560, 96, 56, 34, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "UP", 560, 102, 56, 22, 15, Some(0), true, true);
        self.fb.draw_bevel_box(560, 370, 56, 34, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "DN", 560, 376, 56, 22, 15, Some(0), true, true);

        // Back button.
        self.fb.draw_bevel_box(24, 425, 96, 34, 4, 12, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "BACK", 24, 431, 96, 22, 15, Some(0), true, true);
    }

    fn render_credits(&mut self) {
        self.fb.palette = self.assets.game_palette.clone();
        self.fb.clear(0);
        self.fb.draw_text_shadow(&self.assets.title_font, "Credits", 260, 20, 14, 0);
        let base_y = 320 - (self.credits_scroll / 2);
        for (i, line) in self.assets.credits_lines.iter().enumerate() {
            let y = base_y + i as i32 * 18;
            if (50..430).contains(&y) {
                let clean = line.trim_start_matches('_');
                self.fb.draw_text_wrapped(
                    &self.assets.sys_font,
                    clean,
                    40,
                    y,
                    560,
                    18,
                    if line.starts_with('_') { 14 } else { 15 },
                    Some(0),
                    true,
                    false,
                );
            }
        }
        self.fb.draw_text_wrapped(
            &self.assets.small_font,
            "Click or press ESC to return to menu",
            40,
            450,
            560,
            20,
            11,
            Some(0),
            true,
            true,
        );
    }

    fn render_playfield(&mut self) {
        self.fb.palette = self.assets.game_palette.clone();
        self.fb.clear(0);

        // Playfield background (`x = 48..559, y = 0..376`).
        self.fb.set_clip(FIELD_LEFT, FIELD_TOP, FIELD_RIGHT, FIELD_BOTTOM);
        self.fb.fill_box(FIELD_LEFT, FIELD_TOP, FIELD_RIGHT - FIELD_LEFT + 1, FIELD_BOTTOM + 1, 3);
        let invalid_sel = self.selected.map(|id| self.world.check_overlap(id)).unwrap_or(false);
        render_world(
            &mut self.fb,
            &self.world,
            &self.assets.part_anims,
            &self.assets.bitmaps,
            self.origin_x - FIELD_LEFT,
            self.origin_y - FIELD_TOP,
            self.selected,
            invalid_sel,
            self.show_hints,
        );

        // Draw live rubberband preview line during interactive Belt / Rope connection.
        let wx_cur = self.mouse_x - FIELD_LEFT + self.origin_x;
        let wy_cur = self.mouse_y - FIELD_TOP + self.origin_y;
        match &self.drag {
            DragMode::ConnectBelt(_, Some(fid)) => {
                if let Some(fp) = self.world.part(*fid) {
                    let c1 = (fp.pos.0 + fp.hub.0, fp.pos.1 + fp.hub.1);
                    let valid = self
                        .world
                        .hit_test(wx_cur, wy_cur)
                        .map(|hid| {
                            hid != *fid
                                && crate::sim::belts_ropes::can_attach_belt(&self.world, hid)
                                && self
                                    .world
                                    .part(hid)
                                    .map(|hp| {
                                        crate::sim::belts_ropes::belt_distance_ok(
                                            c1,
                                            (hp.pos.0 + hp.hub.0, hp.pos.1 + hp.hub.1),
                                        )
                                    })
                                    .unwrap_or(false)
                        })
                        .unwrap_or(false);
                    let color = if valid { 10 } else { 12 };
                    self.fb.video_line(
                        c1.0 - self.origin_x + FIELD_LEFT,
                        c1.1 - self.origin_y + FIELD_TOP,
                        self.mouse_x,
                        self.mouse_y,
                        color,
                    );
                }
            }
            DragMode::ConnectRope {
                first: Some((fid, fslot)),
                pulleys,
                ..
            } => {
                let (end_id, end_slot) = if let Some(&pid) = pulleys.last() {
                    (pid, 0usize)
                } else {
                    (*fid, *fslot as usize)
                };
                if let Some(ep) = self.world.part(end_id) {
                    let a = ep.anchors.get(end_slot).copied().unwrap_or((ep.default_size.0 / 2, ep.default_size.1 / 2));
                    let start = (ep.pos.0 + a.0, ep.pos.1 + a.1);
                    let valid = self
                        .world
                        .hit_test(wx_cur, wy_cur)
                        .map(|hid| {
                            hid != *fid
                                && !pulleys.contains(&hid)
                                && crate::sim::belts_ropes::free_rope_slot(&self.world, hid).is_some()
                        })
                        .unwrap_or(false);
                    let color = if valid { 10 } else { 12 };
                    self.fb.video_line(
                        start.0 - self.origin_x + FIELD_LEFT,
                        start.1 - self.origin_y + FIELD_TOP,
                        self.mouse_x,
                        self.mouse_y,
                        color,
                    );
                }
            }
            _ => {}
        }

        // Draw hint markers when enabled.
        if self.show_hints {
            for (i, h) in self.world.hints.iter().enumerate() {
                let hx = h.x + FIELD_LEFT - self.origin_x;
                let hy = h.y + FIELD_TOP - self.origin_y;
                self.fb.draw_bevel_box(hx, hy, 22, 22, 14, 15, 6);
                let label = format!("H{}", i + 1);
                self.fb.draw_text(&self.assets.small_font, &label, hx + 4, hy + 5, 0);
            }
        }
        self.fb.reset_clip();

        // Left Control Panel (`CNTRLPNL.ITF`).
        self.fb.draw_bevel_box(0, 0, 48, 377, 7, 15, 8);
        let panel_buttons: [(i32, i32, &str, u8); 7] = [
            (2, 34, "MENU", 4),
            (40, 58, "LIST", 9),
            (102, 42, "RST", 6),
            (148, 46, "HINT", if self.show_hints { 10 } else { 8 }),
            (198, 48, "GRAV", if self.show_gravity { 10 } else { 8 }),
            (252, 50, "PREV", 8),
            (308, 60, "NEXT", 8),
        ];
        for (by, bh, label, color) in panel_buttons {
            self.fb.draw_bevel_box(3, by, 42, bh, color, 15, 0);
            self.fb.draw_text_wrapped(
                &self.assets.small_font,
                label,
                3,
                by + 4,
                42,
                bh - 8,
                15,
                Some(0),
                true,
                true,
            );
        }

        // Right Parts Bin (`PARTSBIN.ITF`).
        self.fb.draw_bevel_box(560, 0, 80, 377, 7, 15, 8);
        let run_color = if self.world.running { 12 } else { 2 };
        let run_label = if self.world.running { "STOP" } else { "GO!" };
        self.fb.draw_bevel_box(564, 6, 72, 58, run_color, 15, 0);
        self.fb.draw_text_wrapped(
            &self.assets.title_font,
            run_label,
            564,
            14,
            72,
            42,
            14,
            Some(0),
            true,
            true,
        );

        // Inventory slots (5 visible at a time).
        self.fb.draw_bevel_box(565, 74, 70, 254, 0, 8, 15);
        self.fb.set_clip(566, 75, 634, 327);
        for row in 0..5 {
            let si = self.bin_scroll + row;
            if si >= self.world.bin_slots.len() {
                break;
            }
            let slot = &self.world.bin_slots[si];
            let sy = 78 + row as i32 * 50;
            self.fb.draw_bevel_box(568, sy, 64, 46, 8, 7, 0);
            if let Some(anim) = self.assets.part_anims.get(&slot.part_type) {
                if anim.count() > 0 {
                    let b = anim.anim_bounds(0).unwrap_or((0, 0, 32, 32));
                    let ix = 568 + (64 - b.2.min(48)) / 2 - b.0;
                    let iy = sy + (40 - b.3.min(34)) / 2 - b.1;
                    self.fb.draw_anim(anim, &self.assets.bitmaps, 0, ix, iy, 0, false);
                }
            }
            if !self.world.workshop_mode {
                let cnt = format!("x{}", slot.count);
                self.fb.draw_text_shadow(&self.assets.small_font, &cnt, 610, sy + 32, 14, 0);
            }
        }
        self.fb.reset_clip();
        self.fb.draw_bevel_box(565, 333, 33, 38, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.small_font, "UP", 565, 340, 33, 24, 15, Some(0), true, true);
        self.fb.draw_bevel_box(601, 333, 33, 38, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.small_font, "DN", 601, 340, 33, 24, 15, Some(0), true, true);

        // Drag ghost from parts bin.
        if let DragMode::FromBin(si) = self.drag {
            if let Some(slot) = self.world.bin_slots.get(si) {
                if let Some(anim) = self.assets.part_anims.get(&slot.part_type) {
                    if anim.count() > 0 {
                        self.fb.draw_anim(
                            anim,
                            &self.assets.bitmaps,
                            0,
                            self.mouse_x - 16,
                            self.mouse_y - 16,
                            0,
                            false,
                        );
                    }
                }
            }
        }

        // Bottom Goal Bar (`y = 377..479`).
        self.fb.draw_bevel_box(0, 377, 640, 103, 7, 15, 8);
        self.fb.draw_bevel_box(12, 386, 616, 84, 8, 5, 15);
        let header = if self.world.workshop_mode {
            "WORKSHOP MODE (Drag parts from bin; Space to run, R to clear)".to_string()
        } else {
            let solved_tag = if self.solved[self.current_puzzle] { " [SOLVED]" } else { "" };
            format!("#{}: {}{}", self.current_puzzle + 1, self.world.name, solved_tag)
        };
        self.fb.draw_text_shadow(&self.assets.sys_font, &header, 22, 393, 14, 0);

        let body = if self.show_hints && !self.world.hints.is_empty() {
            format!("HINT: {}", self.world.hints[0].text)
        } else {
            self.world.goal_text.clone()
        };
        self.fb.draw_text_wrapped(
            &self.assets.sys_font,
            &body,
            22,
            412,
            596,
            52,
            15,
            Some(0),
            false,
            false,
        );

        // Gravity / Air density dialog overlay.
        if self.show_gravity {
            self.fb.draw_bevel_box(190, 110, 260, 160, 7, 15, 0);
            self.fb.draw_text_wrapped(&self.assets.title_font, "Environment", 190, 118, 260, 24, 14, Some(0), true, true);
            let gl = format!("Gravity: {}   [-]   [+]", self.world.gravity);
            self.fb.draw_bevel_box(205, 152, 230, 26, 8, 15, 0);
            self.fb.draw_text_wrapped(&self.assets.sys_font, &gl, 205, 156, 230, 18, 15, Some(0), true, true);
            let al = format!("Air Dens: {}  [-]   [+]", self.world.air_density);
            self.fb.draw_bevel_box(205, 196, 230, 26, 8, 15, 0);
            self.fb.draw_text_wrapped(&self.assets.sys_font, &al, 205, 200, 230, 18, 15, Some(0), true, true);
            self.fb.draw_bevel_box(270, 236, 100, 24, 2, 10, 0);
            self.fb.draw_text_wrapped(&self.assets.sys_font, "CLOSE", 270, 240, 100, 16, 15, Some(0), true, true);
        }

        // Solved banner!
        if self.show_solved_banner {
            self.fb.draw_bevel_box(170, 140, 300, 126, 7, 14, 0);
            self.fb.draw_bevel_box(176, 146, 288, 114, 9, 11, 0);
            self.fb.draw_text_wrapped(
                &self.assets.title_font,
                "PUZZLE SOLVED!",
                180,
                158,
                280,
                32,
                14,
                Some(0),
                true,
                true,
            );
            self.fb.draw_bevel_box(210, 220, 110, 30, 2, 10, 0);
            self.fb.draw_text_wrapped(&self.assets.sys_font, "NEXT PUZZLE", 210, 226, 110, 18, 15, Some(0), true, true);
            self.fb.draw_bevel_box(332, 220, 98, 30, 8, 15, 0);
            self.fb.draw_text_wrapped(&self.assets.sys_font, "REPLAY", 332, 226, 98, 18, 15, Some(0), true, true);
        }
    }

    fn draw_cursor(&mut self) {
        if let Some(bmp) = self.assets.bitmaps.get("CURSORS.BMP") {
            if let Some(frame) = bmp.frames.first() {
                let (hx, hy) = self.assets.cursor_points.first().copied().unwrap_or((0, 0));
                self.fb.blit_bitmap(frame, self.mouse_x - hx, self.mouse_y - hy, 0);
                return;
            }
        }
        // Fallback crisp arrow cursor.
        let x = self.mouse_x;
        let y = self.mouse_y;
        self.fb.video_line(x, y, x, y + 12, 15);
        self.fb.video_line(x, y, x + 8, y + 8, 15);
        self.fb.video_line(x, y + 12, x + 8, y + 8, 15);
    }
}
