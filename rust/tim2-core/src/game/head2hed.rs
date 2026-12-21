use super::engine::{ScreenMode, Tim2Engine, BIN_STARTS};
use crate::gfx::framebuffer::SoundEvent;
use crate::sim::part::PartId;

pub const H2H_TICKS_PER_SEC: i32 = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum H2hRoundModal {
    RoundWon { winner: u8 },
    MatchWon { winner: u8 },
}

#[derive(Clone, Debug)]
pub struct HeadToHeadState {
    pub active: bool,
    pub name_a: String,
    pub name_b: String,
    pub match_length: u8,
    pub time_a_secs: u16,
    pub time_b_secs: u16,
    /// `0` = none, `1` = Player A name, `2` = Player B name.
    pub editing_name: u8,
    pub current_player: u8,
    pub score_a: u8,
    pub score_b: u8,
    pub round_index: u8,
    pub timer_ticks: i32,
    pub drag_a: Option<PartId>,
    pub drag_b: Option<PartId>,
    pub turn_banner_ticks: u32,
    pub last_hh_index: usize,
    pub round_modal: Option<H2hRoundModal>,
    rng: u32,
}

impl Default for HeadToHeadState {
    fn default() -> Self {
        Self {
            active: false,
            name_a: "Player 1".into(),
            name_b: "Player 2".into(),
            match_length: 3,
            time_a_secs: 45,
            time_b_secs: 45,
            editing_name: 0,
            current_player: 0,
            score_a: 0,
            score_b: 0,
            round_index: 1,
            timer_ticks: 45 * H2H_TICKS_PER_SEC,
            drag_a: None,
            drag_b: None,
            turn_banner_ticks: 0,
            last_hh_index: 0,
            round_modal: None,
            rng: 0x5A3C_9E17,
        }
    }
}

impl HeadToHeadState {
    pub fn majority(&self) -> u8 {
        self.match_length / 2 + 1
    }

    pub fn active_name(&self) -> &str {
        if self.current_player == 0 {
            &self.name_a
        } else {
            &self.name_b
        }
    }

    pub fn active_time_secs(&self) -> u16 {
        if self.current_player == 0 {
            self.time_a_secs
        } else {
            self.time_b_secs
        }
    }

    pub fn can_pick_from_bin(&self) -> bool {
        !self.active || self.drag_a.is_none()
    }

    pub fn can_edit_part(&self, id: PartId) -> bool {
        !self.active
            || self.drag_b.is_none()
            || self.drag_b == Some(id)
            || self.drag_a == Some(id)
    }

    pub fn record_bin_pick(&mut self, id: PartId) {
        if self.active && self.drag_a.is_none() {
            self.drag_a = Some(id);
        }
    }

    pub fn record_edit_part(&mut self, id: PartId) {
        if self.active && self.drag_b.is_none() && self.drag_a != Some(id) {
            self.drag_b = Some(id);
        }
    }

    pub fn reset_turn_timer(&mut self) {
        self.timer_ticks = (self.active_time_secs() as i32) * H2H_TICKS_PER_SEC;
        self.drag_a = None;
        self.drag_b = None;
    }

    pub fn switch_turn(&mut self) {
        self.current_player = 1 - self.current_player;
        self.reset_turn_timer();
        self.turn_banner_ticks = 36;
    }

    pub fn next_hh_puzzle_index(&mut self) -> usize {
        let start = BIN_STARTS[5];
        let count = BIN_STARTS[6] - start;
        if count <= 1 {
            return start;
        }
        let mut pick = self.last_hh_index;
        for _ in 0..8 {
            self.rng = self.rng.wrapping_mul(1103515245).wrapping_add(12345);
            let cand = ((self.rng >> 16) as usize) % count;
            if cand != self.last_hh_index {
                pick = cand;
                break;
            }
        }
        self.last_hh_index = pick;
        start + pick
    }

    pub fn on_round_won(&mut self) -> H2hRoundModal {
        let winner = self.current_player;
        if winner == 0 {
            self.score_a = self.score_a.saturating_add(1);
        } else {
            self.score_b = self.score_b.saturating_add(1);
        }
        let maj = self.majority();
        let modal = if self.score_a >= maj
            || self.score_b >= maj
            || self.score_a + self.score_b >= self.match_length
        {
            H2hRoundModal::MatchWon {
                winner: if self.score_b > self.score_a { 1 } else { 0 },
            }
        } else {
            H2hRoundModal::RoundWon { winner }
        };
        self.round_modal = Some(modal);
        modal
    }
}

