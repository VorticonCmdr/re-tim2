use super::engine::{ScreenMode, Tim2Engine, BIN_STARTS};
use crate::gfx::framebuffer::SoundEvent;

pub struct TourStep {
    pub title: &'static str,
    pub body: &'static str,
    pub pointer: Option<(i32, i32)>,
    pub action: TourAction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TourAction {
    None,
    LoadPuzzle(usize),
    StartWorkshop,
    ToggleBgPicker,
    RunMachine,
    StopMachine,
    OpenGravity,
    CloseGravity,
    OpenH2hDemo,
}

pub const TOUR_TOPICS: [&str; 6] = [
    "1. Getting Started",
    "2. Solving a Puzzle",
    "3. Belts, Gears & Ropes",
    "4. Workshop & Scenery",
    "5. Creating & Saving",
    "6. Head-to-Head Mode",
];

fn tour_steps(tour_id: u8) -> &'static [TourStep] {
    match tour_id {
        1 => &[
            TourStep {
                title: "Welcome to The Incredible Machine 2!",
                body: "Hi gang! Professor Tim here. This tour introduces the playfield, Control Panel, Parts Bin, and Goal Bar.",
                pointer: None,
                action: TourAction::LoadPuzzle(0),
            },
            TourStep {
                title: "The Left Control Panel",
                body: "Use MENU, LIST (all 206 puzzles), RST (reset puzzle), HINT (show hint markers), GRAV (inspect gravity/air & change BG color), and PREV/NEXT.",
                pointer: Some((24, 150)),
                action: TourAction::None,
            },
            TourStep {
                title: "The Parts Bin",
                body: "Drag parts from the bin on the right onto the playfield. Click GO! at the top (or press Space) to start the machine!",
                pointer: Some((600, 120)),
                action: TourAction::None,
            },
            TourStep {
                title: "Goal Bar & Hints",
                body: "Read each puzzle's goal at the bottom. Pre-placed puzzle parts are locked so you can focus on placing your bin parts!",
                pointer: Some((320, 420)),
                action: TourAction::None,
            },
        ],
        2 => &[
            TourStep {
                title: "Solving Your First Puzzle",
                body: "Let's check Tutorial #1. Place parts from the bin so the contraption fulfills the goal at the bottom.",
                pointer: Some((600, 96)),
                action: TourAction::LoadPuzzle(0),
            },
            TourStep {
                title: "Edit Handles & Flipping",
                body: "Click any part you placed to reveal animated handles: Trash (top-left), Flip/Rotate (bottom-left), Resize arrows, and ? Info (bottom-right).",
                pointer: Some((300, 180)),
                action: TourAction::None,
            },
            TourStep {
                title: "Running the Machine",
                body: "Press GO! (or Space) to watch physics take over. Press STOP (or ESC) anytime to tweak your solution.",
                pointer: Some((600, 36)),
                action: TourAction::RunMachine,
            },
            TourStep {
                title: "Ready to Play!",
                body: "Click EXIT TOUR to try solving puzzles yourself — or pick another tour from Professor Tim's menu!",
                pointer: None,
                action: TourAction::StopMachine,
            },
        ],
        3 => &[
            TourStep {
                title: "Belts, Gears & Ropes",
                body: "Some puzzles use rotating parts connected by Belts, and hanging parts linked by Ropes or Steel Cables through Pulleys.",
                pointer: Some((600, 140)),
                action: TourAction::LoadPuzzle(2),
            },
            TourStep {
                title: "Connecting a Belt",
                body: "Click a Belt in the bin, then click the first rotating part (green highlight) and second part (e.g., Gear or Conveyor) to link them!",
                pointer: Some((300, 200)),
                action: TourAction::None,
            },
            TourStep {
                title: "Connecting a Rope & Pulley",
                body: "Click a Rope, choose the first anchor part, optionally click one or more Pulleys to route over, then click the final part.",
                pointer: Some((260, 130)),
                action: TourAction::None,
            },
            TourStep {
                title: "Watch It Spin!",
                body: "Hit GO! to test your mechanical linkages. If a gear jams or a belt slips, stop and adjust your layout.",
                pointer: Some((600, 36)),
                action: TourAction::RunMachine,
            },
        ],
        4 => &[
            TourStep {
                title: "Workshop & Scenery Layers",
                body: "In Workshop / Edit mode you have the full catalog of contraption parts AND a dedicated Background Scenery layer!",
                pointer: Some((582, 324)),
                action: TourAction::StartWorkshop,
            },
            TourStep {
                title: "Switch to Background Scenery",
                body: "Look at the right Parts Bin! The FG/BG button switches between active parts and trees, clouds, mountains, tiled backdrops & color blocks.",
                pointer: Some((582, 324)),
                action: TourAction::ToggleBgPicker,
            },
            TourStep {
                title: "Environment & Playfield Color",
                body: "Open GRAV in Workshop to adjust Gravity (0..512), Air Density (0..128), and Background Color (1..15). Notice they are editable only in Workshop!",
                pointer: Some((24, 114)),
                action: TourAction::OpenGravity,
            },
            TourStep {
                title: "Z-Order & Color Blocks",
                body: "Select any scenery piece to resize it freely or use the Bring Forward / Send Backward handles to layer objects behind your machine.",
                pointer: None,
                action: TourAction::CloseGravity,
            },
        ],
        5 => &[
            TourStep {
                title: "Creating & Saving Custom Puzzles",
                body: "Turn any Workshop contraption into a playable puzzle with locked parts, goals, hints, and DOS-compatible .LEV files!",
                pointer: Some((24, 62)),
                action: TourAction::StartWorkshop,
            },
            TourStep {
                title: "Lock Fixed Parts & Set Goals",
                body: "Select a part to toggle its Lock handle (marks it fixed with [L]) or click the Goal handle to set area, top/bottom, off-screen, or frame goals.",
                pointer: Some((24, 162)),
                action: TourAction::None,
            },
            TourStep {
                title: "Bulk Lock & Hints",
                body: "Use LOCK on the left panel to Lock/Unlock All foreground parts at once and add up to 8 clickable Hint markers.",
                pointer: Some((24, 162)),
                action: TourAction::None,
            },
            TourStep {
                title: "Test & Save as .LEV",
                body: "Click TEST to playtest your puzzle (unlocked parts move to the bin!). When ready, click FILE to Save, Load, Export, or Import .LEV files!",
                pointer: Some((24, 212)),
                action: TourAction::None,
            },
        ],
        _ => &[
            TourStep {
                title: "2-Player Head-to-Head Mode",
                body: "Challenge a friend to build the winning solution first on 50 exclusive Head-to-Head puzzles!",
                pointer: None,
                action: TourAction::OpenH2hDemo,
            },
            TourStep {
                title: "Timed Turns & Limits",
                body: "Each turn has a countdown timer (10-90s). On your turn you may pick 1 new part from the bin and edit 1 part, or click END TURN.",
                pointer: Some((564, 405)),
                action: TourAction::None,
            },
            TourStep {
                title: "Winning Rounds & Matches",
                body: "Press GO! on your turn — if the machine solves the goal, you score +1! First player to the match majority wins the trophy.",
                pointer: Some((600, 36)),
                action: TourAction::None,
            },
        ],
    }
}

