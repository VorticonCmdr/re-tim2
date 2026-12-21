use super::engine::{ScreenMode, Tim2Engine, BIN_NAMES, BIN_STARTS, TOTAL_PUZZLES};
use crate::gfx::framebuffer::Framebuffer;
use crate::res::level::LevelData;
use crate::sim::belts_ropes::{
    can_attach_belt, free_rope_slot_at, is_two_anchor_part, part_selection_bounds,
    rope_anchor_world_pos,
};
use crate::sim::part::PartId;

/// Recorded trajectory of a dynamic part from a simulation run (for ghost trails).
#[derive(Clone, Debug)]
pub struct TrailEntry {
    pub part_id: PartId,
    pub part_type: u16,
    pub points: Vec<(i32, i32)>,
}

/// Escape a string for safe JSON emission without pulling in `serde`.
pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn puzzle_bin_index(index: usize) -> usize {
    let idx = index.min(TOTAL_PUZZLES - 1);
    let mut bin = 0;
    while bin < 5 && idx >= BIN_STARTS[bin + 1] {
        bin += 1;
    }
    bin
}

const DRAFT_MAGIC: &[u8; 4] = b"T2DR";

impl Tim2Engine {
    /// Export full catalog of all 206 puzzles as JSON for the Enhanced Puzzle Browser.
    pub fn export_puzzle_catalog_json(&self) -> String {
        let mut out = String::with_capacity(16 * 1024);
        out.push('[');
        for idx in 0..TOTAL_PUZZLES {
            if idx > 0 {
                out.push(',');
            }
            let bin = puzzle_bin_index(idx);
            let fname = Self::puzzle_filename(idx);
            let (title, goal) = match self.assets.levels_inf.get(idx) {
                Some(info) => (
                    if info.name.is_empty() {
                        fname.clone()
                    } else {
                        info.name.clone()
                    },
                    info.goal.clone(),
                ),
                None => (fname.clone(), String::new()),
            };
            let solved = self.solved[idx];
            out.push_str(&format!(
                "{{\"index\":{idx},\"filename\":{},\"title\":{},\"goal\":{},\"bin\":{bin},\"bin_name\":{},\"solved\":{solved}}}",
                json_escape(&fname),
                json_escape(&title),
                json_escape(&goal),
                json_escape(BIN_NAMES[bin]),
            ));
        }
        out.push(']');
        out
    }