impl Tim2Engine {
    pub fn open_h2h_setup(&mut self) {
        self.h2h.editing_name = 0;
        self.h2h.round_modal = None;
        self.mode = ScreenMode::HeadToHeadSetup;
        self.fb.palette = self.assets.game_palette.clone();
    }

    pub fn start_h2h_match(&mut self) {
        if self.h2h.name_a.trim().is_empty() {
            self.h2h.name_a = "Player 1".into();
        }
        if self.h2h.name_b.trim().is_empty() {
            self.h2h.name_b = "Player 2".into();
        }
        self.h2h.active = true;
        self.h2h.editing_name = 0;
        self.h2h.current_player = 0;
        self.h2h.score_a = 0;
        self.h2h.score_b = 0;
        self.h2h.round_index = 1;
        self.h2h.round_modal = None;
        self.h2h.reset_turn_timer();
        self.h2h.turn_banner_ticks = 40;
        let idx = self.h2h.next_hh_puzzle_index();
        let _ = self.load_puzzle(idx, true);
        self.status_message = format!("Head-to-Head Round 1 — {}'s Turn!", self.h2h.active_name());
        self.sound_queue.push(SoundEvent::PlaySfx(3611));
    }

    pub fn h2h_end_turn(&mut self) {
        if !self.h2h.active || self.world.running || self.h2h.round_modal.is_some() {
            return;
        }
        // Remove any overlapping newly-picked part before switching (`src/tools.c:845-865`).
        if let Some(new_id) = self.h2h.drag_a {
            if self.world.check_overlap(new_id) {
                self.world.return_part_to_bin(new_id);
            }
        }
        self.selected = None;
        self.h2h.switch_turn();
        self.sound_queue.push(SoundEvent::PlaySfx(3611));
        self.status_message = format!("{}'s Turn! (1 new part + 1 edit)", self.h2h.active_name());
    }

    pub fn h2h_next_round(&mut self) {
        self.h2h.round_modal = None;
        self.h2h.round_index = self.h2h.round_index.saturating_add(1);
        self.h2h.reset_turn_timer();
        self.h2h.turn_banner_ticks = 40;
        let idx = self.h2h.next_hh_puzzle_index();
        let _ = self.load_puzzle(idx, true);
        self.show_solved_banner = false;
        self.status_message = format!(
            "Round {} — {}'s Turn!",
            self.h2h.round_index,
            self.h2h.active_name()
        );
    }

    pub fn handle_h2h_setup_click(&mut self, x: i32, y: i32) {
        // Player 1 Name box (`y = 114..142`).
        if (114..=142).contains(&y) && (220..=450).contains(&x) {
            self.h2h.editing_name = 1;
            return;
        }
        // Player 2 Name box (`y = 154..182`).
        if (154..=182).contains(&y) && (220..=450).contains(&x) {
            self.h2h.editing_name = 2;
            return;
        }
        self.h2h.editing_name = 0;

        // Match length (odd `1, 3, 5, 7, 9`, `y = 204..234`).
        if (204..=234).contains(&y) {
            if (340..=378).contains(&x) {
                self.h2h.match_length = self.h2h.match_length.saturating_sub(2).max(1);
                self.sound_queue.push(SoundEvent::PlaySfx(3611));
            } else if (390..=428).contains(&x) {
                self.h2h.match_length = (self.h2h.match_length + 2).min(9);
                self.sound_queue.push(SoundEvent::PlaySfx(3611));
            }
            return;
        }
        // Player 1 Turn Time (`10..=90`s step 5, `y = 248..278`).
        if (248..=278).contains(&y) {
            if (340..=378).contains(&x) {
                self.h2h.time_a_secs = self.h2h.time_a_secs.saturating_sub(5).max(10);
                self.sound_queue.push(SoundEvent::PlaySfx(3611));
            } else if (390..=428).contains(&x) {
                self.h2h.time_a_secs = (self.h2h.time_a_secs + 5).min(90);
                self.sound_queue.push(SoundEvent::PlaySfx(3611));
            }
            return;
        }
        // Player 2 Turn Time (`10..=90`s step 5, `y = 290..320`).
        if (290..=320).contains(&y) {
            if (340..=378).contains(&x) {
                self.h2h.time_b_secs = self.h2h.time_b_secs.saturating_sub(5).max(10);
                self.sound_queue.push(SoundEvent::PlaySfx(3611));
            } else if (390..=428).contains(&x) {
                self.h2h.time_b_secs = (self.h2h.time_b_secs + 5).min(90);
                self.sound_queue.push(SoundEvent::PlaySfx(3611));
            }
            return;
        }
        // Buttons (`y = 352..388`).
        if (352..=388).contains(&y) {
            if (170..=310).contains(&x) {
                self.start_h2h_match();
            } else if (330..=470).contains(&x) {
                self.h2h.active = false;
                self.mode = ScreenMode::MainMenu;
                self.fb.palette = self.assets.game_palette.clone();
            }
        }
    }