#[derive(Clone, Debug)]
pub struct TourPlayback {
    /// `1..=6` for Guided Tour, `0` for Professor Tim Puzzle Maker Walk-Through (`PROFESOR.RES`).
    pub tour_id: u8,
    pub step: usize,
    pub auto_play: bool,
    pub step_ticks: u32,
}

impl Tim2Engine {
    pub fn open_tour_menu(&mut self) {
        self.tour = None;
        self.h2h.active = false;
        self.mode = ScreenMode::GuidedTour;
        self.fb.palette = self.assets.game_palette.clone();
    }

    pub fn start_tour(&mut self, tour_id: u8) {
        let id = tour_id.clamp(1, 6);
        self.tour = Some(TourPlayback {
            tour_id: id,
            step: 0,
            auto_play: true,
            step_ticks: 0,
        });
        self.sound_queue.push(SoundEvent::PlaySfx(3611));
        self.apply_current_tour_action();
    }

    pub fn start_professor_walkthrough(&mut self) {
        if !self.world.workshop_mode {
            self.start_workshop();
        }
        self.tour = Some(TourPlayback {
            tour_id: 0,
            step: 0,
            auto_play: false,
            step_ticks: 0,
        });
        self.sound_queue.push(SoundEvent::PlaySfx(3611));
    }