    /// Export compact UI state JSON for the Enhanced HTML shell.
    pub fn export_ui_state_json(&self) -> String {
        let mode_str = match self.mode {
            ScreenMode::IntroSierra => "IntroSierra",
            ScreenMode::IntroTitle => "IntroTitle",
            ScreenMode::MainMenu => "MainMenu",
            ScreenMode::PuzzlePicker => "PuzzlePicker",
            ScreenMode::Credits => "Credits",
            ScreenMode::HeadToHeadSetup => "HeadToHeadSetup",
            ScreenMode::GuidedTour => "GuidedTour",
            ScreenMode::SignIn => "SignIn",
            ScreenMode::Preferences => "Preferences",
            ScreenMode::Playfield => "Playfield",
        };
        let drag_kind = self.drag_kind_str();
        let solved_count = self.solved.iter().filter(|&&s| s).count();
        let current_solved = if self.current_puzzle < TOTAL_PUZZLES {
            self.solved[self.current_puzzle]
        } else {
            false
        };
        let selected_json = match self.selected.and_then(|id| self.world.part(id)) {
            Some(p) => {
                let (bx, by, w, h) = part_selection_bounds(&self.world, p);
                let locked = (p.flags & 0x8000) != 0;
                let can_flip_h = (p.flags & 0x400) != 0;
                let can_flip_v = (p.flags & 0x200) != 0;
                let can_rotate = matches!(
                    p.part_type,
                    18 | 36 | 47 | 53 | 57 | 70 | 88 | 91 | 92 | 93 | 94 | 95 | 117 | 119
                ) || (p.flags & 0x600) == 0x600;
                let can_resize_h = (p.flags2 & 0x80) != 0;
                let can_resize_v = (p.flags2 & 0x100) != 0;
                let is_prog = (p.flags3 & 0x400) != 0;
                format!(
                    "{{\"id\":{},\"part_type\":{},\"x\":{},\"y\":{},\"w\":{},\"h\":{},\"locked\":{},\"can_flip_h\":{},\"can_flip_v\":{},\"can_rotate\":{},\"can_resize_h\":{},\"can_resize_v\":{},\"is_prog\":{},\"frame\":{},\"state\":{},\"span_a\":{}}}",
                    p.id, p.part_type, bx, by, w, h, locked, can_flip_h, can_flip_v, can_rotate, can_resize_h, can_resize_v, is_prog, p.frame, p.state, p.span_a[0]
                )
            }
            None => "null".to_string(),
        };
        let hovered_json = match self.hovered_part.and_then(|id| self.world.part(id)) {
            Some(p) => {
                let (bx, by, w, h) = part_selection_bounds(&self.world, p);
                let locked = (p.flags & 0x8000) != 0;
                format!(
                    "{{\"id\":{},\"part_type\":{},\"x\":{},\"y\":{},\"w\":{},\"h\":{},\"locked\":{}}}",
                    p.id, p.part_type, bx, by, w, h, locked
                )
            }
            None => "null".to_string(),
        };

        let mut bins = String::from("[");
        for (i, s) in self.world.bin_slots.iter().enumerate() {
            if i > 0 {
                bins.push(',');
            }
            bins.push_str(&format!(
                "{{\"slot\":{i},\"part_type\":{},\"count\":{}}}",
                s.part_type, s.count
            ));
        }
        bins.push(']');

        let mut goals = String::from("[");
        if self.world.goals_enabled != 0 {
            for (i, g) in self.world.goals.iter().enumerate() {
                let Some(gid) = g.part_id else { continue };
                if i > 0 {
                    goals.push(',');
                }
                let target_type = self
                    .world
                    .part(gid)
                    .map(|p| p.part_type)
                    .unwrap_or(g.part_type);
                let required = if g.count > 0 { g.count } else { 1 };
                let mut matched = 0i32;
                for &id in self.world.dynamic_ids.iter().chain(self.world.static_ids.iter()) {
                    let Some(p) = self.world.part(id) else { continue };
                    if p.part_type != target_type {
                        continue;
                    }
                    if g.count == 0 && Some(id) != g.part_id {
                        continue;
                    }
                    let ok = if g.w == -1 {
                        if (p.flags2 & 0x2000) != 0 {
                            true
                        } else {
                            let (cx, cy) = p.center();
                            cx < 0 || cx > 640 || cy < 0 || cy > 400
                        }
                    } else if g.w > 0 && g.h > 0 {
                        if (p.flags2 & 0x2000) != 0 {
                            false
                        } else {
                            let (cx, cy) = p.center();
                            cx > g.x && cx < g.x + g.w && cy > g.y && cy < g.y + g.h
                        }
                    } else {
                        p.frame >= g.first && p.frame <= g.last
                    };
                    if ok {
                        matched += 1;
                    }
                }
                goals.push_str(&format!(
                    "{{\"part_type\":{target_type},\"required\":{required},\"matched\":{matched},\"satisfied\":{}}}",
                    matched >= required
                ));
            }
        }
        goals.push(']');

        let mut hints = String::from("[");
        for (i, h) in self.world.hints.iter().enumerate() {
            if i > 0 {
                hints.push(',');
            }
            hints.push_str(&format!(
                "{{\"index\":{i},\"x\":{},\"y\":{},\"text\":{}}}",
                h.x,
                h.y,
                json_escape(&h.text)
            ));
        }
        hints.push(']');

        let scenery_count = self
            .world
            .static_ids
            .iter()
            .filter_map(|&id| self.world.part(id))
            .filter(|p| {
                (p.flags3 & 0x1000) != 0 && (p.flags2 & 0x2000) == 0 && (p.flags3 & 0x4000) == 0
            })
            .count();

        let bin_idx = puzzle_bin_index(self.current_puzzle);
        format!(
            concat!(
                "{{\"mode\":{},\"enhanced_mode\":{},\"fb_width\":{},\"fb_height\":{},",
                "\"running\":{},\"paused\":{},\"sim_speed\":{:.2},\"workshop_mode\":{},",
                "\"current_puzzle\":{},\"puzzle_bin\":{},\"puzzle_bin_name\":{},",
                "\"puzzle_title\":{},\"goal_text\":{},\"solved_count\":{},",
                "\"total_puzzles\":{},\"current_solved\":{},",
                "\"goal_status\":{},\"run_frames\":{},\"gravity\":{},\"air_density\":{},",
                "\"player_color\":{},\"pick_background\":{},\"show_background\":{},\"scenery_count\":{},",
                "\"show_hints\":{},\"show_solved_banner\":{},\"status_message\":{},",
                "\"can_undo\":{},\"can_redo\":{},\"has_trails\":{},",
                "\"rec_recording\":{},\"rec_playing\":{},\"sound_enabled\":{},",
                "\"origin_x\":{},\"origin_y\":{},\"is_text_input\":{},\"drag_kind\":{},",
                "\"selected\":{},\"hovered\":{},",
                "\"bin_slots\":{},\"goals\":{},\"hints\":{}}}"
            ),
            json_escape(mode_str),
            self.enhanced_mode,
            self.fb.width,
            self.fb.height,
            self.world.running,
            self.paused,
            self.sim_speed,
            self.world.workshop_mode,
            self.current_puzzle,
            bin_idx,
            json_escape(BIN_NAMES[bin_idx]),
            json_escape(&self.world.name),
            json_escape(&self.world.goal_text),
            solved_count,
            TOTAL_PUZZLES,
            current_solved,
            self.world.goal_status,
            self.world.run_frames,
            self.world.gravity,
            self.world.air_density,
            self.world.player_color,
            self.world.pick_background,
            self.world.show_background,
            scenery_count,
            self.show_hints,
            self.show_solved_banner,
            json_escape(&self.status_message),
            self.can_undo(),
            self.can_redo(),
            !self.last_run_trails.is_empty(),
            self.rec_recorder.active,
            self.rec_player.is_some(),
            self.sound_enabled,
            self.origin_x,
            self.origin_y,
            self.is_text_input_active(),
            json_escape(drag_kind),
            selected_json,
            hovered_json,
            bins,
            goals,
            hints,
        )
    }