    pub fn render_h2h_setup(&mut self) {
        self.fb.palette = self.assets.game_palette.clone();
        if let Some(bmp) = self.assets.bitmaps.get("MAINBUTN.BMP") {
            if let Some(tile) = bmp.frames.get(4).or_else(|| bmp.frames.first()) {
                self.fb.draw_backdrop(tile, 0, 0, 639, 479, -16, -23);
            }
        } else {
            self.fb.clear(1);
        }

        self.fb.draw_bevel_box(116, 48, 408, 368, 7, 15, 0);
        self.fb.draw_bevel_box(124, 56, 392, 352, 9, 11, 0);
        self.fb.draw_text_wrapped(
            &self.assets.title_font,
            "Head-to-Head Setup",
            130, 68, 380, 26, 14, Some(0), true, true,
        );

        // Player 1 Name.
        self.fb.draw_text_shadow(&self.assets.sys_font, "Player 1:", 138, 121, 14, 0);
        let a_txt = if self.h2h.editing_name == 1 {
            format!("{}_", self.h2h.name_a)
        } else {
            self.h2h.name_a.clone()
        };
        self.fb.draw_bevel_box(220, 114, 230, 28, 0, if self.h2h.editing_name == 1 { 14 } else { 8 }, 15);
        self.fb.draw_text(&self.assets.sys_font, &a_txt, 228, 121, 15);

        // Player 2 Name.
        self.fb.draw_text_shadow(&self.assets.sys_font, "Player 2:", 138, 161, 11, 0);
        let b_txt = if self.h2h.editing_name == 2 {
            format!("{}_", self.h2h.name_b)
        } else {
            self.h2h.name_b.clone()
        };
        self.fb.draw_bevel_box(220, 154, 230, 28, 0, if self.h2h.editing_name == 2 { 14 } else { 8 }, 15);
        self.fb.draw_text(&self.assets.sys_font, &b_txt, 228, 161, 15);

        // Match length.
        self.fb.draw_text_shadow(&self.assets.sys_font, "Best of:", 138, 211, 15, 0);
        let ml = format!("{} rounds", self.h2h.match_length);
        self.fb.draw_bevel_box(220, 204, 110, 30, 0, 8, 15);
        self.fb.draw_text_wrapped(&self.assets.sys_font, &ml, 220, 211, 110, 16, 14, Some(0), true, true);
        self.fb.draw_bevel_box(340, 204, 38, 30, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "-", 340, 211, 38, 16, 15, Some(0), true, true);
        self.fb.draw_bevel_box(390, 204, 38, 30, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "+", 390, 211, 38, 16, 15, Some(0), true, true);

        // Player 1 Time.
        self.fb.draw_text_shadow(&self.assets.sys_font, "P1 Time:", 138, 255, 14, 0);
        let ta = format!("{} sec", self.h2h.time_a_secs);
        self.fb.draw_bevel_box(220, 248, 110, 30, 0, 8, 15);
        self.fb.draw_text_wrapped(&self.assets.sys_font, &ta, 220, 255, 110, 16, 15, Some(0), true, true);
        self.fb.draw_bevel_box(340, 248, 38, 30, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "-", 340, 255, 38, 16, 15, Some(0), true, true);
        self.fb.draw_bevel_box(390, 248, 38, 30, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "+", 390, 255, 38, 16, 15, Some(0), true, true);

        // Player 2 Time.
        self.fb.draw_text_shadow(&self.assets.sys_font, "P2 Time:", 138, 297, 11, 0);
        let tb = format!("{} sec", self.h2h.time_b_secs);
        self.fb.draw_bevel_box(220, 290, 110, 30, 0, 8, 15);
        self.fb.draw_text_wrapped(&self.assets.sys_font, &tb, 220, 297, 110, 16, 15, Some(0), true, true);
        self.fb.draw_bevel_box(340, 290, 38, 30, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "-", 340, 297, 38, 16, 15, Some(0), true, true);
        self.fb.draw_bevel_box(390, 290, 38, 30, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "+", 390, 297, 38, 16, 15, Some(0), true, true);

        // Start / Cancel.
        self.fb.draw_bevel_box(170, 352, 140, 36, 2, 10, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "START MATCH", 170, 361, 140, 18, 15, Some(0), true, true);
        self.fb.draw_bevel_box(330, 352, 140, 36, 4, 12, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "CANCEL", 330, 361, 140, 18, 15, Some(0), true, true);

        self.fb.draw_text_wrapped(
            &self.assets.small_font,
            "Each turn: pick 1 new part from bin + edit 1 part, or press END TURN.",
            130, 328, 380, 18, 15, Some(0), true, true,
        );
    }