    fn current_tour_len(&self) -> usize {
        match &self.tour {
            Some(t) if t.tour_id == 0 => self.assets.profesor_lines.len().clamp(1, 10),
            Some(t) => tour_steps(t.tour_id).len(),
            None => 0,
        }
    }

    fn apply_current_tour_action(&mut self) {
        let action = match &self.tour {
            Some(t) if t.tour_id >= 1 => {
                tour_steps(t.tour_id).get(t.step).map(|s| s.action).unwrap_or(TourAction::None)
            }
            _ => TourAction::None,
        };
        match action {
            TourAction::None => {}
            TourAction::LoadPuzzle(idx) => {
                self.h2h.active = false;
                let _ = self.load_puzzle(idx, true);
            }
            TourAction::StartWorkshop => {
                self.h2h.active = false;
                self.start_workshop();
            }
            TourAction::ToggleBgPicker => {
                if self.world.workshop_mode && !self.world.pick_background {
                    self.world.toggle_background_picker();
                    self.bin_scroll = 0;
                }
            }
            TourAction::RunMachine => {
                if !self.world.running {
                    self.world.begin_run();
                }
            }
            TourAction::StopMachine => {
                if self.world.running {
                    self.world.end_run();
                }
            }
            TourAction::OpenGravity => {
                self.show_gravity = true;
            }
            TourAction::CloseGravity => {
                self.show_gravity = false;
            }
            TourAction::OpenH2hDemo => {
                self.h2h.active = true;
                self.h2h.current_player = 0;
                self.h2h.score_a = 1;
                self.h2h.score_b = 0;
                self.h2h.round_index = 2;
                self.h2h.reset_turn_timer();
                let _ = self.load_puzzle(BIN_STARTS[5], true);
            }
        }
    }

    pub fn tick_tour(&mut self) {
        let should_advance = if let Some(t) = &mut self.tour {
            if t.tour_id >= 1 && t.auto_play {
                t.step_ticks += 1;
                t.step_ticks >= 160
            } else {
                false
            }
        } else {
            false
        };
        if should_advance {
            let len = self.current_tour_len();
            if let Some(t) = &mut self.tour {
                t.step_ticks = 0;
                if t.step + 1 < len {
                    t.step += 1;
                    self.apply_current_tour_action();
                } else {
                    t.auto_play = false;
                }
            }
        }
    }

    pub fn handle_tour_menu_click(&mut self, x: i32, y: i32) {
        // 6 tour buttons (`x = 278..552, y = 96..348`).
        if (278..=552).contains(&x) && (96..=348).contains(&y) {
            let idx = ((y - 96) / 42) as usize;
            if idx < 6 {
                self.start_tour((idx + 1) as u8);
                return;
            }
        }
        // Done button (`x = 260..380, y = 376..412`).
        if (260..=380).contains(&x) && (376..=412).contains(&y) {
            self.mode = ScreenMode::MainMenu;
            self.fb.palette = self.assets.game_palette.clone();
        }
    }