    /// Export geometry/inspector JSON for the HiDPI overlay canvas in Enhanced Mode.
    pub fn export_overlay_json(&self) -> String {
        let (fl, ft, fr, fb) = self.field_rect();
        let field_w = fr - fl + 1;
        let field_h = fb - ft + 1;
        let drag_kind = self.drag_kind_str();
        let invalid_selected = self
            .selected
            .map(|id| self.world.check_overlap(id))
            .unwrap_or(false);

        let mut trails_json = String::from("[");
        let trail_src = if self.world.running && !self.current_trails.is_empty() {
            &self.current_trails
        } else {
            &self.last_run_trails
        };
        for (i, t) in trail_src.iter().enumerate() {
            if i > 0 {
                trails_json.push(',');
            }
            trails_json.push_str(&format!(
                "{{\"id\":{},\"part_type\":{},\"pts\":[",
                t.part_id, t.part_type
            ));
            for (j, &(px, py)) in t.points.iter().enumerate() {
                if j > 0 {
                    trails_json.push(',');
                }
                trails_json.push_str(&format!("[{px},{py}]"));
            }
            trails_json.push_str("]}");
        }
        trails_json.push(']');

        let mut parts_json = String::from("[");
        let mut first = true;
        for &id in self.world.static_ids.iter().chain(self.world.dynamic_ids.iter()) {
            let Some(p) = self.world.part(id) else { continue };
            if (p.flags2 & 0x2000) != 0 || (p.flags3 & 0x4000) != 0 {
                continue;
            }
            if !self.world.show_background && (p.flags3 & 0x1000) != 0 {
                continue;
            }
            if !first {
                parts_json.push(',');
            }
            first = false;
            let locked = (p.flags & 0x8000) != 0;
            let is_dyn = (p.flags & 0x4000) == 0;
            let w = p.size.0.max(p.default_size.0).max(8);
            let h = p.size.1.max(p.default_size.1).max(8);
            let l4 = p.links[4].map(|v| v as i64).unwrap_or(-1);
            let l5 = p.links[5].map(|v| v as i64).unwrap_or(-1);
            parts_json.push_str(&format!(
                "{{\"id\":{},\"t\":{},\"x\":{},\"y\":{},\"w\":{w},\"h\":{h},\"locked\":{locked},\"dyn\":{is_dyn},\"f2\":{},\"f3\":{},\"st\":{},\"fr\":{},\"cx\":{},\"cy\":{},\"hx\":{},\"hy\":{},\"l4\":{l4},\"l5\":{l5},\"beam\":[",
                p.id, p.part_type, p.pos.0, p.pos.1, p.flags2, p.flags3, p.state, p.frame, p.contact.0, p.contact.1, p.hub.0, p.hub.1
            ));
            for (bi, bp) in p.beam_path.iter().enumerate() {
                if bi > 0 {
                    parts_json.push(',');
                }
                parts_json.push_str(&format!("[{},{}]", bp.0, bp.1));
            }
            parts_json.push_str("]}");
        }
        parts_json.push(']');

        // Active connector highlights & rubberband line.
        let mut conn_targets = String::from("[");
        let mut conn_line = String::from("[");
        let mut first_ct = true;
        match self.drag_connector_info() {
            ConnectorInfo::Belt(first_opt) => {
                let first_hub = first_opt
                    .and_then(|fid| self.world.part(fid))
                    .map(|p| (p.pos.0 + p.hub.0, p.pos.1 + p.hub.1));
                for &id in self.world.static_ids.iter().chain(self.world.dynamic_ids.iter()) {
                    if Some(id) == first_opt {
                        continue;
                    }
                    if can_attach_belt(&self.world, id) {
                        if let Some(p) = self.world.part(id) {
                            let c = (p.pos.0 + p.hub.0, p.pos.1 + p.hub.1);
                            let in_range = first_hub
                                .map(|fh| crate::sim::belts_ropes::belt_distance_ok(fh, c))
                                .unwrap_or(true);
                            if !first_ct {
                                conn_targets.push(',');
                            }
                            first_ct = false;
                            conn_targets.push_str(&format!(
                                "{{\"kind\":\"belt\",\"x\":{},\"y\":{},\"in_range\":{in_range}}}",
                                c.0, c.1
                            ));
                        }
                    }
                }
                if let Some(fh) = first_hub {
                    conn_line.push_str(&format!(
                        "[{},{}],[{},{}]",
                        fh.0,
                        fh.1,
                        self.mouse_x - fl + self.origin_x,
                        self.mouse_y - ft + self.origin_y
                    ));
                }
            }
            ConnectorInfo::Rope(first_opt, pulleys) => {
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
                        if first_opt.is_none() {
                            continue;
                        }
                        if pulleys.contains(&id) || (p.links[0].is_none() && p.links[1].is_none()) {
                            let (ax, ay) = rope_anchor_world_pos(p, 0);
                            if !first_ct {
                                conn_targets.push(',');
                            }
                            first_ct = false;
                            conn_targets.push_str(&format!(
                                "{{\"kind\":\"pulley\",\"x\":{ax},\"y\":{ay},\"in_range\":true}}"
                            ));
                        }
                        continue;
                    }
                    if let Some((fid, _)) = first_opt {
                        if id == fid || crate::sim::belts_ropes::already_rope_connected(&self.world, fid, id) {
                            continue;
                        }
                    }
                    let slots = if is_two_anchor_part(p) { 2 } else { 1 };
                    for slot in 0..slots {
                        if p.ropes[slot].is_none() && p.links[slot].is_none() {
                            let (ax, ay) = rope_anchor_world_pos(p, slot);
                            if !first_ct {
                                conn_targets.push(',');
                            }
                            first_ct = false;
                            conn_targets.push_str(&format!(
                                "{{\"kind\":\"rope\",\"x\":{ax},\"y\":{ay},\"in_range\":true}}"
                            ));
                        }
                    }
                }
                if let Some((fid, fslot)) = first_opt {
                    let mut pts = Vec::new();
                    if let Some(fp) = self.world.part(fid) {
                        pts.push(rope_anchor_world_pos(fp, fslot as usize));
                    }
                    for pid in pulleys {
                        if let Some(pp) = self.world.part(pid) {
                            pts.push(rope_anchor_world_pos(pp, 0));
                        }
                    }
                    pts.push((
                        self.mouse_x - fl + self.origin_x,
                        self.mouse_y - ft + self.origin_y,
                    ));
                    for (pi, &(px, py)) in pts.iter().enumerate() {
                        if pi > 0 {
                            conn_line.push(',');
                        }
                        conn_line.push_str(&format!("[{px},{py}]"));
                    }
                }
            }
            ConnectorInfo::Electric(drag_id) => {
                for &id in &self.world.static_ids {
                    if Some(id) == drag_id {
                        continue;
                    }
                    let Some(o) = self.world.part(id) else { continue };
                    if (o.flags3 & 2) == 0 || (o.flags2 & 0x2000) != 0 {
                        continue;
                    }
                    let has_free = o.links[4].is_none() || o.links[5].is_none();
                    let (ox, oy) = (o.pos.0 + o.size.0 / 2, o.pos.1 + o.size.1 / 2);
                    if !first_ct {
                        conn_targets.push(',');
                    }
                    first_ct = false;
                    conn_targets.push_str(&format!(
                        "{{\"kind\":\"plug\",\"x\":{ox},\"y\":{oy},\"in_range\":{has_free}}}"
                    ));
                }
            }
            ConnectorInfo::None => {}
        }
        conn_targets.push(']');
        conn_line.push(']');

        let _ = free_rope_slot_at; // imported for module parity
        let sel_id = self
            .selected
            .map(|id| id.to_string())
            .unwrap_or_else(|| "null".to_string());
        let hov_id = self
            .hovered_part
            .map(|id| id.to_string())
            .unwrap_or_else(|| "null".to_string());

        format!(
            "{{\"origin_x\":{},\"origin_y\":{},\"field_w\":{field_w},\"field_h\":{field_h},\"running\":{},\"drag_kind\":{},\"selected_id\":{sel_id},\"hovered_id\":{hov_id},\"invalid_selected\":{invalid_selected},\"trails\":{trails_json},\"parts\":{parts_json},\"connectors\":{conn_targets},\"conn_line\":{conn_line}}}",
            self.origin_x,
            self.origin_y,
            self.world.running,
            json_escape(drag_kind),
        )
    }

    /// Render a crisp transparent RGBA icon (`size × size × 4`) for any part type `0..=148`.
    pub fn render_part_icon_rgba(&self, part_type: u16, size: usize) -> Vec<u8> {
        let size = size.clamp(16, 128);
        let mut out = vec![0u8; size * size * 4];
        const SENTINEL: u8 = 255;

        // First render into a scratch canvas large enough to hold full anim frame without clipping.
        let canvas_dim = 128usize;
        let mut tmp = Framebuffer::new_sized(canvas_dim, canvas_dim);
        tmp.palette = self.assets.game_palette.clone();
        tmp.clear(SENTINEL);

        let drawn = match part_type {
            8 => {
                // Belt icon.
                tmp.stroke_line(24, 48, 104, 48, 0x85);
                tmp.stroke_line(24, 80, 104, 80, 0x85);
                tmp.draw_rect_outline(20, 46, 8, 36, 7);
                tmp.draw_rect_outline(100, 46, 8, 36, 7);
                true
            }
            10 | 76 => {
                // Rope / Steel Cable icon.
                let col = if part_type == 76 { 0x84 } else { 0x86 };
                tmp.draw_rope_line(24, 28, 104, 96, 18, col);
                true
            }
            _ => {
                if let Some(anim) = self.assets.part_anims.get(&part_type) {
                    let aw = anim.width as i32;
                    let ah = anim.height as i32;
                    let ox = (canvas_dim as i32 - aw) / 2;
                    let oy = (canvas_dim as i32 - ah) / 2;
                    tmp.draw_anim(anim, &self.assets.bitmaps, 0, ox, oy, 0, false)
                } else {
                    false
                }
            }
        };
        if !drawn {
            tmp.fill_rect_outlined(40, 40, 48, 48, 7, 15);
        }

        // Compute tight non-sentinel bounding box.
        let (mut min_x, mut min_y, mut max_x, mut max_y) = (canvas_dim, canvas_dim, 0usize, 0usize);
        for y in 0..canvas_dim {
            let row = y * canvas_dim;
            for x in 0..canvas_dim {
                if tmp.pixels[row + x] != SENTINEL {
                    min_x = min_x.min(x);
                    min_y = min_y.min(y);
                    max_x = max_x.max(x);
                    max_y = max_y.max(y);
                }
            }
        }
        if min_x > max_x || min_y > max_y {
            return out;
        }
        let bw = max_x - min_x + 1;
        let bh = max_y - min_y + 1;
        let pad = 2usize;
        let avail = size.saturating_sub(pad * 2).max(1);
        let scale = (bw as f32 / avail as f32).max(bh as f32 / avail as f32).max(1.0);
        let dw = ((bw as f32 / scale).round() as usize).clamp(1, avail);
        let dh = ((bh as f32 / scale).round() as usize).clamp(1, avail);
        let ox = (size - dw) / 2;
        let oy = (size - dh) / 2;

        let pal = &tmp.palette.colors;
        for dy in 0..dh {
            let sy = min_y + ((dy * bh) / dh).min(bh - 1);
            let srow = sy * canvas_dim;
            let drow = (oy + dy) * size;
            for dx in 0..dw {
                let sx = min_x + ((dx * bw) / dw).min(bw - 1);
                let idx = tmp.pixels[srow + sx];
                if idx != SENTINEL {
                    let c = pal[idx as usize];
                    let o = (drow + ox + dx) * 4;
                    out[o] = c[0];
                    out[o + 1] = c[1];
                    out[o + 2] = c[2];
                    out[o + 3] = 255;
                }
            }
        }
        out
    }

    /// Export current puzzle/workshop draft preserving placed parts AND remaining bin counts.
    pub fn export_draft_bytes(&self) -> Vec<u8> {
        let lev_bytes = self.world.export_level_data().to_bytes();
        let mut out = Vec::with_capacity(8 + lev_bytes.len() + 2 + self.world.bin_slots.len() * 4);
        out.extend_from_slice(DRAFT_MAGIC);
        out.extend_from_slice(&(lev_bytes.len() as u32).to_le_bytes());
        out.extend_from_slice(&lev_bytes);
        out.extend_from_slice(&(self.world.bin_slots.len() as u16).to_le_bytes());
        for s in &self.world.bin_slots {
            out.extend_from_slice(&s.part_type.to_le_bytes());
            out.extend_from_slice(&(s.count.max(0).min(u16::MAX as i32) as u16).to_le_bytes());
        }
        out
    }

    /// Restore a draft exported via `export_draft_bytes` (or plain `.LEV` bytes) onto `puzzle_idx`.
    pub fn import_draft_bytes(&mut self, puzzle_idx: usize, bytes: &[u8]) -> Result<(), String> {
        if bytes.len() >= 10 && &bytes[..4] == DRAFT_MAGIC {
            let lev_len = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
            let lev_end = 8 + lev_len;
            if lev_end + 2 > bytes.len() {
                return Err("Truncated draft header".into());
            }
            let lev = LevelData::from_bytes(&bytes[8..lev_end])?;
            let bin_count = u16::from_le_bytes([bytes[lev_end], bytes[lev_end + 1]]) as usize;
            let mut pos = lev_end + 2;
            let mut remaining_bins: Vec<(u16, i32)> = Vec::with_capacity(bin_count);
            for _ in 0..bin_count {
                if pos + 4 > bytes.len() {
                    break;
                }
                let pt = u16::from_le_bytes([bytes[pos], bytes[pos + 1]]);
                let cnt = u16::from_le_bytes([bytes[pos + 2], bytes[pos + 3]]) as i32;
                remaining_bins.push((pt, cnt));
                pos += 4;
            }
            self.world.load_level(&lev, &self.assets.part_anims, false);
            for p in &mut self.world.parts {
                if (p.flags3 & 0x0040) != 0 {
                    p.flags |= 0x8000;
                } else {
                    p.flags &= !0x8000;
                }
            }
            self.world.workshop_mode = false;
            self.world.bin_slots.clear();
            for (pt, cnt) in remaining_bins {
                if cnt > 0 {
                    let td = &self.world.part_types[crate::sim::part_defs::mapped_type(pt)];
                    let sz = (
                        td.desc.size.0.max(16) as i32,
                        td.desc.size.1.max(16) as i32,
                    );
                    self.world.bin_slots.push(crate::sim::world::BinSlot {
                        part_type: pt,
                        count: cnt,
                        size: sz,
                        default_size: sz,
                        saved_frame: 0,
                        saved_flags2: td.desc.flags2,
                        saved_ids: Vec::new(),
                    });
                }
            }
            self.current_puzzle = puzzle_idx.min(TOTAL_PUZZLES - 1);
            self.selected = None;
            self.clear_undo_and_trails();
            self.mode = ScreenMode::Playfield;
            self.puzzle_splash_ticks = 0;
            Ok(())
        } else {
            let lev = LevelData::from_bytes(bytes)?;
            self.world.load_level(&lev, &self.assets.part_anims, false);
            for p in &mut self.world.parts {
                if (p.flags3 & 0x0040) != 0 {
                    p.flags |= 0x8000;
                } else {
                    p.flags &= !0x8000;
                }
            }
            self.world.workshop_mode = false;
            self.current_puzzle = puzzle_idx.min(TOTAL_PUZZLES - 1);
            self.selected = None;
            self.clear_undo_and_trails();
            self.mode = ScreenMode::Playfield;
            self.puzzle_splash_ticks = 0;
            Ok(())
        }
    }

    /// Export localized metadata & flags for all 149 canonical part types (`0..=148`).
    pub fn export_part_catalog_json(&self) -> String {
        let mut out = String::with_capacity(16 * 1024);
        out.push('[');
        for pt in 0..149u16 {
            if pt > 0 {
                out.push(',');
            }
            let name = self.assets.part_name(pt);
            let info = self
                .assets
                .part_info
                .get(pt as usize)
                .map(|(_, d)| d.as_str())
                .unwrap_or("");
            let d = crate::sim::part_defs::part_desc(pt);
            out.push_str(&format!(
                "{{\"type\":{pt},\"name\":{},\"info\":{},\"flags\":{},\"flags2\":{},\"flags3\":{}}}",
                json_escape(&name),
                json_escape(info),
                d.flags,
                d.flags2,
                d.flags3,
            ));
        }
        out.push(']');
        out
    }
}

pub(crate) enum ConnectorInfo {
    None,
    Belt(Option<PartId>),
    Rope(Option<(PartId, u8)>, Vec<PartId>),
    Electric(Option<PartId>),
}