    pub fn render_h2h_modal(&mut self) {
        let Some(modal) = self.h2h.round_modal else { return };
        self.fb.draw_bevel_box(150, 126, 340, 152, 7, 15, 0);
        self.fb.draw_bevel_box(158, 134, 324, 136, 9, 11, 0);
        match modal {
            H2hRoundModal::RoundWon { winner } => {
                let wname = if winner == 0 { &self.h2h.name_a } else { &self.h2h.name_b }.clone();
                let hdr = format!("{} Wins Round {}!", wname, self.h2h.round_index);
                self.fb.draw_text_wrapped(&self.assets.title_font, &hdr, 166, 148, 308, 28, 14, Some(0), true, true);
                let sc = format!(
                    "{}: {}   -   {}: {}",
                    self.h2h.name_a, self.h2h.score_a, self.h2h.name_b, self.h2h.score_b
                );
                self.fb.draw_text_wrapped(&self.assets.sys_font, &sc, 166, 186, 308, 22, 15, Some(0), true, true);
                self.fb.draw_bevel_box(182, 224, 130, 32, 2, 10, 0);
                self.fb.draw_text_wrapped(&self.assets.sys_font, "NEXT ROUND", 182, 231, 130, 18, 15, Some(0), true, true);
                self.fb.draw_bevel_box(328, 224, 130, 32, 8, 15, 0);
                self.fb.draw_text_wrapped(&self.assets.sys_font, "REPLAY", 328, 231, 130, 18, 15, Some(0), true, true);
            }
            H2hRoundModal::MatchWon { winner } => {
                let wname = if winner == 0 { &self.h2h.name_a } else { &self.h2h.name_b }.clone();
                let hdr = format!("{} WINS MATCH!", wname);
                self.fb.draw_text_wrapped(&self.assets.title_font, &hdr, 166, 146, 308, 28, 14, Some(0), true, true);
                let sc = format!(
                    "Final: {} {} - {} {}",
                    self.h2h.name_a, self.h2h.score_a, self.h2h.score_b, self.h2h.name_b
                );
                self.fb.draw_text_wrapped(&self.assets.sys_font, &sc, 166, 184, 308, 22, 10, Some(0), true, true);
                self.fb.draw_bevel_box(170, 224, 96, 32, 2, 10, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "REMATCH", 170, 232, 96, 16, 15, Some(0), true, true);
                self.fb.draw_bevel_box(274, 224, 96, 32, 6, 14, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "SETUP", 274, 232, 96, 16, 15, Some(0), true, true);
                self.fb.draw_bevel_box(378, 224, 90, 32, 4, 12, 0);
                self.fb.draw_text_wrapped(&self.assets.small_font, "MENU", 378, 232, 90, 16, 15, Some(0), true, true);
            }
        }
    }

    pub fn handle_h2h_modal_click(&mut self, x: i32, y: i32) -> bool {
        let Some(modal) = self.h2h.round_modal else { return false };
        if (224..=256).contains(&y) {
            match modal {
                H2hRoundModal::RoundWon { .. } => {
                    if (182..=312).contains(&x) {
                        self.h2h_next_round();
                        return true;
                    } else if (328..=458).contains(&x) {
                        self.h2h.round_modal = None;
                        self.show_solved_banner = false;
                        self.toggle_run();
                        return true;
                    }
                }
                H2hRoundModal::MatchWon { .. } => {
                    if (170..=266).contains(&x) {
                        self.start_h2h_match();
                        return true;
                    } else if (274..=370).contains(&x) {
                        self.h2h.active = false;
                        self.open_h2h_setup();
                        return true;
                    } else if (378..=468).contains(&x) {
                        self.h2h.active = false;
                        self.h2h.round_modal = None;
                        self.mode = ScreenMode::MainMenu;
                        self.fb.palette = self.assets.game_palette.clone();
                        return true;
                    }
                }
            }
        }
        true
    }
}