    pub fn handle_tour_overlay_click(&mut self, x: i32, y: i32) -> bool {
        let Some(t) = self.tour.clone() else { return false };
        // Overlay card positioned at `(64, 14, 480, 112)` (top band, leaves playfield & panels visible).
        if !(64..=544).contains(&x) || !(14..=126).contains(&y) {
            return false;
        }
        let len = self.current_tour_len();
        if (94..=118).contains(&y) {
            if (154..=222).contains(&x) {
                // PREV / Go Back.
                if let Some(tb) = &mut self.tour {
                    tb.step = tb.step.saturating_sub(1);
                    tb.step_ticks = 0;
                    tb.auto_play = false;
                }
                self.apply_current_tour_action();
            } else if (230..=308).contains(&x) {
                // NEXT / Continue.
                if t.step + 1 < len {
                    if let Some(tb) = &mut self.tour {
                        tb.step += 1;
                        tb.step_ticks = 0;
                    }
                    self.apply_current_tour_action();
                } else {
                    self.exit_tour();
                }
            } else if t.tour_id >= 1 && (316..=398).contains(&x) {
                // AUTO / PAUSE.
                if let Some(tb) = &mut self.tour {
                    tb.auto_play = !tb.auto_play;
                    tb.step_ticks = 0;
                }
            } else if (446..=534).contains(&x) {
                // EXIT / BYE!
                self.exit_tour();
            }
        }
        true
    }

    pub fn exit_tour(&mut self) {
        let was_guided = self.tour.as_ref().map(|t| t.tour_id >= 1).unwrap_or(false);
        self.tour = None;
        self.show_gravity = false;
        if self.world.running {
            self.world.end_run();
        }
        if was_guided {
            self.h2h.active = false;
            self.mode = ScreenMode::GuidedTour;
            self.fb.palette = self.assets.game_palette.clone();
        }
    }

    fn draw_professor_portrait(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.fb.draw_bevel_box(x, y, w, h, 11, 15, 0);
        self.fb.set_clip(x + 2, y + 2, x + w - 3, y + h - 3);
        // Prefer animated `PROFESOR.ANM` when its frame is a portrait; otherwise center `PROFESR1..3.BMP`.
        if let Some(anm) = self.assets.ui_anims.get("PROFESOR.ANM") {
            if anm.count() > 0 {
                let frame = ((self.tick_count / 4) as usize) % anm.count().min(12);
                if let Some((bx, by, bw, bh)) = anm.anim_bounds(frame) {
                    if bw >= 48 && bh >= 48 {
                        let dx = x + (w - bw) / 2 - bx;
                        let dy = y + (h - bh) / 2 - by;
                        self.fb.draw_anim(anm, &self.assets.bitmaps, frame, dx, dy, 0, false);
                        self.fb.reset_clip();
                        return;
                    }
                }
            }
        }
        let bmp_names = ["PROFESR1.BMP", "PROFESR2.BMP", "PROFESR3.BMP"];
        let bname = bmp_names[((self.tick_count / 12) as usize) % bmp_names.len()];
        if let Some(bmp) = self.assets.bitmaps.get(bname) {
            if let Some(frame) = bmp.frames.first() {
                let dx = x + (w - frame.width as i32) / 2;
                let dy = y + (h - frame.height as i32) / 2;
                self.fb.blit_bitmap(frame, dx, dy, 0);
            }
        }
        self.fb.reset_clip();
    }

    pub fn render_tour_menu(&mut self) {
        self.fb.palette = self.assets.game_palette.clone();
        // Tiled `SIGN_IN.BMP` backdrop (`src/tour.c:58`).
        if let Some(bmp) = self.assets.bitmaps.get("SIGN_IN.BMP") {
            if let Some(tile) = bmp.frames.get(2).or_else(|| bmp.frames.first()) {
                self.fb.draw_backdrop(tile, 0, 0, 639, 479, 0, 0);
            }
        } else {
            self.fb.clear(1);
        }

        self.fb.draw_bevel_box(64, 34, 512, 396, 7, 15, 0);
        self.fb.draw_bevel_box(72, 42, 496, 380, 9, 11, 0);
        self.fb.draw_text_wrapped(
            &self.assets.title_font,
            "Professor Tim's Guided Tours",
            84, 50, 472, 28, 14, Some(0), true, true,
        );

        // Live animated Professor Tim portrait (`PROFESOR.ANM`).
        self.draw_professor_portrait(88, 96, 174, 240);
        self.fb.draw_text_wrapped(
            &self.assets.small_font,
            "Pick a tour to learn TIM2 with live demos!",
            88, 344, 174, 28, 14, Some(0), true, true,
        );

        // 6 tour buttons (`TOUR1..TOUR6`).
        for (i, title) in TOUR_TOPICS.iter().enumerate() {
            let by = 96 + i as i32 * 42;
            let hovered = (278..=552).contains(&self.mouse_x) && (by..=by + 34).contains(&self.mouse_y);
            self.fb.draw_bevel_box(278, by, 274, 34, if hovered { 10 } else { 8 }, 15, 0);
            self.fb.draw_text_shadow(&self.assets.sys_font, title, 294, by + 10, 15, 0);
        }

        // Done button.
        self.fb.draw_bevel_box(260, 376, 120, 34, 4, 12, 0);
        self.fb.draw_text_wrapped(&self.assets.sys_font, "DONE", 260, 384, 120, 18, 15, Some(0), true, true);
    }

