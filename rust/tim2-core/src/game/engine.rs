use super::assets::AssetCache;
use super::editor::{CustomLevelEntry, EditModal};
use super::head2hed::{HeadToHeadState, H2H_TICKS_PER_SEC};
use super::help_ui::{FocusOrder, HelpState, KeymapTable, TooltipState};
use super::musicbox::MusicBoxState;
use super::profiles::{BinSolvedModal, PreferencesState, SignInState};
use super::tour::TourPlayback;
use super::enhanced::{ConnectorInfo, TrailEntry};
use crate::gfx::framebuffer::{
    Framebuffer, SoundEvent, ENHANCED_HEIGHT, ENHANCED_WIDTH, SCREEN_HEIGHT, SCREEN_WIDTH,
};
use crate::gfx::render::render_world;
use crate::res::audio_bank::{CdAudioCmd, CdAudioState};
use crate::res::level::LevelData;
use crate::res::replay_ilbm::{encode_ilbm, InputSnapshot, RecPlayer, RecRecorder};
use crate::res::ResourceArchive;
use crate::sim::part::PartId;
use crate::sim::world::{EditorSnapshot, ResizeEdge, SimWorld};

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

/// Exact 44-color palette for Color Block (`127`) from `src/progpart.c:59-64`.
pub const CHOICE_COLORS: [u8; 44] = [
    0x1c, 0x41, 0x01, 0x90, 0x19, 0x09, 0x39, 0x83, 0x03, 0x37, 0xb3,
    0xb7, 0x0b, 0xbf, 0x23, 0xab, 0xa3, 0x72, 0x02, 0x2a, 0x0a, 0xaf,
    0xa7, 0x28, 0x62, 0x6a, 0xae, 0xbe, 0xef, 0x0e, 0x6e, 0x76, 0x06,
    0x0c, 0x4c, 0x04, 0x0d, 0x40, 0x05, 0x08, 0x63, 0x07, 0x7f, 0x0f,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenMode {
    IntroSierra,
    IntroTitle,
    MainMenu,
    PuzzlePicker,
    Credits,
    HeadToHeadSetup,
    GuidedTour,
    SignIn,
    Preferences,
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
    FlipV,
    Rotate,
    Grow,
    Shrink,
    Delete,
    NextPuzzle,
    PrevPuzzle,
    Rewind,
    Duplicate,
    Help,
    Music,
    Tab,
    Screenshot,
    Left,
    Right,
    Up,
    Down,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum DragMode {
    None,
    MovingPart(PartId, i32, i32),
    ResizingEdge(PartId, ResizeEdge),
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
    /// Follow-up placement for paired RC Explosives (`55`) after placing Remote Control (`22`) (`src/tools.c:486-495`).
    PlacePaired(PartId),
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
    pub info_part: Option<u16>,
    pub prog_part: Option<PartId>,
    pub credits_scroll: i32,
    pub origin_x: i32,
    pub origin_y: i32,
    pub status_message: String,
    pub sound_enabled: bool,
    pub edit_modal: EditModal,
    pub test_snapshot: Option<LevelData>,
    pub custom_levels: Vec<CustomLevelEntry>,
    pub custom_levels_dirty: bool,
    pub pending_download: Option<(String, Vec<u8>)>,
    pub pending_upload_request: bool,
    pub h2h: HeadToHeadState,
    pub tour: Option<TourPlayback>,
    pub music_box: MusicBoxState,
    pub cd_audio: CdAudioState,
    pub(crate) cd_cmd_queue: Vec<CdAudioCmd>,
    pub signin: SignInState,
    pub prefs: PreferencesState,
    pub bin_solved_modal: Option<BinSolvedModal>,
    pub puzzle_splash_ticks: u32,
    pub active_hint_popup: Option<usize>,
    pub profiles_dirty: bool,
    pub pending_language: Option<String>,
    pub help_state: HelpState,
    pub tooltip: TooltipState,
    pub focus: FocusOrder,
    pub keymap: KeymapTable,
    pub rec_recorder: RecRecorder,
    pub rec_player: Option<RecPlayer>,
    pub rec_last_bytes: Vec<u8>,
    rec_prev_buttons: u16,
    pub snapshot_counter: u32,
    pub enhanced_mode: bool,
    pub paused: bool,
    pub sim_speed: f32,
    pub hovered_part: Option<PartId>,
    pub editor_dirty: bool,
    pub(crate) current_trails: Vec<TrailEntry>,
    pub(crate) last_run_trails: Vec<TrailEntry>,
    undo_stack: Vec<EditorSnapshot>,
    redo_stack: Vec<EditorSnapshot>,
    drag_undo_pending: Option<EditorSnapshot>,
    drag: DragMode,
    hovered_menu_id: Option<u16>,
    pub(crate) sound_queue: Vec<SoundEvent>,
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
            info_part: None,
            prog_part: None,
            credits_scroll: 0,
            origin_x: 0,
            origin_y: 0,
            status_message: String::new(),
            sound_enabled: true,
            edit_modal: EditModal::None,
            test_snapshot: None,
            custom_levels: Vec::new(),
            custom_levels_dirty: false,
            pending_download: None,
            pending_upload_request: false,
            h2h: HeadToHeadState::default(),
            tour: None,
            music_box: MusicBoxState::default(),
            cd_audio: CdAudioState::default(),
            cd_cmd_queue: Vec::new(),
            signin: SignInState::default(),
            prefs: PreferencesState::default(),
            bin_solved_modal: None,
            puzzle_splash_ticks: 0,
            active_hint_popup: None,
            profiles_dirty: false,
            pending_language: None,
            help_state: HelpState::default(),
            tooltip: TooltipState::default(),
            focus: FocusOrder::default(),
            keymap: KeymapTable::default(),
            rec_recorder: RecRecorder::default(),
            rec_player: None,
            rec_last_bytes: Vec::new(),
            rec_prev_buttons: 0,
            snapshot_counter: 0,
            enhanced_mode: false,
            paused: false,
            sim_speed: 1.0,
            hovered_part: None,
            editor_dirty: false,
            current_trails: Vec::new(),
            last_run_trails: Vec::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            drag_undo_pending: None,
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
        self.active_hint_popup = None;
        self.show_gravity = false;
        self.show_solved_banner = false;
        self.info_part = None;
        self.prog_part = None;
        self.edit_modal = EditModal::None;
        if puzzle_mode {
            self.test_snapshot = None;
        }
        self.bin_scroll = 0;
        self.origin_x = 0;
        self.origin_y = 0;
        self.drag = DragMode::None;
        self.hovered_part = None;
        self.paused = false;
        self.clear_undo_and_trails();
        self.fb.palette = self.assets.game_palette.clone();
        self.mode = ScreenMode::Playfield;
        if puzzle_mode {
            self.play_level_music(self.world.sound_id);
            self.puzzle_splash_ticks = 48; // 2s title splash (`src/puzzdisp.c`)
        } else {
            self.puzzle_splash_ticks = 0;
        }
        self.status_message = if puzzle_mode {
            format!("Puzzle {}: {}", idx + 1, self.world.name)
        } else {
            "Workshop — Freeform Mode".into()
        };
        Ok(())
    }

    /// Load a puzzle using DOS `mode == 9` solution semantics (`src/level.c:516`),
    /// stripping extra/decoy parts (`(flags3 & 0x0100) != 0 && (flags3 & 0x0040) == 0`) into the bin.
    pub fn load_puzzle_solution(&mut self, index: usize) -> Result<(), String> {
        let idx = index.min(TOTAL_PUZZLES - 1);
        let fname = Self::puzzle_filename(idx);
        let lev = self.assets.load_level(&fname)?;
        self.current_puzzle = idx;
        self.world
            .load_level_solution(&lev, &self.assets.part_anims);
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
        self.active_hint_popup = None;
        self.show_gravity = false;
        self.show_solved_banner = false;
        self.info_part = None;
        self.prog_part = None;
        self.edit_modal = EditModal::None;
        self.test_snapshot = None;
        self.bin_scroll = 0;
        self.origin_x = 0;
        self.origin_y = 0;
        self.drag = DragMode::None;
        self.hovered_part = None;
        self.paused = false;
        self.clear_undo_and_trails();
        self.fb.palette = self.assets.game_palette.clone();
        self.mode = ScreenMode::Playfield;
        self.puzzle_splash_ticks = 0;
        self.status_message = format!("Solution {}: {}", idx + 1, self.world.name);
        Ok(())
    }

    pub fn start_workshop(&mut self) {
        self.test_snapshot = None;
        self.edit_modal = EditModal::None;
        let _ = self.load_puzzle(0, false);
        self.world.parts.clear();
        self.world.static_ids.clear();
        self.world.dynamic_ids.clear();
        self.world.goals.clear();
        self.world.goals_enabled = 0;
        self.world.hints.clear();
        self.world.player_color = 3;
        self.world.name = "My Custom Level".into();
        self.world.goal_text = "Drag parts from the bin, lock fixed parts, set a goal, then SAVE or TEST!".into();
    }

    pub fn is_text_input_active(&self) -> bool {
        if self.mode == ScreenMode::HeadToHeadSetup && self.h2h.editing_name != 0 {
            return true;
        }
        if self.mode == ScreenMode::SignIn && self.signin.editing_name {
            return true;
        }
        match &self.edit_modal {
            EditModal::FileDialog { focus_field, .. } => *focus_field != 0,
            EditModal::GoalEditor { editing_text, .. } => *editing_text != 0,
            EditModal::HintLockDialog { editing_text, .. } => *editing_text,
            _ => false,
        }
    }

    pub fn on_char(&mut self, ch: char) {
        if !ch.is_ascii() || ch.is_ascii_control() {
            return;
        }
        if self.mode == ScreenMode::HeadToHeadSetup {
            if self.h2h.editing_name == 1 && self.h2h.name_a.len() < 12 {
                self.h2h.name_a.push(ch);
            } else if self.h2h.editing_name == 2 && self.h2h.name_b.len() < 12 {
                self.h2h.name_b.push(ch);
            }
            return;
        }
        if self.mode == ScreenMode::SignIn && self.signin.editing_name {
            if self.signin.new_name.len() < 18 {
                self.signin.new_name.push(ch);
            }
            return;
        }
        match &mut self.edit_modal {
            EditModal::FileDialog { filename, title, focus_field, .. } => {
                if *focus_field == 1 && filename.len() < 16 {
                    if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' || ch == '.' {
                        filename.push(ch.to_ascii_uppercase());
                    }
                } else if *focus_field == 2 && title.len() < 40 {
                    title.push(ch);
                }
            }
            EditModal::GoalEditor { editing_text, .. } => {
                if *editing_text == 1 && self.world.name.len() < 40 {
                    self.world.name.push(ch);
                } else if *editing_text == 2 && self.world.goal_text.len() < 120 {
                    self.world.goal_text.push(ch);
                }
            }
            EditModal::HintLockDialog { selected_hint, editing_text: true, .. } => {
                if let Some(h) = self.world.hints.get_mut(*selected_hint) {
                    if h.text.len() < 120 {
                        h.text.push(ch);
                    }
                }
            }
            _ => {}
        }
    }

    pub fn on_backspace(&mut self) {
        if self.mode == ScreenMode::HeadToHeadSetup {
            if self.h2h.editing_name == 1 {
                self.h2h.name_a.pop();
            } else if self.h2h.editing_name == 2 {
                self.h2h.name_b.pop();
            }
            return;
        }
        if self.mode == ScreenMode::SignIn && self.signin.editing_name {
            self.signin.new_name.pop();
            return;
        }
        match &mut self.edit_modal {
            EditModal::FileDialog { filename, title, focus_field, .. } => {
                if *focus_field == 1 {
                    filename.pop();
                } else if *focus_field == 2 {
                    title.pop();
                }
            }
            EditModal::GoalEditor { editing_text, .. } => {
                if *editing_text == 1 {
                    self.world.name.pop();
                } else if *editing_text == 2 {
                    self.world.goal_text.pop();
                }
            }
            EditModal::HintLockDialog { selected_hint, editing_text: true, .. } => {
                if let Some(h) = self.world.hints.get_mut(*selected_hint) {
                    h.text.pop();
                }
            }
            _ => {}
        }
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

    /// Active playfield rectangle `(left, top, right, bottom)` in framebuffer pixels.
    /// Full `640×400` in Enhanced Playfield mode; Classic `48..559 × 0..376` otherwise.
    #[inline]
    pub fn field_rect(&self) -> (i32, i32, i32, i32) {
        if self.enhanced_mode && self.mode == ScreenMode::Playfield {
            (0, 0, ENHANCED_WIDTH as i32 - 1, ENHANCED_HEIGHT as i32 - 1)
        } else {
            (FIELD_LEFT, FIELD_TOP, FIELD_RIGHT, FIELD_BOTTOM)
        }
    }

    pub fn set_enhanced_mode(&mut self, enabled: bool) {
        self.enhanced_mode = enabled;
        self.origin_x = 0;
        self.origin_y = 0;
        if enabled && self.mode == ScreenMode::Playfield {
            self.fb.resize(ENHANCED_WIDTH, ENHANCED_HEIGHT);
        } else {
            self.fb.resize(SCREEN_WIDTH, SCREEN_HEIGHT);
        }
    }

    pub(crate) fn drag_kind_str(&self) -> &'static str {
        match &self.drag {
            DragMode::None => "none",
            DragMode::MovingPart(..) => "moving",
            DragMode::ResizingEdge(..) => "resizing",
            DragMode::FromBin(_) => "from_bin",
            DragMode::ConnectBelt(..) => "connect_belt",
            DragMode::ConnectRope { .. } => "connect_rope",
            DragMode::PlacePaired(_) => "place_paired",
        }
    }

    pub(crate) fn drag_connector_info(&self) -> ConnectorInfo {
        match &self.drag {
            DragMode::ConnectBelt(_, first_opt) => ConnectorInfo::Belt(*first_opt),
            DragMode::ConnectRope { first, pulleys, .. } => {
                ConnectorInfo::Rope(*first, pulleys.clone())
            }
            DragMode::MovingPart(id, _, _) => {
                if self
                    .world
                    .part(*id)
                    .map(|p| (p.flags3 & 1) != 0)
                    .unwrap_or(false)
                {
                    ConnectorInfo::Electric(Some(*id))
                } else {
                    ConnectorInfo::None
                }
            }
            DragMode::FromBin(slot_idx) => {
                if self
                    .world
                    .bin_slots
                    .get(*slot_idx)
                    .map(|s| (crate::sim::part_defs::part_desc(s.part_type).flags3 & 1) != 0)
                    .unwrap_or(false)
                {
                    ConnectorInfo::Electric(None)
                } else {
                    ConnectorInfo::None
                }
            }
            _ => ConnectorInfo::None,
        }
    }

    pub fn clear_undo_and_trails(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.drag_undo_pending = None;
        self.current_trails.clear();
        self.last_run_trails.clear();
    }

    pub fn push_undo(&mut self) {
        if self.world.running {
            return;
        }
        let snap = self.world.take_editor_snapshot(self.selected);
        self.undo_stack.push(snap);
        if self.undo_stack.len() > 64 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
        self.editor_dirty = true;
    }

    pub fn can_undo(&self) -> bool {
        !self.world.running && !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.world.running && !self.redo_stack.is_empty()
    }

    pub fn undo(&mut self) -> bool {
        if !self.can_undo() {
            return false;
        }
        let cur = self.world.take_editor_snapshot(self.selected);
        let prev = self.undo_stack.pop().unwrap();
        self.redo_stack.push(cur);
        self.selected = self.world.restore_editor_snapshot(&prev);
        self.drag = DragMode::None;
        self.editor_dirty = true;
        self.sound_queue.push(SoundEvent::PlaySfx(3608));
        true
    }

    pub fn redo(&mut self) -> bool {
        if !self.can_redo() {
            return false;
        }
        let cur = self.world.take_editor_snapshot(self.selected);
        let next = self.redo_stack.pop().unwrap();
        self.undo_stack.push(cur);
        self.selected = self.world.restore_editor_snapshot(&next);
        self.drag = DragMode::None;
        self.editor_dirty = true;
        self.sound_queue.push(SoundEvent::PlaySfx(3608));
        true
    }

    fn sample_trails(&mut self) {
        for &id in &self.world.dynamic_ids {
            let Some(p) = self.world.part(id) else { continue };
            if (p.flags2 & 0x2000) != 0 || (p.flags3 & 0x4000) != 0 {
                continue;
            }
            let pt = p.center();
            if let Some(entry) = self.current_trails.iter_mut().find(|e| e.part_id == id) {
                if entry.points.len() < 180 && entry.points.last().copied() != Some(pt) {
                    entry.points.push(pt);
                }
            } else {
                self.current_trails.push(TrailEntry {
                    part_id: id,
                    part_type: p.part_type,
                    points: vec![pt],
                });
            }
        }
    }

    pub fn toggle_run(&mut self) {
        if self.mode != ScreenMode::Playfield {
            return;
        }
        self.selected = None;
        self.drag = DragMode::None;
        self.paused = false;
        if self.world.running {
            if !self.current_trails.is_empty() {
                self.last_run_trails = std::mem::take(&mut self.current_trails);
            }
            self.world.end_run();
            self.show_solved_banner = false;
            self.sound_queue.push(SoundEvent::PlaySfx(3611));
        } else {
            self.show_solved_banner = false;
            self.current_trails.clear();
            self.world.begin_run();
            self.sample_trails();
            self.sound_queue.push(SoundEvent::PlaySfx(3611));
        }
    }

    /// Advance simulation by exactly one tick, entering paused run mode if stopped.
    pub fn step_once(&mut self) {
        if self.mode != ScreenMode::Playfield {
            return;
        }
        if !self.world.running {
            self.selected = None;
            self.drag = DragMode::None;
            self.show_solved_banner = false;
            self.current_trails.clear();
            self.world.begin_run();
            self.paused = true;
            self.sample_trails();
        }
        let was_running = self.world.running;
        if was_running {
            self.world.step();
            if self.world.run_frames % 2 == 0 {
                self.sample_trails();
            }
        }
    }

    pub fn reset_current_puzzle(&mut self) {
        let idx = self.current_puzzle;
        if self.world.workshop_mode {
            self.start_workshop();
        } else {
            let _ = self.load_puzzle(idx, true);
        }
        self.editor_dirty = true;
    }

    pub fn cancel_drag(&mut self) {
        if let DragMode::PlacePaired(exp_id) = self.drag {
            self.world.return_part_to_bin(exp_id);
            self.selected = None;
            self.sound_queue.push(SoundEvent::PlaySfx(3610));
        }
        self.drag = DragMode::None;
        self.drag_undo_pending = None;
        self.status_message.clear();
    }

    /// Start dragging or connecting from a bin slot (called by the Enhanced HTML bin).
    pub fn start_bin_drag(&mut self, slot_idx: usize) {
        if self.mode != ScreenMode::Playfield || self.world.running {
            return;
        }
        let Some(ptype) = self.world.bin_slots.get(slot_idx).map(|s| s.part_type) else {
            return;
        };
        if !self.h2h.can_pick_from_bin() {
            self.status_message = "Turn limit: already picked 1 new part this turn!".into();
            self.sound_queue.push(SoundEvent::PlaySfx(3620));
            return;
        }
        self.selected = None;
        match ptype {
            8 => {
                self.drag = DragMode::ConnectBelt(slot_idx, None);
                self.status_message = "Click first rotating part to attach Belt (ESC to cancel)".into();
            }
            rt @ (10 | 76) => {
                self.drag = DragMode::ConnectRope {
                    bin_slot: slot_idx,
                    rope_type: rt,
                    first: None,
                    pulleys: Vec::new(),
                };
                self.status_message = "Click first part to attach Rope (ESC to cancel)".into();
            }
            _ => {
                self.drag = DragMode::FromBin(slot_idx);
            }
        }
    }

    pub fn place_from_bin_at(&mut self, slot_idx: usize, wx: i32, wy: i32) -> Option<PartId> {
        if self.mode != ScreenMode::Playfield || self.world.running {
            return None;
        }
        let ptype = self.world.bin_slots.get(slot_idx).map(|s| s.part_type)?;
        if matches!(ptype, 8 | 10 | 76) {
            self.start_bin_drag(slot_idx);
            return None;
        }
        self.push_undo();
        let flags3 = crate::sim::part_defs::part_desc(ptype).flags3;
        let (sx, sy) = self.world.snap_part_pos(ptype, flags3, wx - 16, wy - 16);
        let id = self
            .world
            .spawn_part_from_bin(slot_idx, sx, sy, &self.assets.part_anims)?;
        self.finalize_spawned_part(id, ptype, flags3, sx, sy);
        if ptype == 22 {
            if self.spawn_paired_explosives(id, true).is_none() {
                self.drag = DragMode::None;
            }
        } else {
            self.drag = DragMode::None;
        }
        Some(id)
    }

    pub fn place_workshop_part_at(&mut self, ptype: u16, wx: i32, wy: i32) -> Option<PartId> {
        if self.mode != ScreenMode::Playfield || self.world.running || !self.world.workshop_mode {
            return None;
        }
        if matches!(ptype, 8 | 10 | 76) {
            if let Some(slot_idx) = self.world.bin_slots.iter().position(|s| s.part_type == ptype) {
                self.start_bin_drag(slot_idx);
            }
            return None;
        }
        self.push_undo();
        let flags3 = crate::sim::part_defs::part_desc(ptype).flags3;
        let (sx, sy) = self.world.snap_part_pos(ptype, flags3, wx - 16, wy - 16);
        let id = self
            .world
            .spawn_part_by_type(ptype, sx, sy, &self.assets.part_anims);
        self.finalize_spawned_part(id, ptype, flags3, sx, sy);
        if ptype == 22 {
            if self.spawn_paired_explosives(id, true).is_none() {
                self.drag = DragMode::None;
            }
        } else {
            self.drag = DragMode::None;
        }
        Some(id)
    }

    /// Spawn a part from the parts bin immediately into a live `MovingPart` drag at `(wx, wy)`
    /// so the user drags the real full-sized part with snapping & alignment guides.
    /// Returns `false` for connectors (belts/ropes) after entering connector mode.
    pub fn begin_live_bin_drag(&mut self, slot_idx: usize, wx: i32, wy: i32) -> bool {
        if self.mode != ScreenMode::Playfield || self.world.running {
            return false;
        }
        let Some(ptype) = self.world.bin_slots.get(slot_idx).map(|s| s.part_type) else {
            return false;
        };
        if matches!(ptype, 8 | 10 | 76) {
            self.start_bin_drag(slot_idx);
            return false;
        }
        if !self.h2h.can_pick_from_bin() {
            self.status_message = "Turn limit: already picked 1 new part this turn!".into();
            self.sound_queue.push(SoundEvent::PlaySfx(3620));
            return false;
        }
        let snap = self.world.take_editor_snapshot(self.selected);
        let Some(id) = self
            .world
            .spawn_part_from_bin(slot_idx, wx, wy, &self.assets.part_anims)
        else {
            return false;
        };
        let flags3 = crate::sim::part_defs::part_desc(ptype).flags3;
        let (pw, ph) = self
            .world
            .part(id)
            .map(|p| {
                (
                    p.size.0.max(p.default_size.0).max(16),
                    p.size.1.max(p.default_size.1).max(16),
                )
            })
            .unwrap_or((32, 32));
        let (ox, oy) = (pw / 2, ph / 2);
        let (sx, sy) = self.world.snap_part_pos(ptype, flags3, wx - ox, wy - oy);
        if let Some(p) = self.world.part_mut(id) {
            p.pos = (sx, sy);
            p.saved_pos = (sx, sy);
            p.sync_fixed_from_pos();
        }
        self.finalize_spawned_part(id, ptype, flags3, sx, sy);
        self.drag_undo_pending = Some(snap);
        self.mouse_down = true;
        self.drag = DragMode::MovingPart(id, ox, oy);
        true
    }

    /// Spawn a Workshop catalog part immediately into a live `MovingPart` drag at `(wx, wy)`.
    pub fn begin_live_workshop_drag(&mut self, ptype: u16, wx: i32, wy: i32) -> bool {
        if self.mode != ScreenMode::Playfield || self.world.running || !self.world.workshop_mode {
            return false;
        }
        if matches!(ptype, 8 | 10 | 76) {
            if let Some(slot_idx) = self.world.bin_slots.iter().position(|s| s.part_type == ptype) {
                self.start_bin_drag(slot_idx);
            }
            return false;
        }
        let snap = self.world.take_editor_snapshot(self.selected);
        let id = self
            .world
            .spawn_part_by_type(ptype, wx, wy, &self.assets.part_anims);
        let flags3 = crate::sim::part_defs::part_desc(ptype).flags3;
        let (pw, ph) = self
            .world
            .part(id)
            .map(|p| {
                (
                    p.size.0.max(p.default_size.0).max(16),
                    p.size.1.max(p.default_size.1).max(16),
                )
            })
            .unwrap_or((32, 32));
        let (ox, oy) = (pw / 2, ph / 2);
        let (sx, sy) = self.world.snap_part_pos(ptype, flags3, wx - ox, wy - oy);
        if let Some(p) = self.world.part_mut(id) {
            p.pos = (sx, sy);
            p.saved_pos = (sx, sy);
            p.sync_fixed_from_pos();
        }
        self.finalize_spawned_part(id, ptype, flags3, sx, sy);
        self.drag_undo_pending = Some(snap);
        self.mouse_down = true;
        self.drag = DragMode::MovingPart(id, ox, oy);
        true
    }

    /// Abort an in-progress live drag, restoring the pre-spawn snapshot cleanly.
    pub fn abort_live_drag(&mut self) {
        if let Some(snap) = self.drag_undo_pending.take() {
            self.selected = self.world.restore_editor_snapshot(&snap);
        }
        self.drag = DragMode::None;
        self.mouse_down = false;
    }

    pub(crate) fn spawn_paired_explosives(&mut self, remote_id: PartId, interactive: bool) -> Option<PartId> {
        let (rx, ry, rw) = match self.world.part(remote_id) {
            Some(p) if p.part_type == 22 && p.links[1].is_none() => {
                (p.pos.0, p.pos.1, p.size.0.max(p.default_size.0).max(32))
            }
            _ => return None,
        };
        let raw_x = if rx + rw + 8 <= 540 {
            rx + rw + 8
        } else {
            (rx - 64).max(8)
        };
        let exp_flags3 = crate::sim::part_defs::part_desc(55).flags3;
        let (ex, ey) = self.world.snap_part_pos(55, exp_flags3, raw_x, ry);
        let exp_id = self
            .world
            .spawn_part_by_type(55, ex, ey, &self.assets.part_anims);
        if let Some(rc) = self.world.part_mut(remote_id) {
            rc.links[1] = Some(exp_id);
            rc.links[3] = Some(exp_id);
        }
        if let Some(ex_p) = self.world.part_mut(exp_id) {
            ex_p.links[1] = Some(remote_id);
            ex_p.links[3] = Some(remote_id);
        }
        if interactive {
            self.selected = Some(exp_id);
            self.drag = DragMode::PlacePaired(exp_id);
            self.status_message = "Click to place paired RC Explosives (ESC to cancel)".into();
        }
        Some(exp_id)
    }

    fn finalize_spawned_part(&mut self, id: PartId, pt: u16, flags3: u16, _wx: i32, _wy: i32) {
        if (flags3 & 1) != 0 {
            crate::sim::belts_ropes::attach_socket(&mut self.world, id);
        }
        if pt == 127 {
            if let Some(p) = self.world.part_mut(id) {
                if p.span_a[0] == 0 {
                    p.span_a[0] = 5;
                }
            }
        } else if pt == 136 {
            if let Some(p) = self.world.part_mut(id) {
                if p.span_a[0] == 0 {
                    p.span_a[0] = b'A' as i32;
                }
            }
        }
        self.selected = Some(id);
        self.h2h.record_bin_pick(id);
        self.editor_dirty = true;
        self.sound_queue.push(SoundEvent::PlaySfx(3611));
    }

    pub fn apply_selected_action(&mut self, action: &str) -> bool {
        if self.world.running {
            return false;
        }
        let Some(id) = self.selected else {
            return false;
        };
        if self.world.part(id).map(|p| (p.flags & 0x8000) != 0).unwrap_or(true) {
            return false;
        }
        match action {
            "flip_h" => {
                self.push_undo();
                let ok = self.world.flip_part(id, 1, &self.assets.part_anims);
                if ok { self.sound_queue.push(SoundEvent::PlaySfx(3608)); } else { self.undo_stack.pop(); }
                ok
            }
            "flip_v" => {
                self.push_undo();
                let ok = self.world.flip_part(id, 2, &self.assets.part_anims);
                if ok { self.sound_queue.push(SoundEvent::PlaySfx(3608)); } else { self.undo_stack.pop(); }
                ok
            }
            "rotate" => {
                self.push_undo();
                let ok = self.world.flip_part(id, 15, &self.assets.part_anims);
                if ok { self.sound_queue.push(SoundEvent::PlaySfx(3608)); } else { self.undo_stack.pop(); }
                ok
            }
            "grow" => {
                self.push_undo();
                let ok = self.world.grow_or_shrink_part(id, 16, &self.assets.part_anims);
                if ok { self.sound_queue.push(SoundEvent::PlaySfx(3611)); } else { self.undo_stack.pop(); }
                ok
            }
            "shrink" => {
                self.push_undo();
                let ok = self.world.grow_or_shrink_part(id, -16, &self.assets.part_anims);
                if ok { self.sound_queue.push(SoundEvent::PlaySfx(3611)); } else { self.undo_stack.pop(); }
                ok
            }
            "duplicate" => {
                self.push_undo();
                self.duplicate_selected_part();
                true
            }
            "delete" => {
                self.push_undo();
                self.world.return_part_to_bin(id);
                self.selected = None;
                self.editor_dirty = true;
                self.sound_queue.push(SoundEvent::PlaySfx(3610));
                true
            }
            "configure" => {
                self.prog_part = Some(id);
                self.sound_queue.push(SoundEvent::PlaySfx(3611));
                true
            }
            "lock" => {
                if self.world.workshop_mode {
                    self.push_undo();
                    let _ = self.world.toggle_part_lock(id);
                    self.sound_queue.push(SoundEvent::PlaySfx(3611));
                    true
                } else {
                    false
                }
            }
            "nudge_l" | "nudge_r" | "nudge_u" | "nudge_d" => {
                let (dx, dy) = match action {
                    "nudge_l" => (-1, 0),
                    "nudge_r" => (1, 0),
                    "nudge_u" => (0, -1),
                    _ => (0, 1),
                };
                self.push_undo();
                if let Some(p) = self.world.part_mut(id) {
                    p.pos.0 += dx;
                    p.pos.1 += dy;
                    p.saved_pos = p.pos;
                    p.sync_fixed_from_pos();
                }
                crate::sim::belts_ropes::update_pulleys(&mut self.world, id);
                crate::sim::belts_ropes::update_all_belts_and_ropes(&mut self.world);
                self.editor_dirty = true;
                true
            }
            _ => false,
        }
    }

    pub fn rec_start(&mut self) {
        self.rec_recorder.start();
        self.rec_last_bytes.clear();
        self.status_message = "Recording replay (.REC)...".into();
    }

    pub fn rec_stop(&mut self) -> Vec<u8> {
        let bytes = self.rec_recorder.stop();
        self.rec_last_bytes = bytes.clone();
        self.status_message = format!("Recorded {} bytes (.REC)", bytes.len());
        bytes
    }

    pub fn rec_play_bytes(&mut self, bytes: Vec<u8>) -> bool {
        if bytes.is_empty() {
            return false;
        }
        self.rec_player = Some(RecPlayer::from_bytes(bytes));
        self.rec_prev_buttons = 0;
        self.status_message = "Playing replay (.REC)...".into();
        true
    }

    pub fn rec_stop_playback(&mut self) {
        self.rec_player = None;
        self.rec_prev_buttons = 0;
    }

    pub fn on_mouse_move(&mut self, x: i32, y: i32) {
        let max_w = self.fb.width.max(1) as i32 - 1;
        let max_h = self.fb.height.max(1) as i32 - 1;
        self.mouse_x = x.clamp(0, max_w);
        self.mouse_y = y.clamp(0, max_h);

        if self.mode == ScreenMode::MainMenu {
            self.hovered_menu_id = self.hit_test_menu(self.mouse_x, self.mouse_y);
        } else if self.mode == ScreenMode::Playfield {
            let (fl, ft, fr, fb) = self.field_rect();
            let in_field =
                self.mouse_x >= fl && self.mouse_x <= fr && self.mouse_y >= ft && self.mouse_y <= fb;
            let wx = self.mouse_x - fl + self.origin_x;
            let wy = self.mouse_y - ft + self.origin_y;
            self.hovered_part = if in_field && !self.world.running {
                self.world.hit_test(wx, wy)
            } else {
                None
            };
            if !self.world.running {
                if let DragMode::PlacePaired(exp_id) = self.drag {
                    if in_field {
                        let (flags3, pw, ph) = self
                            .world
                            .part(exp_id)
                            .map(|p| {
                                (
                                    p.flags3,
                                    p.size.0.max(p.default_size.0).max(16),
                                    p.size.1.max(p.default_size.1).max(16),
                                )
                            })
                            .unwrap_or((0, 62, 48));
                        let snapped = self.world.snap_part_pos(55, flags3, wx - pw / 2, wy - ph / 2);
                        if let Some(p) = self.world.part_mut(exp_id) {
                            p.pos = snapped;
                            p.saved_pos = snapped;
                            p.sync_fixed_from_pos();
                        }
                    }
                    return;
                }
            }
            if self.mouse_down && !self.world.running {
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
                        let (ptype, flags3) = self
                            .world
                            .part(id)
                            .map(|p| (p.part_type, p.flags3))
                            .unwrap_or((0, 0));
                        let snapped = self.world.snap_part_pos(ptype, flags3, wx - ox, wy - oy);
                        if let Some(p) = self.world.part_mut(id) {
                            p.pos = snapped;
                            p.saved_pos = snapped;
                            p.sync_fixed_from_pos();
                        }
                        if (flags3 & 1) != 0 {
                            crate::sim::belts_ropes::attach_socket(&mut self.world, id);
                        } else if (flags3 & 2) != 0 {
                            crate::sim::belts_ropes::detach_socket(&mut self.world, id);
                        }
                        crate::sim::belts_ropes::update_pulleys(&mut self.world, id);
                        crate::sim::belts_ropes::update_all_belts_and_ropes(&mut self.world);
                    }
                    DragMode::ResizingEdge(id, edge) => {
                        let locked = self
                            .world
                            .part(id)
                            .map(|p| (p.flags & 0x8000) != 0)
                            .unwrap_or(true);
                        if locked {
                            self.drag = DragMode::None;
                            return;
                        }
                        let target_coord = match edge {
                            ResizeEdge::Left | ResizeEdge::Right => wx,
                            ResizeEdge::Top | ResizeEdge::Bottom => wy,
                        };
                        self.world
                            .resize_part_to_edge(id, edge, target_coord, &self.assets.part_anims);
                    }
                    _ => {}
                }
            }
        }
    }

    pub fn on_mouse_down(&mut self, x: i32, y: i32, right_button: bool) {
        let max_w = self.fb.width.max(1) as i32 - 1;
        let max_h = self.fb.height.max(1) as i32 - 1;
        self.mouse_x = x.clamp(0, max_w);
        self.mouse_y = y.clamp(0, max_h);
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
                if self.handle_help_click(self.mouse_x, self.mouse_y) {
                    return;
                }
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
            ScreenMode::HeadToHeadSetup => {
                self.handle_h2h_setup_click(self.mouse_x, self.mouse_y);
            }
            ScreenMode::GuidedTour => {
                self.handle_tour_menu_click(self.mouse_x, self.mouse_y);
            }
            ScreenMode::SignIn => {
                self.handle_signin_click(self.mouse_x, self.mouse_y);
            }
            ScreenMode::Preferences => {
                self.handle_preferences_click(self.mouse_x, self.mouse_y);
            }
            ScreenMode::Playfield => {
                self.handle_playfield_click(self.mouse_x, self.mouse_y, right_button);
            }
        }
    }

    pub fn on_mouse_up(&mut self, x: i32, y: i32) {
        let max_w = self.fb.width.max(1) as i32 - 1;
        let max_h = self.fb.height.max(1) as i32 - 1;
        self.mouse_x = x.clamp(0, max_w);
        self.mouse_y = y.clamp(0, max_h);
        self.mouse_down = false;

        if self.mode == ScreenMode::Playfield && !self.world.running {
            if self.handle_edit_modal_mouse_up(self.mouse_x, self.mouse_y) {
                self.drag = DragMode::None;
                self.drag_undo_pending = None;
                return;
            }
            let (fl, ft, fr, fb) = self.field_rect();
            let enh_play = self.enhanced_mode;
            if let DragMode::FromBin(slot_idx) = self.drag.clone() {
                let ptype = self.world.bin_slots.get(slot_idx).map(|s| s.part_type);
                let in_field = self.mouse_x >= fl && self.mouse_x <= fr && self.mouse_y >= ft && self.mouse_y <= fb;
                match ptype {
                    Some(8) => {
                        // Click OR drag Belt (`8`): if released directly onto a valid belt-capable part, lock it as `first`.
                        let wx = self.mouse_x - fl + self.origin_x;
                        let wy = self.mouse_y - ft + self.origin_y;
                        let first = if in_field {
                            self.world.hit_test_filtered(wx, wy, 1).filter(|&hid| {
                                crate::sim::belts_ropes::can_attach_belt(&self.world, hid)
                            })
                        } else {
                            None
                        };
                        self.selected = None;
                        self.drag = DragMode::ConnectBelt(slot_idx, first);
                        self.status_message = if first.is_some() {
                            "Click second rotating part to complete Belt (ESC to cancel)".into()
                        } else {
                            "Click first rotating part to attach Belt (ESC to cancel)".into()
                        };
                        return;
                    }
                    Some(rt @ (10 | 76)) => {
                        let wx = self.mouse_x - fl + self.origin_x;
                        let wy = self.mouse_y - ft + self.origin_y;
                        let first = if in_field {
                            self.world.hit_test_filtered(wx, wy, 4).and_then(|hid| {
                                if self.world.part(hid).map(|p| p.part_type != 7).unwrap_or(false) {
                                    crate::sim::belts_ropes::free_rope_slot_at(&self.world, hid, wx, wy)
                                        .map(|slot| (hid, slot))
                                } else {
                                    None
                                }
                            })
                        } else {
                            None
                        };
                        self.selected = None;
                        self.drag = DragMode::ConnectRope {
                            bin_slot: slot_idx,
                            rope_type: rt,
                            first,
                            pulleys: Vec::new(),
                        };
                        self.status_message = if first.is_some() {
                            "Click Pulley or second part to attach Rope (ESC to cancel)".into()
                        } else {
                            "Click first part to attach Rope (ESC to cancel)".into()
                        };
                        return;
                    }
                    Some(pt) if in_field => {
                        self.push_undo();
                        let (pw, ph) = self
                            .world
                            .bin_slots
                            .get(slot_idx)
                            .map(|s| {
                                (
                                    s.size.0.max(s.default_size.0).max(16),
                                    s.size.1.max(s.default_size.1).max(16),
                                )
                            })
                            .unwrap_or((32, 32));
                        let raw_x = self.mouse_x - fl + self.origin_x - pw / 2;
                        let raw_y = self.mouse_y - ft + self.origin_y - ph / 2;
                        let flags3 = crate::sim::part_defs::part_desc(pt).flags3;
                        let (wx, wy) = self.world.snap_part_pos(pt, flags3, raw_x, raw_y);
                        if let Some(id) = self
                            .world
                            .spawn_part_from_bin(slot_idx, wx, wy, &self.assets.part_anims)
                        {
                            self.finalize_spawned_part(id, pt, flags3, wx, wy);
                            if pt == 22 && self.spawn_paired_explosives(id, true).is_some() {
                                self.drag_undo_pending = None;
                                return;
                            }
                        } else {
                            self.undo_stack.pop();
                        }
                    }
                    _ => {}
                }
            } else if let DragMode::MovingPart(id, _, _) = self.drag.clone() {
                if let Some(snap) = self.drag_undo_pending.take() {
                    self.undo_stack.push(snap);
                    if self.undo_stack.len() > 64 {
                        self.undo_stack.remove(0);
                    }
                    self.redo_stack.clear();
                    self.editor_dirty = true;
                }
                // Dragging into the classic parts bin returns the part!
                if !enh_play && self.mouse_x >= fr {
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
                    // Break overstretched unlocked belts on drop (`src/tools.c:467-480`).
                    if let Some(bid) = crate::sim::belts_ropes::belt_owner_of(&self.world, id) {
                        let break_belt = self
                            .world
                            .part(bid)
                            .and_then(|bp| {
                                if (bp.flags & 0x8000) != 0 {
                                    return None;
                                }
                                let b = bp.belt.as_ref()?;
                                let p1 = self.world.part(b.first?)?;
                                let p2 = self.world.part(b.last?)?;
                                let c1 = (p1.pos.0 + p1.hub.0, p1.pos.1 + p1.hub.1);
                                let c2 = (p2.pos.0 + p2.hub.0, p2.pos.1 + p2.hub.1);
                                Some(!crate::sim::belts_ropes::belt_distance_ok(c1, c2))
                            })
                            .unwrap_or(false);
                        if break_belt {
                            self.world.return_part_to_bin(bid);
                            self.sound_queue.push(SoundEvent::PlaySfx(3610));
                        }
                    }
                    crate::sim::behaviors::reset_all_links(&mut self.world);
                    crate::sim::belts_ropes::update_all_belts_and_ropes(&mut self.world);
                    if self
                        .world
                        .part(id)
                        .map(|p| p.part_type == 22 && p.links[1].is_none())
                        .unwrap_or(false)
                    {
                        self.spawn_paired_explosives(id, true);
                        return;
                    }
                }
            } else if matches!(self.drag, DragMode::ResizingEdge(..)) {
                if let Some(snap) = self.drag_undo_pending.take() {
                    self.undo_stack.push(snap);
                    if self.undo_stack.len() > 64 {
                        self.undo_stack.remove(0);
                    }
                    self.redo_stack.clear();
                    self.editor_dirty = true;
                }
            } else if matches!(
                self.drag,
                DragMode::ConnectBelt(..) | DragMode::ConnectRope { .. } | DragMode::PlacePaired(_)
            ) {
                // Stay in interactive connection / paired placement mode across mouse up.
                return;
            }
        }
        self.drag_undo_pending = None;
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
                } else if matches!(action, KeyAction::Help) {
                    self.open_help(Some(16008));
                } else if matches!(action, KeyAction::Music) {
                    self.open_music_box();
                }
            }
            ScreenMode::PuzzlePicker | ScreenMode::Credits => {
                if matches!(action, KeyAction::Escape) {
                    self.mode = ScreenMode::MainMenu;
                    self.fb.palette = self.assets.game_palette.clone();
                }
            }
            ScreenMode::HeadToHeadSetup => {
                if matches!(action, KeyAction::Escape) {
                    self.h2h.active = false;
                    self.mode = ScreenMode::MainMenu;
                    self.fb.palette = self.assets.game_palette.clone();
                } else if matches!(action, KeyAction::Enter) {
                    self.start_h2h_match();
                } else if matches!(action, KeyAction::Tab) {
                    self.h2h.editing_name = (self.h2h.editing_name + 1) % 3;
                }
            }
            ScreenMode::GuidedTour | ScreenMode::SignIn | ScreenMode::Preferences => {
                if matches!(action, KeyAction::Escape) {
                    self.mode = ScreenMode::MainMenu;
                    self.fb.palette = self.assets.game_palette.clone();
                }
            }
            ScreenMode::Playfield => match action {
                KeyAction::Escape => {
                    if self.help_state.open {
                        self.help_state.open = false;
                    } else if self.tour.is_some() {
                        self.exit_tour();
                    } else if self.music_box.open {
                        self.music_box.open = false;
                    } else if self.edit_modal != EditModal::None {
                        self.edit_modal = EditModal::None;
                    } else if self.info_part.is_some() {
                        self.info_part = None;
                    } else if self.prog_part.is_some() {
                        self.prog_part = None;
                    } else if !matches!(self.drag, DragMode::None) {
                        if let DragMode::PlacePaired(exp_id) = self.drag {
                            self.world.return_part_to_bin(exp_id);
                            self.selected = None;
                            self.sound_queue.push(SoundEvent::PlaySfx(3610));
                        }
                        self.drag = DragMode::None;
                        self.status_message.clear();
                    } else if self.show_gravity {
                        self.show_gravity = false;
                    } else if self.world.running {
                        self.toggle_run();
                    } else {
                        self.h2h.active = false;
                        self.h2h.round_modal = None;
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
                    self.apply_selected_action("flip_h");
                }
                KeyAction::FlipV => {
                    self.apply_selected_action("flip_v");
                }
                KeyAction::Rotate => {
                    self.apply_selected_action("rotate");
                }
                KeyAction::Grow => {
                    self.apply_selected_action("grow");
                }
                KeyAction::Shrink => {
                    self.apply_selected_action("shrink");
                }
                KeyAction::Delete => {
                    self.apply_selected_action("delete");
                }
                KeyAction::NextPuzzle => {
                    let next = (self.current_puzzle + 1) % TOTAL_PUZZLES;
                    let _ = self.load_puzzle(next, true);
                }
                KeyAction::PrevPuzzle => {
                    let prev = (self.current_puzzle + TOTAL_PUZZLES - 1) % TOTAL_PUZZLES;
                    let _ = self.load_puzzle(prev, true);
                }
                KeyAction::Rewind => {
                    if self.world.rewind_steps(6) {
                        self.show_solved_banner = false;
                        self.sound_queue.push(SoundEvent::PlaySfx(3608));
                    }
                }
                KeyAction::Duplicate => {
                    self.duplicate_selected_part();
                }
                KeyAction::Help => {
                    self.open_help(Some(10006));
                }
                KeyAction::Music => {
                    self.open_music_box();
                }
                KeyAction::Screenshot => {
                    self.save_ilbm_snapshot();
                }
                KeyAction::Tab => {
                    match &mut self.edit_modal {
                        EditModal::FileDialog { focus_field, .. } => {
                            *focus_field = (*focus_field + 1) % 3;
                        }
                        EditModal::GoalEditor { editing_text, .. } => {
                            *editing_text = (*editing_text + 1) % 3;
                        }
                        _ => {
                            self.focus.move_focus(true);
                        }
                    }
                }
                KeyAction::Left => self.origin_x = (self.origin_x - 24).max(-100),
                KeyAction::Right => self.origin_x = (self.origin_x + 24).min(320),
                KeyAction::Up => self.origin_y = (self.origin_y - 24).max(-60),
                KeyAction::Down => self.origin_y = (self.origin_y + 24).min(240),
            },
        }
    }

    /// Trigger an uncompressed 8-plane `.LBM` screenshot download (`src/snapshot.c`, `src/ilbm.c`).
    pub fn save_ilbm_snapshot(&mut self) {
        self.snapshot_counter += 1;
        let bytes = encode_ilbm(&self.fb);
        let name = format!("TIM2_{:03}.LBM", self.snapshot_counter);
        self.pending_download = Some((name.clone(), bytes));
        self.status_message = format!("Saved screenshot {}", name);
        self.sound_queue.push(SoundEvent::PlaySfx(3611));
    }

    pub fn start_rec_replay(&mut self, resource_name: &str) -> bool {
        if let Some(raw) = self.assets.archive.get(resource_name) {
            self.rec_player = Some(RecPlayer::from_bytes(raw.to_vec()));
            return true;
        }
        false
    }

    pub fn tick(&mut self) {
        if self.rec_recorder.active {
            self.rec_recorder.record_frame(InputSnapshot {
                buttons: if self.mouse_down { 1 } else { 0 },
                other_buttons: 0,
                mouse_x: self.mouse_x.max(0) as u16,
                mouse_y: self.mouse_y.max(0) as u16,
                key_down: 0,
                modifiers: 0,
                pointer_x: self.mouse_x.max(0) as u16,
                pointer_y: self.mouse_y.max(0) as u16,
                restrict_mouse: false,
            });
        }
        let rec_snap = self.rec_player.as_mut().and_then(|p| p.next_frame());
        if let Some(snap) = rec_snap {
            let px = (snap.pointer_x as i32).clamp(0, self.fb.width.max(1) as i32 - 1);
            let py = (snap.pointer_y as i32).clamp(0, self.fb.height.max(1) as i32 - 1);
            let prev_btn = self.rec_prev_buttons;
            self.rec_prev_buttons = snap.buttons;
            if (prev_btn & 1) == 0 && (snap.buttons & 1) != 0 {
                self.on_mouse_down(px, py, false);
            } else if (prev_btn & 1) != 0 && (snap.buttons & 1) == 0 {
                self.on_mouse_up(px, py);
            } else {
                self.on_mouse_move(px, py);
            }
        } else if self.rec_player.is_some() {
            self.rec_player = None;
            self.rec_prev_buttons = 0;
        }
        self.tick_count = self.tick_count.wrapping_add(1);
        match self.mode {
            ScreenMode::IntroSierra => {
                if self.tick_count == 1 {
                    self.sound_queue.push(SoundEvent::PlaySfx(3616));
                }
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
                if self.puzzle_splash_ticks > 0 {
                    self.puzzle_splash_ticks -= 1;
                }
                let tip = self.current_tooltip_text();
                self.tooltip.update(tip);
                self.tick_tour();
                if self.h2h.active && self.h2h.turn_banner_ticks > 0 {
                    self.h2h.turn_banner_ticks -= 1;
                }
                if self.h2h.active && !self.world.running && self.h2h.round_modal.is_none() && self.edit_modal == EditModal::None {
                    self.h2h.timer_ticks -= 1;
                    if self.h2h.timer_ticks <= 0 {
                        self.h2h_end_turn();
                    }
                }
                if self.world.running && !self.paused {
                    self.world.step();
                    if self.world.run_frames % 2 == 0 {
                        self.sample_trails();
                    }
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
                    if self.world.goal_status == 2 && !self.show_solved_banner && self.h2h.round_modal.is_none() {
                        if self.h2h.active {
                            self.h2h.on_round_won();
                            self.sound_queue.push(SoundEvent::PlaySfx(3617));
                        } else {
                            self.show_solved_banner = true;
                            if !self.world.workshop_mode && self.test_snapshot.is_none() && self.current_puzzle < TOTAL_PUZZLES {
                                let was_solved = self.solved[self.current_puzzle];
                                self.solved[self.current_puzzle] = true;
                                if !was_solved {
                                    self.profiles_dirty = true;
                                    self.check_bin_solved_trophy(self.current_puzzle);
                                }
                            }
                            // Authentic puzzle-solved sound (`src/solved.c:39`).
                            self.sound_queue.push(SoundEvent::PlaySfx(3617));
                        }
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
                self.h2h.active = false;
                let next = (0..TOTAL_PUZZLES)
                    .find(|&i| !self.solved[i])
                    .unwrap_or(self.current_puzzle);
                let _ = self.load_puzzle(next, true);
            }
            16011 => {
                self.h2h.active = false;
                self.tour = None;
                self.start_workshop();
            }
            16012 => {
                // 2-Player Head-to-Head setup (`src/head2hed.c`).
                self.tour = None;
                self.open_h2h_setup();
            }
            16013 => {
                // Professor Tim's Guided Tours (`src/tour.c`).
                self.open_tour_menu();
            }
            16014 => {
                // Multi-player Sign-In (`src/signin.c`).
                self.tour = None;
                self.open_signin();
            }
            16015 => {
                // Puzzle Maker Walk-Through with Professor Tim (`mode == 6`, `PROFESOR.RES`).
                self.h2h.active = false;
                self.start_professor_walkthrough();
            }
            16016 => {
                self.mode = ScreenMode::Credits;
                self.credits_scroll = 0;
            }
            16008 => {
                self.open_help(Some(16008));
            }
            16018 => {
                // Preferences dialog (`src/userpref.c`).
                self.open_preferences();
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
        // Dismiss puzzle title splash on click (`src/puzzdisp.c`).
        if self.puzzle_splash_ticks > 0 {
            self.puzzle_splash_ticks = 0;
            return;
        }
        // Bin Solved Trophy modal (`src/binsolve.c`).
        if self.bin_solved_modal.is_some() {
            if (270..=370).contains(&x) && (272..=300).contains(&y) {
                self.bin_solved_modal = None;
            }
            return;
        }
        // Professor Tim Guided Tour / Walk-Through overlay controls.
        if self.tour.is_some() && self.handle_tour_overlay_click(x, y) {
            return;
        }

        // Head-to-Head round/match result modal.
        if self.h2h.active && self.h2h.round_modal.is_some() {
            if self.handle_h2h_modal_click(x, y) {
                return;
            }
        }

        // Dismiss active hint marker popup (`src/hintbox.c:show_hint_box`).
        if self.active_hint_popup.is_some() {
            self.active_hint_popup = None;
            return;
        }
        // Check click on visible hint markers (`H1..H8`).
        let (fl, ft, fr, fb) = self.field_rect();
        if self.show_hints && !self.world.running {
            for (i, h) in self.world.hints.iter().enumerate() {
                let hx = h.x + fl - self.origin_x;
                let hy = h.y + ft - self.origin_y;
                if x >= hx && x <= hx + 22 && y >= hy && y <= hy + 22 {
                    self.active_hint_popup = Some(i);
                    self.sound_queue.push(SoundEvent::PlaySfx(3611));
                    return;
                }
            }
        }
        // Edit-mode modal overlays (`dosreq.c`, `solve.c`, `hintbox.c`).
        if self.handle_edit_modal_click(x, y) {
            return;
        }

        // Music & Sound Box overlay (`musicbox.c`).
        if self.handle_music_box_click(x, y) {
            return;
        }
        // Context-Sensitive Help overlay (`help.c`).
        if self.handle_help_click(x, y) {
            return;
        }

        // Part Info modal overlay (`INFO.RES`).
        if self.info_part.is_some() {
            if x >= 270 && x <= 370 && y >= 292 && y <= 322 || x < 140 || x > 500 || y < 80 || y > 336 {
                self.info_part = None;
            }
            return;
        }

        // Program Part modal overlay (`PROGPART.RES`).
        if let Some(pid) = self.prog_part {
            if self.handle_prog_click(pid, x, y) {
                return;
            }
        }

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

        // Gravity / Air Density / Background Color dialog clicks (`src/gravity.c:98-105`).
        if self.show_gravity {
            if x >= 175 && x <= 465 && y >= 95 && y <= 315 {
                // Gravity row (`y = 148..176`, 0..=512).
                if y >= 148 && y <= 176 {
                    if !self.world.workshop_mode {
                        self.status_message = "Gravity is locked in Puzzle Mode (editable in Workshop)".into();
                        self.sound_queue.push(SoundEvent::PlaySfx(3620));
                    } else if x >= 340 && x <= 372 {
                        self.world.gravity = (self.world.gravity - 32).max(0);
                        crate::sim::physics::update_part_forces(&mut self.world);
                        self.sound_queue.push(SoundEvent::PlaySfx(3611));
                    } else if x >= 380 && x <= 412 {
                        self.world.gravity = (self.world.gravity + 32).min(512);
                        crate::sim::physics::update_part_forces(&mut self.world);
                        self.sound_queue.push(SoundEvent::PlaySfx(3611));
                    } else if x >= 245 && x <= 334 {
                        let frac = (x - 245) as f32 / 89.0;
                        self.world.gravity = ((frac * 512.0).round() as i32).clamp(0, 512);
                        crate::sim::physics::update_part_forces(&mut self.world);
                        self.sound_queue.push(SoundEvent::PlaySfx(3611));
                    }
                // Air Density row (`y = 188..216`, 0..=128).
                } else if y >= 188 && y <= 216 {
                    if !self.world.workshop_mode {
                        self.status_message = "Air density is locked in Puzzle Mode (editable in Workshop)".into();
                        self.sound_queue.push(SoundEvent::PlaySfx(3620));
                    } else if x >= 340 && x <= 372 {
                        self.world.air_density = (self.world.air_density - 8).max(0);
                        crate::sim::physics::update_part_forces(&mut self.world);
                        self.sound_queue.push(SoundEvent::PlaySfx(3611));
                    } else if x >= 380 && x <= 412 {
                        self.world.air_density = (self.world.air_density + 8).min(128);
                        crate::sim::physics::update_part_forces(&mut self.world);
                        self.sound_queue.push(SoundEvent::PlaySfx(3611));
                    } else if x >= 245 && x <= 334 {
                        let frac = (x - 245) as f32 / 89.0;
                        self.world.air_density = ((frac * 128.0).round() as i32).clamp(0, 128);
                        crate::sim::physics::update_part_forces(&mut self.world);
                        self.sound_queue.push(SoundEvent::PlaySfx(3611));
                    }
                // Background Color row (`y = 228..256`, always editable 1..=15).
                } else if y >= 228 && y <= 256 {
                    if x >= 340 && x <= 372 {
                        self.world.player_color = if self.world.player_color <= 1 {
                            15
                        } else {
                            self.world.player_color - 1
                        };
                        self.sound_queue.push(SoundEvent::PlaySfx(3611));
                    } else if x >= 380 && x <= 412 {
                        self.world.player_color = if self.world.player_color >= 15 {
                            1
                        } else {
                            self.world.player_color + 1
                        };
                        self.sound_queue.push(SoundEvent::PlaySfx(3611));
                    }
                // Close button.
                } else if y >= 274 && y <= 302 && x >= 270 && x <= 370 {
                    self.show_gravity = false;
                }
                return;
            } else {
                self.show_gravity = false;
            }
        }

        // Left Control Panel (`x < 48`) — Classic Mode only.
        if !self.enhanced_mode && x < FIELD_LEFT {
            if self.world.workshop_mode || self.test_snapshot.is_some() {
                // Edit / Test Mode Panel (`src/panel.c`).
                if y < 38 {
                    self.test_snapshot = None;
                    self.edit_modal = EditModal::None;
                    self.mode = ScreenMode::MainMenu;
                    self.fb.palette = self.assets.game_palette.clone();
                } else if y < 90 {
                    if self.test_snapshot.is_some() {
                        self.toggle_test_puzzle();
                    }
                    self.open_file_dialog(true);
                } else if y < 140 {
                    self.show_gravity = !self.show_gravity;
                } else if y < 190 {
                    if self.test_snapshot.is_some() {
                        self.toggle_test_puzzle();
                    }
                    self.open_hint_lock_dialog();
                } else if y < 240 {
                    self.toggle_test_puzzle();
                } else if y < 290 {
                    if self.test_snapshot.is_some() {
                        self.toggle_test_puzzle();
                    } else {
                        self.start_workshop();
                    }
                } else if y < 340 {
                    self.open_music_box();
                } else {
                    self.start_professor_walkthrough();
                }
                return;
            }
            if y < 38 {
                self.mode = ScreenMode::MainMenu;
                self.fb.palette = self.assets.game_palette.clone();
            } else if y < 86 {
                self.mode = ScreenMode::PuzzlePicker;
            } else if y < 130 {
                let idx = self.current_puzzle;
                let _ = self.load_puzzle(idx, true);
            } else if y < 174 {
                self.show_hints = !self.show_hints;
            } else if y < 218 {
                self.show_gravity = !self.show_gravity;
            } else if y < 262 {
                self.open_music_box();
            } else if y < 318 {
                let prev = (self.current_puzzle + TOTAL_PUZZLES - 1) % TOTAL_PUZZLES;
                let _ = self.load_puzzle(prev, true);
            } else if y < 376 {
                let next = (self.current_puzzle + 1) % TOTAL_PUZZLES;
                let _ = self.load_puzzle(next, true);
            }
            return;
        }

        // Right Parts Bin (`x >= 560`) — Classic Mode only.
        if !self.enhanced_mode && x >= FIELD_RIGHT {
            // Go/Stop button at top (`y < 70`).
            if y < 70 {
                self.toggle_run();
                return;
            }
            // Layer toggle row (`y = 312..336`).
            if y >= 312 && y <= 336 {
                if self.world.workshop_mode && !self.world.running {
                    if x < 600 {
                        self.world.toggle_background_picker();
                        self.bin_scroll = 0;
                        self.selected = None;
                        self.sound_queue.push(SoundEvent::PlaySfx(3611));
                        self.status_message = if self.world.pick_background {
                            "Scenery Layer Mode — place trees, clouds, backdrops & color blocks".into()
                        } else {
                            "Foreground Parts Mode".into()
                        };
                    } else {
                        self.world.show_background = !self.world.show_background;
                        self.sound_queue.push(SoundEvent::PlaySfx(3611));
                    }
                } else {
                    self.world.show_background = !self.world.show_background;
                    self.sound_queue.push(SoundEvent::PlaySfx(3611));
                }
                return;
            }
            // Scroll arrows at bottom (`y >= 340`).
            if y >= 340 {
                if x < 600 && self.bin_scroll > 0 {
                    self.bin_scroll -= 1;
                } else if x >= 600 && self.bin_scroll + 5 < self.world.bin_slots.len() {
                    self.bin_scroll += 1;
                }
                return;
            }
            // Start dragging from bin slot (`y = 72..307`, 5 rows of 47px).
            if !self.world.running && y >= 72 && y < 307 {
                if !self.h2h.can_pick_from_bin() {
                    self.status_message = "Turn limit: already picked 1 new part this turn!".into();
                    self.sound_queue.push(SoundEvent::PlaySfx(3620));
                    return;
                }
                let row = ((y - 72) / 47) as usize;
                let slot_idx = self.bin_scroll + row;
                if slot_idx < self.world.bin_slots.len() {
                    self.drag = DragMode::FromBin(slot_idx);
                    self.selected = None;
                }
            }
            return;
        }

        // Bottom Goal Bar (`y > FIELD_BOTTOM`) — Classic Mode only.
        if !self.enhanced_mode && y > FIELD_BOTTOM {
            if self.h2h.active && !self.world.running && (512..=618).contains(&x) && (392..=420).contains(&y) {
                self.h2h_end_turn();
            }
            return;
        }

        // Playfield interaction.
        if self.world.running {
            return;
        }
        let _ = (fr, fb);
        let wx = x - fl + self.origin_x;
        let wy = y - ft + self.origin_y;

        // Handle interactive Belt / Rope connection clicks and paired RC Explosives placement.
        match self.drag.clone() {
            DragMode::PlacePaired(exp_id) => {
                if right_button {
                    self.world.return_part_to_bin(exp_id);
                    self.selected = None;
                    self.drag = DragMode::None;
                    self.status_message.clear();
                    self.sound_queue.push(SoundEvent::PlaySfx(3610));
                    return;
                }
                let (flags3, pw, ph) = self
                    .world
                    .part(exp_id)
                    .map(|p| {
                        (
                            p.flags3,
                            p.size.0.max(p.default_size.0).max(16),
                            p.size.1.max(p.default_size.1).max(16),
                        )
                    })
                    .unwrap_or((0, 62, 48));
                let snapped = self.world.snap_part_pos(55, flags3, wx - pw / 2, wy - ph / 2);
                if let Some(p) = self.world.part_mut(exp_id) {
                    p.pos = snapped;
                    p.saved_pos = snapped;
                    p.sync_fixed_from_pos();
                }
                self.selected = Some(exp_id);
                self.drag = DragMode::None;
                self.status_message.clear();
                self.editor_dirty = true;
                self.sound_queue.push(SoundEvent::PlaySfx(3611));
                return;
            }
            DragMode::ConnectBelt(slot_idx, first_opt) => {
                if right_button {
                    self.drag = DragMode::None;
                    self.status_message.clear();
                    return;
                }
                if let Some(hit_id) = self.world.hit_test_filtered(wx, wy, 1) {
                    if crate::sim::belts_ropes::can_attach_belt(&self.world, hit_id) {
                        if let Some(first_id) = first_opt {
                            if first_id != hit_id {
                                self.push_undo();
                                if let Some(bid) = crate::sim::belts_ropes::connect_belt(&mut self.world, first_id, hit_id) {
                                    if !self.world.workshop_mode {
                                        if let Some(s) = self.world.bin_slots.get_mut(slot_idx) {
                                            s.count -= 1;
                                            if s.count <= 0 {
                                                self.world.bin_slots.remove(slot_idx);
                                            }
                                        }
                                    }
                                    self.h2h.record_bin_pick(bid);
                                    self.sound_queue.push(SoundEvent::PlaySfx(3611));
                                    self.drag = DragMode::None;
                                    self.status_message.clear();
                                    return;
                                } else {
                                    self.undo_stack.pop();
                                    let c1 = self.world.part(first_id).map(|p| (p.pos.0 + p.hub.0, p.pos.1 + p.hub.1));
                                    let c2 = self.world.part(hit_id).map(|p| (p.pos.0 + p.hub.0, p.pos.1 + p.hub.1));
                                    if let (Some(a), Some(b)) = (c1, c2) {
                                        if !crate::sim::belts_ropes::belt_distance_ok(a, b) {
                                            self.status_message = "Belt too long! Move parts closer (max 140px).".into();
                                        }
                                    }
                                }
                            }
                        } else {
                            self.drag = DragMode::ConnectBelt(slot_idx, Some(hit_id));
                            self.sound_queue.push(SoundEvent::PlaySfx(3611));
                            self.status_message = "Click second rotating part to complete Belt (ESC to cancel)".into();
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
                if let Some(hit_id) = self.world.hit_test_filtered(wx, wy, 4) {
                    let hit_type = self.world.part(hit_id).map(|p| p.part_type).unwrap_or(0);
                    if let Some((fid, fslot)) = first {
                        if hit_type == 7 && pulleys.last() == Some(&hit_id) {
                            // Clicking the last added pulley again undoes/pops it (`src/tools.c:336-354`).
                            pulleys.pop();
                            self.drag = DragMode::ConnectRope {
                                bin_slot,
                                rope_type,
                                first: Some((fid, fslot)),
                                pulleys,
                            };
                            self.sound_queue.push(SoundEvent::PlaySfx(3611));
                            self.status_message = "Pulley removed - click Pulley or second part (ESC to cancel)".into();
                            return;
                        } else if hit_type == 7 && !pulleys.contains(&hit_id) && hit_id != fid {
                            if crate::sim::belts_ropes::free_rope_slot_at(&self.world, hit_id, wx, wy).is_some() {
                                pulleys.push(hit_id);
                                self.drag = DragMode::ConnectRope {
                                    bin_slot,
                                    rope_type,
                                    first: Some((fid, fslot)),
                                    pulleys,
                                };
                                self.sound_queue.push(SoundEvent::PlaySfx(3611));
                                self.status_message = "Click next Pulley (or same Pulley to undo) or second part".into();
                                return;
                            }
                        } else if hit_id != fid
                            && hit_type != 7
                            && !crate::sim::belts_ropes::already_rope_connected(&self.world, fid, hit_id)
                        {
                            if let Some(lslot) = crate::sim::belts_ropes::free_rope_slot_at(&self.world, hit_id, wx, wy) {
                                self.push_undo();
                                if let Some(rid) = crate::sim::belts_ropes::connect_rope(
                                    &mut self.world,
                                    rope_type,
                                    fid,
                                    fslot,
                                    &pulleys,
                                    hit_id,
                                    lslot,
                                ) {
                                    if !self.world.workshop_mode {
                                        if let Some(s) = self.world.bin_slots.get_mut(bin_slot) {
                                            s.count -= 1;
                                            if s.count <= 0 {
                                                self.world.bin_slots.remove(bin_slot);
                                            }
                                        }
                                    }
                                    self.h2h.record_bin_pick(rid);
                                    self.sound_queue.push(SoundEvent::PlaySfx(3611));
                                    self.drag = DragMode::None;
                                    self.status_message.clear();
                                    return;
                                } else {
                                    self.undo_stack.pop();
                                }
                            }
                        }
                    } else if hit_type != 7 {
                        if let Some(fslot) = crate::sim::belts_ropes::free_rope_slot_at(&self.world, hit_id, wx, wy) {
                            self.drag = DragMode::ConnectRope {
                                bin_slot,
                                rope_type,
                                first: Some((hit_id, fslot)),
                                pulleys,
                            };
                            self.sound_queue.push(SoundEvent::PlaySfx(3611));
                            self.status_message = "Click Pulley or second part to attach Rope (ESC to cancel)".into();
                            return;
                        }
                    }
                }
                self.sound_queue.push(SoundEvent::PlaySfx(3620));
                return;
            }
            _ => {}
        }

        // Check animated edit handles on selected unlocked part (`src/edit.c:hit_handle`).
        if let Some(sel_id) = self.selected {
            if let Some(p) = self.world.part(sel_id).cloned() {
                if (p.flags & 0x8000) == 0 {
                    let (bx, by, w, h) = crate::sim::belts_ropes::part_selection_bounds(&self.world, &p);
                    let x1 = bx - self.origin_x + fl;
                    let y1 = by - self.origin_y + ft;
                    let x2 = x1 + w;
                    let y2 = y1 + h;
                    let xm = x1 + w / 2;
                    let ym = y1 + h / 2;
                    let can_h = (p.flags2 & 0x80) != 0;
                    let can_v = (p.flags2 & 0x100) != 0;
                    let can_flip = (p.flags & 0x600) != 0;
                    let can_prog = (p.flags3 & 0x400) != 0;
                    let is_bg = (p.flags3 & 0x1000) != 0;
                    let (trash_x, trash_y) = ((x1 - 36).max(fl), (y1 - 36).max(ft));

                    // Scenery Z-order handles (`26` Bring Forward top-right, `27` Send Backward bottom-right).
                    if is_bg {
                        if x >= x2 && x < x2 + 36 && y >= y1 - 36 && y < y1 {
                            self.world.bring_part_forward(sel_id);
                            self.sound_queue.push(SoundEvent::PlaySfx(3611));
                            self.status_message = "Brought scenery forward".into();
                            return;
                        }
                        if x >= x2 && x < x2 + 36 && y >= y2 && y < y2 + 36 {
                            self.world.send_part_backward(sel_id);
                            self.sound_queue.push(SoundEvent::PlaySfx(3611));
                            self.status_message = "Sent scenery backward".into();
                            return;
                        }
                    } else if self.is_editing_mode() {
                        // Top-right: Lock/Unlock toggle (`flags3 ^= 0x40`, tags `13`/`14`).
                        if x >= x2 && x < x2 + 36 && y >= y1 - 36 && y < y1 {
                            let locked = self.world.toggle_part_lock(sel_id);
                            self.sound_queue.push(SoundEvent::PlaySfx(3611));
                            self.status_message = if locked {
                                "Part LOCKED (fixed in puzzle)".into()
                            } else {
                                "Part UNLOCKED (goes to player bin)".into()
                            };
                            return;
                        }
                        // Top-center: Goal Editor handle (`tag 21`).
                        let (gx, gy) = if can_v { (x2, ym - 18) } else { (xm - 18, y1 - 36) };
                        if x >= gx && x < gx + 36 && y >= gy && y < gy + 36 {
                            self.open_goal_editor(sel_id);
                            self.sound_queue.push(SoundEvent::PlaySfx(3611));
                            return;
                        }
                    }

                    // Top-left: Trash / return to bin.
                    if x >= trash_x && x < trash_x + 36 && y >= trash_y && y < trash_y + 36 {
                        self.push_undo();
                        self.world.return_part_to_bin(sel_id);
                        self.selected = None;
                        self.sound_queue.push(SoundEvent::PlaySfx(3610));
                        return;
                    }
                    // Horizontal resize handles (left / right).
                    if can_h && y >= ym - 18 && y < ym + 18 {
                        if x >= x1 - 36 && x < x1 {
                            self.drag_undo_pending = Some(self.world.take_editor_snapshot(self.selected));
                            self.drag = DragMode::ResizingEdge(sel_id, ResizeEdge::Left);
                            return;
                        }
                        if x >= x2 && x < x2 + 36 {
                            self.drag_undo_pending = Some(self.world.take_editor_snapshot(self.selected));
                            self.drag = DragMode::ResizingEdge(sel_id, ResizeEdge::Right);
                            return;
                        }
                    }
                    // Vertical resize handles (top / bottom).
                    if can_v && x >= xm - 18 && x < xm + 18 {
                        if y >= y1 - 36 && y < y1 {
                            self.drag_undo_pending = Some(self.world.take_editor_snapshot(self.selected));
                            self.drag = DragMode::ResizingEdge(sel_id, ResizeEdge::Top);
                            return;
                        }
                        if y >= y2 && y < y2 + 36 {
                            self.drag_undo_pending = Some(self.world.take_editor_snapshot(self.selected));
                            self.drag = DragMode::ResizingEdge(sel_id, ResizeEdge::Bottom);
                            return;
                        }
                    }
                    // Bottom-left: Flip / Rotate.
                    if can_flip && x >= x1 - 36 && x < x1 && y >= y2 && y < y2 + 36 {
                        let dir = if (p.flags & 0x600) == 0x600 {
                            15
                        } else if (p.flags & 0x400) != 0 {
                            1
                        } else {
                            2
                        };
                        if self.world.flip_part(sel_id, dir, &self.assets.part_anims) {
                            self.sound_queue.push(SoundEvent::PlaySfx(3608));
                        }
                        return;
                    }
                    // Bottom-right: `?` Part Info modal (shifted when scenery z-order handles occupy bottom-right).
                    let (info_x, info_y) = if is_bg { (xm - 18, y2) } else { (x2, y2) };
                    if x >= info_x && x < info_x + 36 && y >= info_y && y < info_y + 36 && !(is_bg && can_v) {
                        self.info_part = Some(p.part_type);
                        self.sound_queue.push(SoundEvent::PlaySfx(3611));
                        return;
                    }
                    // Program Part handle (`flags3 & 0x400`).
                    if can_prog {
                        let (px, py) = if can_h { (x1 - 36, y2) } else { (x2, ym - 18) };
                        if x >= px && x < px + 36 && y >= py && y < py + 36 {
                            self.prog_part = Some(sel_id);
                            self.sound_queue.push(SoundEvent::PlaySfx(3611));
                            return;
                        }
                    }
                    if right_button && wx >= p.pos.0 && wx <= p.pos.0 + w && wy >= p.pos.1 && wy <= p.pos.1 + h {
                        if self.world.flip_part(sel_id, 15, &self.assets.part_anims) {
                            self.sound_queue.push(SoundEvent::PlaySfx(3608));
                        }
                        return;
                    }
                }
            }
        }

        // Allow selecting unlocked attached Ropes (`10`/`76`) and Belts (`8`) even on locked endpoints (`src/pick.c:82-120`).
        if let Some(conn_id) = crate::sim::belts_ropes::hit_test_connector(&self.world, wx, wy) {
            if !self.h2h.can_edit_part(conn_id) {
                self.status_message = "Turn limit: already edited 1 part this turn! Press END TURN.".into();
                self.sound_queue.push(SoundEvent::PlaySfx(3620));
                return;
            }
            self.h2h.record_edit_part(conn_id);
            self.selected = Some(conn_id);
            self.sound_queue.push(SoundEvent::PlaySfx(3611));
            return;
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
            if !self.h2h.can_edit_part(hit_id) {
                self.status_message = "Turn limit: already edited 1 part this turn! Press END TURN.".into();
                self.sound_queue.push(SoundEvent::PlaySfx(3620));
                return;
            }
            self.h2h.record_edit_part(hit_id);
            self.selected = Some(hit_id);
            if right_button {
                self.push_undo();
                if self.world.flip_part(hit_id, 15, &self.assets.part_anims) {
                    self.sound_queue.push(SoundEvent::PlaySfx(3608));
                } else {
                    self.undo_stack.pop();
                }
            } else if let Some(p) = self.world.part(hit_id) {
                self.drag_undo_pending = Some(self.world.take_editor_snapshot(Some(hit_id)));
                self.drag = DragMode::MovingPart(hit_id, wx - p.pos.0, wy - p.pos.1);
            }
        } else {
            self.selected = None;
        }
    }

    /// Render the active screen into a dynamically-sized RGBA8 buffer (`width * height * 4`),
    /// returning `(width, height)`. Enhanced Playfield uses `640×400`; Classic uses `640×480`.
    pub fn render_into(&mut self, rgba_out: &mut Vec<u8>) -> (usize, usize) {
        let enh_play = self.enhanced_mode && self.mode == ScreenMode::Playfield;
        let (tw, th) = if enh_play {
            (ENHANCED_WIDTH, ENHANCED_HEIGHT)
        } else {
            (SCREEN_WIDTH, SCREEN_HEIGHT)
        };
        self.fb.resize(tw, th);
        let needed = tw * th * 4;
        if rgba_out.len() != needed {
            rgba_out.resize(needed, 0);
        }
        self.render(rgba_out);
        (tw, th)
    }

    /// Render the entire screen into `rgba_out`.
    pub fn render(&mut self, rgba_out: &mut [u8]) {
        let enh_play = self.enhanced_mode && self.mode == ScreenMode::Playfield;
        let (tw, th) = if enh_play {
            (ENHANCED_WIDTH, ENHANCED_HEIGHT)
        } else {
            (SCREEN_WIDTH, SCREEN_HEIGHT)
        };
        self.fb.resize(tw, th);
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
            ScreenMode::HeadToHeadSetup => self.render_h2h_setup(),
            ScreenMode::GuidedTour => self.render_tour_menu(),
            ScreenMode::SignIn => self.render_signin(),
            ScreenMode::Preferences => self.render_preferences(),
            ScreenMode::Playfield => self.render_playfield(),
        }

        // MainMenu help modal if opened from MainMenu `?`.
        if self.help_state.open && self.mode != ScreenMode::Playfield {
            self.render_help_modal();
        }
        if !enh_play {
            // Hover tooltip pill (`src/tooltip.c`).
            self.render_tooltip();

            // Software cursor matching original TIM2 look.
            self.draw_cursor();
        }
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
                    .map(|s| s.trim_start_matches('@').to_string())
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
        const HEADING_COLS: [u8; 4] = [14, 10, 2, 9];
        const UNDERLINE_COLS: [u8; 4] = [11, 3, 3, 9];
        const CREDIT_COLS: [u8; 4] = [15, 11, 3, 9];
        self.fb.palette = self.assets.game_palette.clone();
        if let Some(bmp) = self.assets.bitmaps.get("CREDITS.BMP") {
            if let Some(tile) = bmp.frames.first() {
                self.fb.draw_backdrop(tile, 0, 0, 639, 479, 0, 0);
            }
        } else {
            self.fb.clear(0);
        }
        self.fb.draw_bevel_box(60, 24, 520, 430, 9, 15, 0);
        self.fb.draw_text_shadow(&self.assets.title_font, "Credits", 272, 32, 14, 0);
        // Animated hands from `CREDITS.ANM` (`src/credits.c:animate_hands`).
        if let Some(anm) = self.assets.ui_anims.get("CREDITS.ANM") {
            if anm.count() > 0 {
                let f = ((self.tick_count / 3) as usize) % anm.count();
                self.fb.draw_anim(anm, &self.assets.bitmaps, f, 72, 180, 0, false);
                self.fb.draw_anim(anm, &self.assets.bitmaps, f, 512, 180, 2, false);
            }
        }
        let win_top = 66;
        let win_bot = 420;
        self.fb.set_clip(110, win_top, 530, win_bot);
        self.fb.fill_box(110, win_top, 420, win_bot - win_top, 9);
        let base_y = win_bot - (self.credits_scroll / 2);
        for (i, line) in self.assets.credits_lines.iter().enumerate() {
            let y = base_y + i as i32 * 18;
            if y > win_top - 18 && y < win_bot + 4 {
                let is_heading = line.starts_with('_') || line.starts_with('-');
                let clean = line.trim_start_matches('_').trim_start_matches('-');
                let mut shade = 0usize;
                let d_top = win_top + 20 - y;
                if d_top >= 0 {
                    shade = (d_top / 4) as usize;
                }
                let d_bot = y - (win_bot - 18);
                if d_bot >= 0 {
                    shade = shade.max((d_bot / 4) as usize);
                }
                shade = shade.min(3);
                let col = if is_heading {
                    HEADING_COLS[shade]
                } else {
                    CREDIT_COLS[shade]
                };
                self.fb.draw_text_wrapped(
                    &self.assets.sys_font,
                    clean,
                    118,
                    y,
                    404,
                    18,
                    col,
                    Some(0),
                    true,
                    false,
                );
                if is_heading {
                    let tw = self.assets.sys_font.measure_text(clean).min(380);
                    let lx = 320 - tw / 2;
                    self.fb.video_line(lx, y + 14, lx + tw, y + 14, UNDERLINE_COLS[shade]);
                }
            }
        }
        self.fb.reset_clip();
        self.fb.draw_text_wrapped(
            &self.assets.small_font,
            "Click or press ESC to return to menu",
            40,
            434,
            560,
            18,
            14,
            Some(0),
            true,
            true,
        );
    }

    fn render_playfield(&mut self) {
        self.fb.palette = self.assets.game_palette.clone();
        self.fb.clear(0);
        let (fl, ft, fr, fb_b) = self.field_rect();
        let enh_play = self.enhanced_mode;

        // Playfield background (`48..559 × 0..376` Classic, full `0..639 × 0..399` Enhanced).
        self.fb.set_clip(fl, ft, fr, fb_b);
        let bg_color = if (1..=15).contains(&self.world.player_color) {
            self.world.player_color
        } else {
            3
        };
        self.fb.fill_box(fl, ft, fr - fl + 1, fb_b - ft + 1, bg_color);
        let invalid_sel = self.selected.map(|id| self.world.check_overlap(id)).unwrap_or(false);
        render_world(
            &mut self.fb,
            &self.world,
            &self.assets.part_anims,
            &self.assets.bitmaps,
            self.origin_x - fl,
            self.origin_y - ft,
            if enh_play { None } else { self.selected },
            invalid_sel,
            self.show_hints,
        );
        // Message Computer (`136`) screen character overlay (`src/behavior/type136.c`).
        for &id in &self.world.static_ids {
            if let Some(p) = self.world.part(id) {
                if p.part_type == 136 && p.state != 0 && (p.flags2 & 0x2000) == 0 {
                    let ch = if p.span_a[0] == 0 {
                        'A'
                    } else {
                        p.span_a[0] as u8 as char
                    };
                    let s = ch.to_string();
                    let tx = p.pos.0 - self.origin_x + fl + 18;
                    let ty = p.pos.1 - self.origin_y + ft + 6;
                    self.fb.draw_text(&self.assets.title_font, &s, tx, ty, 15);
                }
            }
        }

        // Full-size click-to-place ghost when dragging/picking from parts bin in Enhanced Mode.
        if enh_play && !self.world.running {
            if let DragMode::FromBin(si) = self.drag {
                let in_field = self.mouse_x >= fl
                    && self.mouse_x <= fr
                    && self.mouse_y >= ft
                    && self.mouse_y <= fb_b;
                if in_field {
                    if let Some(slot) = self.world.bin_slots.get(si) {
                        let pt = slot.part_type;
                        if !matches!(pt, 8 | 10 | 76) {
                            let (pw, ph) = (
                                slot.size.0.max(slot.default_size.0).max(16),
                                slot.size.1.max(slot.default_size.1).max(16),
                            );
                            let flags3 = crate::sim::part_defs::part_desc(pt).flags3;
                            let (wx, wy) = self.world.snap_part_pos(
                                pt,
                                flags3,
                                self.mouse_x - fl + self.origin_x - pw / 2,
                                self.mouse_y - ft + self.origin_y - ph / 2,
                            );
                            let sx = wx - self.origin_x + fl;
                            let sy = wy - self.origin_y + ft;
                            let drawn = if let Some(anim) = self.assets.part_anims.get(&pt) {
                                if anim.count() > 0 {
                                    self.fb.draw_anim(
                                        anim,
                                        &self.assets.bitmaps,
                                        0,
                                        sx,
                                        sy,
                                        0,
                                        false,
                                    )
                                } else {
                                    false
                                }
                            } else {
                                false
                            };
                            if !drawn {
                                if let Some(icon) = self.assets.part_icon(pt) {
                                    self.fb.blit_bitmap(
                                        icon,
                                        self.mouse_x - icon.width as i32 / 2,
                                        self.mouse_y - icon.height as i32 / 2,
                                        0,
                                    );
                                }
                            }
                            self.fb.draw_rect_outline(sx - 1, sy - 1, pw + 2, ph + 2, 11);
                        }
                    }
                }
            }
        }

        if !enh_play {
        // Draw live rubberband preview line and highlight valid targets during Belt / Rope connection.
        let wx_cur = self.mouse_x - fl + self.origin_x;
        let wy_cur = self.mouse_y - ft + self.origin_y;
        match &self.drag {
            DragMode::ConnectBelt(_, first_opt) => {
                // Highlight all valid belt-capable target parts with a green outline.
                let first_hub = first_opt.and_then(|fid| self.world.part(fid)).map(|p| (p.pos.0 + p.hub.0, p.pos.1 + p.hub.1));
                for &id in self.world.static_ids.iter().chain(self.world.dynamic_ids.iter()) {
                    if Some(id) == *first_opt {
                        continue;
                    }
                    if crate::sim::belts_ropes::can_attach_belt(&self.world, id) {
                        if let Some(p) = self.world.part(id) {
                            let c = (p.pos.0 + p.hub.0, p.pos.1 + p.hub.1);
                            let in_range = first_hub.map(|fh| crate::sim::belts_ropes::belt_distance_ok(fh, c)).unwrap_or(true);
                            let color = if in_range { 10 } else { 14 };
                            let sx = p.pos.0 - self.origin_x + FIELD_LEFT;
                            let sy = p.pos.1 - self.origin_y + FIELD_TOP;
                            self.fb.draw_rect_outline(sx - 1, sy - 1, p.size.0.max(16) + 2, p.size.1.max(16) + 2, color);
                        }
                    }
                }
                if let (Some(fid), Some(c1)) = (first_opt, first_hub) {
                    let hovered = self.world.hit_test_filtered(wx_cur, wy_cur, 1).and_then(|hid| {
                        if hid == *fid || !crate::sim::belts_ropes::can_attach_belt(&self.world, hid) {
                            return None;
                        }
                        let hp = self.world.part(hid)?;
                        let c2 = (hp.pos.0 + hp.hub.0, hp.pos.1 + hp.hub.1);
                        if crate::sim::belts_ropes::belt_distance_ok(c1, c2) {
                            Some(c2)
                        } else {
                            None
                        }
                    });
                    let (end_x, end_y, color) = if let Some(c2) = hovered {
                        let sx = c2.0 - self.origin_x + FIELD_LEFT;
                        let sy = c2.1 - self.origin_y + FIELD_TOP;
                        self.fb.draw_rect_outline(sx - 4, sy - 4, 9, 9, 10);
                        (sx, sy, 10)
                    } else {
                        (self.mouse_x, self.mouse_y, 12)
                    };
                    self.fb.video_line(
                        c1.0 - self.origin_x + FIELD_LEFT,
                        c1.1 - self.origin_y + FIELD_TOP,
                        end_x,
                        end_y,
                        color,
                    );
                }
            }
            DragMode::ConnectRope {
                first,
                pulleys,
                ..
            } => {
                // Highlight all valid free rope anchor points (both ends of Teeter-Totters!).
                for &id in self.world.static_ids.iter().chain(self.world.dynamic_ids.iter()) {
                    let Some(p) = self.world.part(id) else { continue };
                    if (p.flags2 & 4) == 0 || (p.flags2 & 0x2000) != 0 || (p.flags3 & 0x4000) != 0 {
                        continue;
                    }
                    let is_bg = (p.flags3 & 0x1000) != 0;
                    if self.world.workshop_mode {
                        if self.world.pick_background != is_bg {
                            continue;
                        }
                    } else if is_bg {
                        continue;
                    }
                    if p.part_type == 7 {
                        if first.is_none() {
                            continue;
                        }
                        let (ax, ay) = crate::sim::belts_ropes::rope_anchor_world_pos(p, 0);
                        let sx = ax - self.origin_x + FIELD_LEFT;
                        let sy = ay - self.origin_y + FIELD_TOP;
                        if pulleys.last() == Some(&id) {
                            self.fb.draw_rect_outline(sx - 4, sy - 4, 9, 9, 14);
                        } else if !pulleys.contains(&id) && p.links[0].is_none() && p.links[1].is_none() {
                            self.fb.draw_rect_outline(sx - 3, sy - 3, 7, 7, 11);
                        }
                        continue;
                    }
                    if let Some((fid, _)) = first {
                        if id == *fid || crate::sim::belts_ropes::already_rope_connected(&self.world, *fid, id) {
                            continue;
                        }
                    }
                    let slots = if crate::sim::belts_ropes::is_two_anchor_part(p) { 2 } else { 1 };
                    for slot in 0..slots {
                        if p.ropes[slot].is_none() && p.links[slot].is_none() {
                            let (ax, ay) = crate::sim::belts_ropes::rope_anchor_world_pos(p, slot);
                            let sx = ax - self.origin_x + FIELD_LEFT;
                            let sy = ay - self.origin_y + FIELD_TOP;
                            self.fb.draw_rect_outline(sx - 3, sy - 3, 7, 7, 11);
                        }
                    }
                }

                // Draw already-routed chain segments (first -> pulleys[0] -> ... -> last_pulley).
                let mut chain_pts: Vec<(i32, i32)> = Vec::new();
                if let Some((fid, fslot)) = first {
                    if let Some(fp) = self.world.part(*fid) {
                        let fa = crate::sim::belts_ropes::rope_anchor_world_pos(fp, *fslot as usize);
                        chain_pts.push(fa);
                        let fsx = fa.0 - self.origin_x + FIELD_LEFT;
                        let fsy = fa.1 - self.origin_y + FIELD_TOP;
                        self.fb.draw_rect_outline(fsx - 4, fsy - 4, 9, 9, 14);
                    }
                    for &pid in pulleys {
                        if let Some(pp) = self.world.part(pid) {
                            chain_pts.push(crate::sim::belts_ropes::rope_anchor_world_pos(pp, 0));
                        }
                    }
                    for win in chain_pts.windows(2) {
                        self.fb.video_line(
                            win[0].0 - self.origin_x + FIELD_LEFT,
                            win[0].1 - self.origin_y + FIELD_TOP,
                            win[1].0 - self.origin_x + FIELD_LEFT,
                            win[1].1 - self.origin_y + FIELD_TOP,
                            14,
                        );
                    }
                }

                // Highlight exact hovered target anchor (snapped to left/right end on Teeter-Totters).
                let target_opt = self.world.hit_test_filtered(wx_cur, wy_cur, 4).and_then(|hid| {
                    let hp = self.world.part(hid)?;
                    if let Some((fid, _)) = first {
                        if hp.part_type == 7 {
                            if pulleys.last() == Some(&hid) {
                                return Some((crate::sim::belts_ropes::rope_anchor_world_pos(hp, 0), true));
                            }
                            if !pulleys.contains(&hid) && hid != *fid && hp.links[0].is_none() && hp.links[1].is_none() {
                                return Some((crate::sim::belts_ropes::rope_anchor_world_pos(hp, 0), false));
                            }
                            return None;
                        }
                        if hid == *fid || crate::sim::belts_ropes::already_rope_connected(&self.world, *fid, hid) {
                            return None;
                        }
                        let slot = crate::sim::belts_ropes::free_rope_slot_at(&self.world, hid, wx_cur, wy_cur)?;
                        Some((crate::sim::belts_ropes::rope_anchor_world_pos(hp, slot as usize), false))
                    } else if hp.part_type != 7 {
                        let slot = crate::sim::belts_ropes::free_rope_slot_at(&self.world, hid, wx_cur, wy_cur)?;
                        Some((crate::sim::belts_ropes::rope_anchor_world_pos(hp, slot as usize), false))
                    } else {
                        None
                    }
                });
                if let Some((pt, is_undo)) = target_opt {
                    let sx = pt.0 - self.origin_x + FIELD_LEFT;
                    let sy = pt.1 - self.origin_y + FIELD_TOP;
                    let col = if is_undo { 14 } else { 10 };
                    self.fb.draw_rect_outline(sx - 5, sy - 5, 11, 11, col);
                    self.fb.draw_rect_outline(sx - 3, sy - 3, 7, 7, col);
                }
                if let Some(&start) = chain_pts.last() {
                    let (end_x, end_y, color) = if let Some((pt, is_undo)) = target_opt {
                        (pt.0 - self.origin_x + FIELD_LEFT, pt.1 - self.origin_y + FIELD_TOP, if is_undo { 14 } else { 10 })
                    } else {
                        (self.mouse_x, self.mouse_y, 12)
                    };
                    self.fb.video_line(
                        start.0 - self.origin_x + FIELD_LEFT,
                        start.1 - self.origin_y + FIELD_TOP,
                        end_x,
                        end_y,
                        color,
                    );
                }
            }
            _ => {}
        }

        // Draw lock badges on puzzle-locked parts (`flags3 & 0x40`) while in Edit Mode.
        if self.is_editing_mode() && !self.world.running {
            for &id in self.world.static_ids.iter().chain(self.world.dynamic_ids.iter()) {
                if let Some(p) = self.world.part(id) {
                    if (p.flags3 & 0x0040) != 0 && (p.flags3 & 0x1000) == 0 && (p.flags2 & 0x2000) == 0 {
                        let bx = p.pos.0 + p.size.0.max(16) - 11 - self.origin_x + FIELD_LEFT;
                        let by = p.pos.1 - 1 - self.origin_y + FIELD_TOP;
                        self.fb.fill_rect_outlined(bx, by, 12, 12, 4, 14);
                        self.fb.draw_text(&self.assets.small_font, "L", bx + 3, by + 2, 14);
                    }
                }
            }
        }

        // Animated marching-ants selection border + edit handles around selected unlocked part (`src/handles.c`).
        if let Some(sel_id) = self.selected {
            if !self.world.running {
                if let Some(p) = self.world.part(sel_id).cloned() {
                    if (p.flags & 0x8000) == 0 {
                        let (bx, by, sw, sh) = crate::sim::belts_ropes::part_selection_bounds(&self.world, &p);
                        let sx = bx - self.origin_x + FIELD_LEFT;
                        let sy = by - self.origin_y + FIELD_TOP;
                        self.fb.draw_marching_border(sx, sy, sw, sh, self.tick_count as i32, 0);
                        self.draw_edit_handles(&p);
                    }
                }
            }
        }

        } // end if !enh_play (connector preview, lock badges, edit handles)

        // Draw hint markers when enabled.
        if self.show_hints {
            for (i, h) in self.world.hints.iter().enumerate() {
                let hx = h.x + fl - self.origin_x;
                let hy = h.y + ft - self.origin_y;
                self.fb.draw_bevel_box(hx, hy, 22, 22, 14, 15, 6);
                let label = format!("H{}", i + 1);
                self.fb.draw_text(&self.assets.small_font, &label, hx + 4, hy + 5, 0);
            }
        }
        self.fb.reset_clip();

        if !enh_play {
        // Left Control Panel (`CNTRLPNL.ITF`).
        self.fb.draw_bevel_box(0, 0, 48, 377, 7, 15, 8);
        if self.world.workshop_mode || self.test_snapshot.is_some() {
            let testing = self.test_snapshot.is_some();
            let panel_buttons: [(i32, i32, &str, u8); 8] = [
                (2, 34, "MENU", 4),
                (40, 46, "FILE", 9),
                (90, 46, "GRAV", if self.show_gravity { 10 } else { 8 }),
                (140, 46, "LOCK", 6),
                (190, 46, if testing { "EDIT" } else { "TEST" }, if testing { 12 } else { 2 }),
                (240, 46, "NEW", 8),
                (290, 46, "MUS", if self.music_box.open { 10 } else { 3 }),
                (340, 34, "PROF", 5),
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
        } else {
            let panel_buttons: [(i32, i32, &str, u8); 8] = [
                (2, 34, "MENU", 4),
                (40, 44, "LIST", 9),
                (88, 40, "RST", 6),
                (132, 40, "HINT", if self.show_hints { 10 } else { 8 }),
                (176, 40, "GRAV", if self.show_gravity { 10 } else { 8 }),
                (220, 40, "MUS", if self.music_box.open { 10 } else { 3 }),
                (264, 52, "PREV", 8),
                (320, 52, "NEXT", 8),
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

        // Inventory slots (5 visible at a time) using original `ICONS1..10.BMP` (`src/partbin.c:576-601`).
        self.fb.draw_bevel_box(565, 68, 70, 240, 0, 8, 15);
        self.fb.set_clip(566, 69, 634, 307);
        for row in 0..5 {
            let si = self.bin_scroll + row;
            if si >= self.world.bin_slots.len() {
                break;
            }
            let slot = &self.world.bin_slots[si];
            let sy = 72 + row as i32 * 47;
            self.fb.draw_bevel_box(568, sy, 64, 44, if self.world.pick_background { 1 } else { 8 }, 7, 0);
            if let Some(icon) = self.assets.part_icon(slot.part_type) {
                let ix = 568 + (64 - icon.width as i32) / 2;
                let iy = sy + (40 - icon.height as i32) / 2;
                self.fb.blit_bitmap(icon, ix, iy, 0);
            } else if let Some(anim) = self.assets.part_anims.get(&slot.part_type) {
                if anim.count() > 0 {
                    let b = anim.anim_bounds(0).unwrap_or((0, 0, 32, 32));
                    let ix = 568 + (64 - b.2.min(48)) / 2 - b.0;
                    let iy = sy + (38 - b.3.min(34)) / 2 - b.1;
                    self.fb.draw_anim(anim, &self.assets.bitmaps, 0, ix, iy, 0, false);
                }
            }
            if !self.world.workshop_mode {
                let cnt = format!("x{}", slot.count);
                self.fb.draw_text_shadow(&self.assets.small_font, &cnt, 610, sy + 30, 14, 0);
            }
        }
        self.fb.reset_clip();
        // Layer switch (`FG`/`BG`) & Background visibility toggle (`y = 312..336`).
        if self.world.workshop_mode {
            let (fg_bg_label, fg_bg_col) = if self.world.pick_background {
                ("BG", 10)
            } else {
                ("FG", 9)
            };
            self.fb.draw_bevel_box(564, 312, 34, 24, fg_bg_col, 15, 0);
            self.fb.draw_text_wrapped(&self.assets.small_font, fg_bg_label, 564, 316, 34, 16, 15, Some(0), true, true);
            let (vis_label, vis_col) = if self.world.show_background {
                ("ON", 2)
            } else {
                ("OFF", 4)
            };
            self.fb.draw_bevel_box(601, 312, 35, 24, vis_col, 15, 0);
            self.fb.draw_text_wrapped(&self.assets.small_font, vis_label, 601, 316, 35, 16, 15, Some(0), true, true);
        } else {
            let (vis_label, vis_col) = if self.world.show_background {
                ("BG: ON", 2)
            } else {
                ("BG: OFF", 4)
            };
            self.fb.draw_bevel_box(564, 312, 72, 24, vis_col, 15, 0);
            self.fb.draw_text_wrapped(&self.assets.small_font, vis_label, 564, 316, 72, 16, 15, Some(0), true, true);
        }
        self.fb.draw_bevel_box(564, 340, 34, 32, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.small_font, "UP", 564, 346, 34, 20, 15, Some(0), true, true);
        self.fb.draw_bevel_box(601, 340, 35, 32, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.small_font, "DN", 601, 346, 35, 20, 15, Some(0), true, true);

        // Drag ghost from parts bin.
        if let DragMode::FromBin(si) = self.drag {
            if let Some(slot) = self.world.bin_slots.get(si) {
                if let Some(icon) = self.assets.part_icon(slot.part_type) {
                    self.fb.blit_bitmap(
                        icon,
                        self.mouse_x - icon.width as i32 / 2,
                        self.mouse_y - icon.height as i32 / 2,
                        0,
                    );
                } else if let Some(anim) = self.assets.part_anims.get(&slot.part_type) {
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
        if self.h2h.active {
            let secs = (self.h2h.timer_ticks.max(0) + H2H_TICKS_PER_SEC - 1) / H2H_TICKS_PER_SEC;
            let timer_col = if secs <= 10 { 12 } else { 14 };
            let p1_col = if self.h2h.current_player == 0 { 14 } else { 7 };
            let p2_col = if self.h2h.current_player == 1 { 11 } else { 7 };
            let p1_txt = format!(
                "{}{}: {}",
                if self.h2h.current_player == 0 { "> " } else { "  " },
                self.h2h.name_a,
                self.h2h.score_a
            );
            let p2_txt = format!(
                "{}{}: {}",
                if self.h2h.current_player == 1 { "> " } else { "  " },
                self.h2h.name_b,
                self.h2h.score_b
            );
            self.fb.draw_text_shadow(&self.assets.sys_font, &p1_txt, 22, 392, p1_col, 0);
            self.fb.draw_text_shadow(&self.assets.sys_font, &p2_txt, 180, 392, p2_col, 0);
            let clk = format!("R{}  {:02}:{:02}", self.h2h.round_index, secs / 60, secs % 60);
            self.fb.draw_text_shadow(&self.assets.sys_font, &clk, 355, 392, timer_col, 0);
            self.fb.draw_bevel_box(512, 392, 106, 26, 6, 14, 0);
            self.fb.draw_text_wrapped(&self.assets.small_font, "END TURN", 512, 398, 106, 14, 15, Some(0), true, true);
            let quota = format!(
                "New: {}/1  Edit: {}/1  |  {}",
                if self.h2h.drag_a.is_some() { 1 } else { 0 },
                if self.h2h.drag_b.is_some() { 1 } else { 0 },
                self.world.goal_text
            );
            self.fb.draw_text_wrapped(&self.assets.sys_font, &quota, 22, 422, 596, 42, 15, Some(0), false, false);
        } else {
            let header = if self.test_snapshot.is_some() {
                format!("TEST MODE: {} (click EDIT to return)", self.world.name)
            } else if self.world.workshop_mode {
                format!("EDIT: {}  [FILE: Save/Load | TEST: Playtest]", self.world.name)
            } else {
                let solved_tag = if self.solved[self.current_puzzle] { " [SOLVED]" } else { "" };
                format!("#{}: {}{}", self.current_puzzle + 1, self.world.name, solved_tag)
            };
            self.fb.draw_text_shadow(&self.assets.sys_font, &header, 22, 393, 14, 0);

            let body = if self.show_hints && !self.world.hints.is_empty() {
                format!("HINT: {}", self.world.hints[0].text)
            } else if !self.status_message.is_empty()
                && (self.world.workshop_mode
                    || matches!(self.drag, DragMode::ConnectBelt(..) | DragMode::ConnectRope { .. }))
            {
                self.status_message.clone()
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
        }
        } // end if !enh_play (sidebars & bottom goal bar)

        // Environment dialog overlay (`src/gravity.c:98-105`).
        if self.show_gravity {
            let editable = self.world.workshop_mode;
            self.fb.draw_bevel_box(175, 95, 290, 220, 7, 15, 0);
            self.fb.draw_bevel_box(181, 101, 278, 208, 9, 11, 0);
            self.fb.draw_text_wrapped(&self.assets.title_font, "Environment", 185, 106, 270, 22, 14, Some(0), true, true);
            if !editable {
                self.fb.draw_text_wrapped(&self.assets.small_font, "(Gravity & Air locked in Puzzle Mode)", 185, 130, 270, 14, 14, Some(0), true, true);
            } else {
                self.fb.draw_text_wrapped(&self.assets.small_font, "Workshop: adjust Gravity, Air & Color", 185, 130, 270, 14, 10, Some(0), true, true);
            }

            // Gravity row (`0..=512`).
            self.fb.draw_text_shadow(&self.assets.small_font, "Grav:", 190, 156, if editable { 15 } else { 7 }, 0);
            self.fb.draw_bevel_box(245, 152, 89, 20, 0, 8, 15);
            let gw = ((self.world.gravity.clamp(0, 512) * 85) / 512).max(0);
            if gw > 0 {
                self.fb.fill_box(247, 154, gw, 16, if editable { 10 } else { 8 });
            }
            let gval = format!("{}", self.world.gravity);
            self.fb.draw_text_wrapped(&self.assets.small_font, &gval, 245, 156, 89, 12, 15, Some(0), true, true);
            self.fb.draw_bevel_box(340, 149, 32, 26, if editable { 8 } else { 0 }, 15, 0);
            self.fb.draw_text_wrapped(&self.assets.sys_font, "-", 340, 153, 32, 18, if editable { 15 } else { 7 }, Some(0), true, true);
            self.fb.draw_bevel_box(380, 149, 32, 26, if editable { 8 } else { 0 }, 15, 0);
            self.fb.draw_text_wrapped(&self.assets.sys_font, "+", 380, 153, 32, 18, if editable { 15 } else { 7 }, Some(0), true, true);

            // Air density row (`0..=128`).
            self.fb.draw_text_shadow(&self.assets.small_font, "Air:", 190, 196, if editable { 15 } else { 7 }, 0);
            self.fb.draw_bevel_box(245, 192, 89, 20, 0, 8, 15);
            let aw = ((self.world.air_density.clamp(0, 128) * 85) / 128).max(0);
            if aw > 0 {
                self.fb.fill_box(247, 194, aw, 16, if editable { 11 } else { 8 });
            }
            let aval = format!("{}", self.world.air_density);
            self.fb.draw_text_wrapped(&self.assets.small_font, &aval, 245, 196, 89, 12, 15, Some(0), true, true);
            self.fb.draw_bevel_box(340, 189, 32, 26, if editable { 8 } else { 0 }, 15, 0);
            self.fb.draw_text_wrapped(&self.assets.sys_font, "-", 340, 193, 32, 18, if editable { 15 } else { 7 }, Some(0), true, true);
            self.fb.draw_bevel_box(380, 189, 32, 26, if editable { 8 } else { 0 }, 15, 0);
            self.fb.draw_text_wrapped(&self.assets.sys_font, "+", 380, 193, 32, 18, if editable { 15 } else { 7 }, Some(0), true, true);

            // Background Color row (`1..=15`, always editable).
            self.fb.draw_text_shadow(&self.assets.small_font, "Color:", 190, 236, 15, 0);
            let swatch = if (1..=15).contains(&self.world.player_color) { self.world.player_color } else { 3 };
            self.fb.draw_bevel_box(245, 232, 89, 20, swatch, 15, 0);
            let cval = format!("#{}", swatch);
            self.fb.draw_text_wrapped(&self.assets.small_font, &cval, 245, 236, 89, 12, 15, Some(0), true, true);
            self.fb.draw_bevel_box(340, 229, 32, 26, 8, 15, 0);
            self.fb.draw_text_wrapped(&self.assets.sys_font, "-", 340, 233, 32, 18, 15, Some(0), true, true);
            self.fb.draw_bevel_box(380, 229, 32, 26, 8, 15, 0);
            self.fb.draw_text_wrapped(&self.assets.sys_font, "+", 380, 233, 32, 18, 15, Some(0), true, true);

            self.fb.draw_bevel_box(270, 274, 100, 26, 2, 10, 0);
            self.fb.draw_text_wrapped(&self.assets.sys_font, "CLOSE", 270, 279, 100, 16, 15, Some(0), true, true);
        }

        // Part Info modal overlay (`INFO.RES`).
        if let Some(pt) = self.info_part {
            self.render_part_info_modal(pt);
        }

        // Program Part modal overlay (`PROGPART.RES`).
        if let Some(pid) = self.prog_part {
            self.render_prog_part_modal(pid);
        }

        // Edit Mode modals (`dosreq.c`, `solve.c`, `hintbox.c`).
        self.render_edit_modal();

        // Music & Sound Box modal (`musicbox.c`).
        self.render_music_box();

        // Context-Sensitive Help modal (`help.c`).
        if self.help_state.open {
            self.render_help_modal();
        }

        // Head-to-Head round / match victory modal.
        if self.h2h.active && self.h2h.round_modal.is_some() {
            self.render_h2h_modal();
        }

        // Professor Tim Guided Tour / Walk-Through overlay.
        if self.tour.is_some() {
            self.render_tour_overlay();
        }

        // Bin Solved Trophy modal (`src/binsolve.c`).
        if self.bin_solved_modal.is_some() {
            self.render_bin_solved_modal();
        }

        // Puzzle Title Splash banner (`src/puzzdisp.c`).
        if self.puzzle_splash_ticks > 0 {
            self.render_puzzle_splash();
        }

        // Individual Hint Marker Popup (`src/hintbox.c:show_hint_box`).
        if let Some(hi) = self.active_hint_popup {
            if let Some(h) = self.world.hints.get(hi).cloned() {
                self.fb.draw_bevel_box(160, 120, 320, 118, 7, 15, 0);
                self.fb.draw_bevel_box(166, 126, 308, 106, 14, 15, 6);
                let hdr = format!("Hint #{}", hi + 1);
                self.fb.draw_text_shadow(&self.assets.title_font, &hdr, 178, 134, 0, 15);
                self.fb.draw_text_wrapped(&self.assets.sys_font, &h.text, 178, 160, 284, 48, 0, None, false, false);
                self.fb.draw_text_wrapped(&self.assets.small_font, "Click anywhere to close", 178, 212, 284, 14, 8, None, true, true);
            }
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

    fn draw_edit_handles(&mut self, p: &crate::sim::Part) {
        let (bx, by, w, h) = crate::sim::belts_ropes::part_selection_bounds(&self.world, p);
        let x1 = bx - self.origin_x + FIELD_LEFT;
        let y1 = by - self.origin_y + FIELD_TOP;
        let x2 = x1 + w;
        let y2 = y1 + h;
        let xm = x1 + (w - 36) / 2;
        let ym = y1 + (h - 36) / 2;
        let can_h = (p.flags2 & 0x80) != 0;
        let can_v = (p.flags2 & 0x100) != 0;
        let can_flip = (p.flags & 0x600) != 0;
        let can_prog = (p.flags3 & 0x400) != 0;
        let is_bg = (p.flags3 & 0x1000) != 0;
        let is_editing = self.is_editing_mode();
        let (trash_x, trash_y) = ((x1 - 36).max(FIELD_LEFT), (y1 - 36).max(FIELD_TOP));
        let handles_anm = self.assets.ui_anims.get("HANDLES.ANM");

        let mut draw_tag = |tag: i32, hx: i32, hy: i32, fallback: &str, color: u8| {
            if let Some(anm) = handles_anm {
                let start = anm.anim_start(tag).max(0) as usize;
                if start < anm.count() {
                    self.fb.draw_anim(anm, &self.assets.bitmaps, start, hx, hy, 0, false);
                    return;
                }
            }
            self.fb.draw_bevel_box(hx + 6, hy + 6, 24, 24, color, 15, 0);
            self.fb.draw_text_wrapped(&self.assets.small_font, fallback, hx + 6, hy + 10, 24, 16, 15, Some(0), true, true);
        };

        // Top-left: Trash (`2`).
        draw_tag(2, trash_x, trash_y, "X", 4);
        if is_bg {
            // Scenery Z-order handles: Bring Forward (`26`, top-right), Send Backward (`27`, bottom-right).
            draw_tag(26, x2, y1 - 36, "F+", 10);
            draw_tag(27, x2, y2, "B-", 6);
            if !can_v {
                draw_tag(18, xm, y2, "?", 9);
            }
        } else {
            // Bottom-right: `?` Info (`18`).
            draw_tag(18, x2, y2, "?", 9);
            if is_editing {
                // Lock/Unlock toggle (`13` locked, `14` unlocked) at top-right.
                let is_locked = (p.flags3 & 0x0040) != 0;
                draw_tag(
                    if is_locked { 13 } else { 14 },
                    x2,
                    y1 - 36,
                    if is_locked { "LK" } else { "UL" },
                    if is_locked { 4 } else { 2 },
                );
                // Goal Editor handle (`21`).
                let (gx, gy) = if can_v { (x2, ym) } else { (xm, y1 - 36) };
                draw_tag(21, gx, gy, "G", 6);
            }
        }
        if can_h {
            // Left (`25`) & Right (`24`) horizontal resize.
            draw_tag(25, x1 - 36, ym, "<", 2);
            draw_tag(24, x2, ym, ">", 2);
        }
        if can_v {
            // Top (`23`) & Bottom (`22`) vertical resize.
            draw_tag(23, xm, y1 - 36, "^", 2);
            draw_tag(22, xm, y2, "v", 2);
        }
        if can_flip {
            // Bottom-left: Flip/Rotate (`20`).
            draw_tag(20, x1 - 36, y2, "F", 6);
        }
        if can_prog {
            let (px, py) = if can_h { (x1 - 36, y2) } else { (x2, ym) };
            draw_tag(16, px, py, "P", 5);
        }
    }

    fn render_part_info_modal(&mut self, part_type: u16) {
        self.fb.draw_bevel_box(140, 80, 360, 252, 7, 15, 0);
        self.fb.draw_bevel_box(146, 86, 348, 240, 9, 11, 0);
        let (title, desc) = self
            .assets
            .part_info
            .get(part_type as usize)
            .cloned()
            .unwrap_or_else(|| (self.assets.part_name(part_type), String::new()));
        self.fb.draw_text_wrapped(&self.assets.title_font, &title, 156, 94, 328, 24, 14, Some(0), true, true);
        // Live animated part preview (`src/info.c:draw_info_preview`).
        self.fb.draw_bevel_box(156, 124, 62, 62, 0, 8, 15);
        self.fb.set_clip(158, 126, 215, 183);
        let mut drew_anim = false;
        if let Some(anim) = self.assets.part_anims.get(&part_type) {
            if anim.count() > 0 {
                let f = ((self.tick_count / 4) as usize) % anim.count();
                let (bx, by, bw, bh) = anim.anim_bounds(f).unwrap_or((0, 0, 32, 32));
                let dx = 156 + (62 - bw) / 2 - bx;
                let dy = 124 + (62 - bh) / 2 - by;
                self.fb.draw_anim(anim, &self.assets.bitmaps, f, dx, dy, 0, false);
                drew_anim = true;
            }
        }
        if !drew_anim {
            if let Some(icon) = self.assets.part_icon(part_type) {
                let dx = 156 + (62 - icon.width as i32) / 2;
                let dy = 124 + (62 - icon.height as i32) / 2;
                self.fb.blit_bitmap(icon, dx, dy, 0);
            }
        }
        self.fb.reset_clip();
        self.fb.draw_text_wrapped(&self.assets.sys_font, &desc, 226, 124, 258, 156, 15, Some(0), false, false);
        self.fb.draw_bevel_box(270, 292, 100, 28, 2, 10, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "CLOSE", 270, 298, 100, 18, 15, Some(0), true, true);
    }

    fn handle_prog_click(&mut self, pid: PartId, x: i32, y: i32) -> bool {
        if x < 170 || x > 470 || y < 100 || y > 310 {
            self.prog_part = None;
            return true;
        }
        // Close / OK button.
        if y >= 270 && y <= 300 && x >= 270 && x <= 370 {
            self.prog_part = None;
            return true;
        }
        let Some(ptype) = self.world.part(pid).map(|p| p.part_type) else {
            self.prog_part = None;
            return true;
        };
        if ptype == 127 {
            // 44-color palette grid (`src/progpart.c:choice_colors`).
            if x >= 196 && x < 196 + 11 * 22 && y >= 150 && y < 150 + 4 * 24 {
                let col = (x - 196) / 22;
                let row = (y - 150) / 24;
                let idx = (row * 11 + col) as usize;
                if let Some(&c) = CHOICE_COLORS.get(idx) {
                    if let Some(p) = self.world.part_mut(pid) {
                        p.span_a[0] = c as i32;
                    }
                    self.sound_queue.push(SoundEvent::PlaySfx(3611));
                }
            }
            return true;
        }
        if ptype == 27 {
            // Super Phazer shot count (`span_a[0]`).
            if y >= 172 && y <= 202 {
                if let Some(p) = self.world.part_mut(pid) {
                    if x >= 352 && x <= 388 {
                        p.span_a[0] = (p.span_a[0] - 1).max(0);
                        p.span_b[0] = p.span_a[0];
                    } else if x >= 398 && x <= 434 {
                        p.span_a[0] = (p.span_a[0] + 1).min(99);
                        p.span_b[0] = p.span_a[0];
                    }
                }
            }
            return true;
        }
        if ptype == 136 {
            // Message Computer character (`span_a[0]`).
            const CHARS: &[u8] = b"@!?$#*&+-=/\"',.: 0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
            if y >= 172 && y <= 202 {
                if let Some(p) = self.world.part_mut(pid) {
                    let cur = CHARS.iter().position(|&c| c as i32 == p.span_a[0]).unwrap_or(0);
                    if x >= 352 && x <= 388 {
                        p.span_a[0] = CHARS[(cur + CHARS.len() - 1) % CHARS.len()] as i32;
                    } else if x >= 398 && x <= 434 {
                        p.span_a[0] = CHARS[(cur + 1) % CHARS.len()] as i32;
                    }
                }
            }
            return true;
        }
        if ptype == 87 {
            // Programmable Ball material properties (`mass`, `bounce`, `density`, `friction`).
            if y >= 148 && y <= 252 {
                let row = (y - 148) / 26;
                let dir = if x >= 352 && x <= 388 {
                    -1
                } else if x >= 398 && x <= 434 {
                    1
                } else {
                    0
                };
                if dir != 0 {
                    if let Some(p) = self.world.part_mut(pid) {
                        match row {
                            0 => p.mass = (p.mass + dir * 20).clamp(1, 2000),
                            1 => if let Some(m) = &mut p.material { m.bounce = (m.bounce + dir * 32).clamp(0, 320); },
                            2 => if let Some(m) = &mut p.material { m.density = (m.density + dir * 250).clamp(1, 11000); },
                            _ => if let Some(m) = &mut p.material { m.friction = (m.friction + dir * 16).clamp(0, 128); },
                        }
                    }
                    self.world.reset_part(pid, &self.assets.part_anims);
                }
            }
            return true;
        }
        // Standard `PROGPART.RES` frame choice cycling.
        if let Some(choices) = self.assets.prog_choices.get(&ptype) {
            if !choices.is_empty() && y >= 170 && y <= 210 {
                let cur_frame = self.world.part(pid).map(|p| p.saved_frame).unwrap_or(0);
                let frames: Vec<i32> = choices
                    .iter()
                    .map(|c| self.world.anim_start(ptype, c.frame_tag))
                    .collect();
                let idx = frames.iter().position(|&f| f == cur_frame).unwrap_or(0);
                let next = if x < 320 {
                    (idx + choices.len() - 1) % choices.len()
                } else {
                    (idx + 1) % choices.len()
                };
                if let Some(p) = self.world.part_mut(pid) {
                    p.frame = frames[next];
                    p.saved_frame = frames[next];
                }
                self.world.reset_part(pid, &self.assets.part_anims);
            }
        }
        true
    }

    fn render_prog_part_modal(&mut self, pid: PartId) {
        let Some(p) = self.world.part(pid).cloned() else { return };
        self.fb.draw_bevel_box(170, 100, 300, 210, 7, 15, 0);
        self.fb.draw_bevel_box(176, 106, 288, 198, 9, 11, 0);
        let title = format!("Program: {}", self.assets.part_name(p.part_type));
        self.fb.draw_text_wrapped(&self.assets.title_font, &title, 182, 114, 276, 22, 14, Some(0), true, true);
        if p.part_type == 127 {
            let cur = if p.span_a[0] == 0 { 5u8 } else { p.span_a[0] as u8 };
            for (i, &c) in CHOICE_COLORS.iter().enumerate() {
                let col = (i % 11) as i32;
                let row = (i / 11) as i32;
                let sx = 196 + col * 22;
                let sy = 150 + row * 24;
                let hi = if c == cur { 14 } else { 15 };
                self.fb.draw_bevel_box(sx, sy, 20, 20, c, hi, 0);
                if c == cur {
                    self.fb.draw_rect_outline(sx - 1, sy - 1, 22, 22, 14);
                }
            }
        } else if p.part_type == 27 {
            let txt = format!("Shots: {}", p.span_a[0]);
            self.fb.draw_bevel_box(196, 172, 148, 30, 0, 8, 15);
            self.fb.draw_text_wrapped(&self.assets.sys_font, &txt, 196, 178, 148, 18, 15, Some(0), true, true);
            self.fb.draw_bevel_box(352, 172, 36, 30, 8, 15, 0);
            self.fb.draw_text_wrapped(&self.assets.sys_font, "-", 352, 178, 36, 18, 15, Some(0), true, true);
            self.fb.draw_bevel_box(398, 172, 36, 30, 8, 15, 0);
            self.fb.draw_text_wrapped(&self.assets.sys_font, "+", 398, 178, 36, 18, 15, Some(0), true, true);
        } else if p.part_type == 136 {
            let ch = (p.span_a[0] as u8 as char).to_string();
            let txt = format!("Letter: '{}'", ch);
            self.fb.draw_bevel_box(196, 172, 148, 30, 0, 8, 15);
            self.fb.draw_text_wrapped(&self.assets.sys_font, &txt, 196, 178, 148, 18, 15, Some(0), true, true);
            self.fb.draw_bevel_box(352, 172, 36, 30, 8, 15, 0);
            self.fb.draw_text_wrapped(&self.assets.sys_font, "-", 352, 178, 36, 18, 15, Some(0), true, true);
            self.fb.draw_bevel_box(398, 172, 36, 30, 8, 15, 0);
            self.fb.draw_text_wrapped(&self.assets.sys_font, "+", 398, 178, 36, 18, 15, Some(0), true, true);
        } else if p.part_type == 87 {
            let m = p.material.unwrap_or_default();
            let rows = [
                format!("Mass: {}", p.mass),
                format!("Bounce: {}", m.bounce),
                format!("Density: {}", m.density),
                format!("Friction: {}", m.friction),
            ];
            for (i, r) in rows.iter().enumerate() {
                let ry = 148 + i as i32 * 26;
                self.fb.draw_bevel_box(196, ry, 148, 22, 0, 8, 15);
                self.fb.draw_text_wrapped(&self.assets.small_font, r, 196, ry + 5, 148, 14, 15, Some(0), true, true);
                self.fb.draw_bevel_box(352, ry, 36, 22, 8, 15, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "-", 352, ry + 5, 36, 14, 15, Some(0), true, true);
                self.fb.draw_bevel_box(398, ry, 36, 22, 8, 15, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "+", 398, ry + 5, 36, 14, 15, Some(0), true, true);
            }
        } else if let Some(choices) = self.assets.prog_choices.get(&p.part_type) {
            let cur_label = choices
                .iter()
                .find(|c| self.world.anim_start(p.part_type, c.frame_tag) == p.saved_frame)
                .map(|c| c.label.clone())
                .unwrap_or_else(|| format!("Frame {}", p.saved_frame));
            let txt = format!("<  {}  >", cur_label);
            self.fb.draw_bevel_box(196, 174, 248, 32, 8, 15, 0);
            self.fb.draw_text_wrapped(&self.assets.sys_font, &txt, 196, 180, 248, 20, 15, Some(0), true, true);
        }
        self.fb.draw_bevel_box(270, 270, 100, 26, 2, 10, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "DONE", 270, 274, 100, 18, 15, Some(0), true, true);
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