    pub fn render_tour_overlay(&mut self) {
        let Some(t) = self.tour.clone() else { return };
        let (title, body, pointer, len) = if t.tour_id == 0 {
            let txt = self
                .assets
                .profesor_lines
                .get(t.step)
                .cloned()
                .unwrap_or_else(|| "Professor Tim is ready to help you build your own puzzle!".into());
            (
                format!("Professor Tim ({}/{})", t.step + 1, self.current_tour_len()),
                txt,
                None,
                self.current_tour_len(),
            )
        } else {
            let steps = tour_steps(t.tour_id);
            let s = &steps[t.step.min(steps.len() - 1)];
            (
                format!("{} ({}/{})", s.title, t.step + 1, steps.len()),
                s.body.to_string(),
                s.pointer,
                steps.len(),
            )
        };

        self.fb.draw_bevel_box(64, 14, 480, 112, 7, 15, 0);
        self.fb.draw_bevel_box(68, 18, 472, 104, 9, 11, 0);
        self.draw_professor_portrait(74, 24, 72, 92);

        self.fb.draw_text_shadow(&self.assets.sys_font, &title, 154, 24, 14, 0);
        self.fb.draw_text_wrapped(&self.assets.small_font, &body, 154, 44, 380, 46, 15, Some(0), false, false);

        self.fb.draw_bevel_box(154, 94, 68, 22, 8, 15, 0);
        self.fb.draw_text_wrapped(&self.assets.small_font, "BACK", 154, 99, 68, 12, 15, Some(0), true, true);

        let next_lbl = if t.step + 1 < len { "NEXT" } else { "FINISH" };
        self.fb.draw_bevel_box(230, 94, 78, 22, 2, 10, 0);
        self.fb.draw_text_wrapped(&self.assets.small_font, next_lbl, 230, 99, 78, 12, 15, Some(0), true, true);

        if t.tour_id >= 1 {
            let auto_lbl = if t.auto_play { "AUTO: ON" } else { "PAUSED" };
            self.fb.draw_bevel_box(316, 94, 82, 22, if t.auto_play { 10 } else { 6 }, 15, 0);
            self.fb.draw_text_wrapped(&self.assets.small_font, auto_lbl, 316, 99, 82, 12, 15, Some(0), true, true);
        }

        let exit_lbl = if t.tour_id == 0 { "BYE!" } else { "EXIT TOUR" };
        self.fb.draw_bevel_box(446, 94, 88, 22, 4, 12, 0);
        self.fb.draw_text_wrapped(&self.assets.small_font, exit_lbl, 446, 99, 88, 12, 15, Some(0), true, true);

        // Pulsing highlight target ring when a step points at a specific UI control.
        if let Some((px, py)) = pointer {
            let r = 14 + ((self.tick_count / 2) % 8) as i32;
            self.fb.draw_rect_outline(px - r, py - r, r * 2, r * 2, 14);
            self.fb.draw_rect_outline(px - r - 1, py - r - 1, r * 2 + 2, r * 2 + 2, 12);
        }
    }
}
