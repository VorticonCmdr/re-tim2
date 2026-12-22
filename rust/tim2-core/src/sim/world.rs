use super::part::{BeltState, Goal, Hint, MaterialState, Part, PartId, RopeState, Vertex};
use super::part_defs::{build_runtime_part_types, mapped_type, RuntimePartType};
use super::physics;
use crate::gfx::framebuffer::SoundEvent;
use crate::res::anim::AnimAsset;
use crate::res::level::{LevelData, PartRecord, BELT, MATERIAL, PULLEY, ROPE};
use crate::res::part_par::ParAsset;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResizeEdge {
    Left,
    Right,
    Top,
    Bottom,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LevelLoadMode {
    Puzzle,
    Workshop,
    Solution,
}

#[derive(Clone, Debug)]
pub struct BinSlot {
    pub part_type: u16,
    pub count: i32,
    pub size: (i32, i32),
    pub default_size: (i32, i32),
    pub saved_frame: i32,
    pub saved_flags2: u16,
    pub saved_ids: Vec<PartId>,
}

#[derive(Clone, Debug)]
struct SavedSnapshot {
    parts: Vec<Part>,
    static_ids: Vec<PartId>,
    dynamic_ids: Vec<PartId>,
    goals: Vec<Goal>,
    goals_enabled: u16,
    goal_delay: u32,
}

#[derive(Clone, Debug)]
pub struct EditorSnapshot {
    parts: Vec<Part>,
    static_ids: Vec<PartId>,
    dynamic_ids: Vec<PartId>,
    bin_slots: Vec<BinSlot>,
    goals: Vec<Goal>,
    goals_enabled: u16,
    goal_delay: u32,
    gravity: i32,
    air_density: i32,
    player_color: u8,
    pick_background: bool,
    show_background: bool,
    next_id: PartId,
    selected: Option<PartId>,
}

#[derive(Clone, Debug, Default)]
pub struct AnimMeta {
    pub count: usize,
    pub tags: Vec<(u16, u16)>, // (frame, tag_id)
    pub frame_bounds: Vec<(i32, i32, i32, i32)>, // (x, y, w, h)
}

impl AnimMeta {
    pub fn anim_start(&self, tag_id: i32) -> i32 {
        if tag_id == -1 {
            return self.count as i32;
        }
        for &(frame, id) in &self.tags {
            if id as i32 == tag_id {
                return frame as i32;
            }
        }
        0
    }

    pub fn frame_end(&self, index: i32) -> i32 {
        if index < 0 || index >= self.count as i32 {
            return -1;
        }
        for &(frame, id) in &self.tags {
            if frame as i32 == index {
                return id as i32;
            }
        }
        0
    }
}

/// Complete TIM2 simulation arena replacing C far pointers with `PartId = usize`.
pub struct SimWorld {
    pub parts: Vec<Part>,
    pub static_ids: Vec<PartId>,
    pub dynamic_ids: Vec<PartId>,
    pub part_types: Vec<RuntimePartType>,
    pub anim_meta: HashMap<u16, AnimMeta>,
    pub goals: Vec<Goal>,
    pub goals_enabled: u16,
    pub goal_delay: u32,
    pub goal_ticks: u32,
    pub hints: Vec<Hint>,
    pub air_density: i32,
    pub gravity: i32,
    pub name: String,
    pub goal_text: String,
    pub sound_id: i32,
    pub bin_slots: Vec<BinSlot>,
    pub running: bool,
    pub run_frames: u32,
    pub goal_status: i32,
    pub sound_queue: Vec<SoundEvent>,
    pub workshop_mode: bool,
    pub player_color: u8,
    pub pick_background: bool,
    pub show_background: bool,
    pub holiday_flags: [bool; 4],
    pub force_queue: Vec<(PartId, i32)>,
    snapshot: Option<SavedSnapshot>,
    history: Vec<SavedSnapshot>,
    next_id: PartId,
    rng_state: u32,
}

impl SimWorld {
    pub fn new(pars: &HashMap<u16, ParAsset>) -> Self {
        Self {
            parts: Vec::new(),
            static_ids: Vec::new(),
            dynamic_ids: Vec::new(),
            part_types: build_runtime_part_types(pars),
            anim_meta: HashMap::new(),
            goals: Vec::new(),
            goals_enabled: 0,
            goal_delay: 0,
            goal_ticks: 0,
            hints: Vec::new(),
            air_density: 67,
            gravity: 272,
            name: String::new(),
            goal_text: String::new(),
            sound_id: 1000,
            bin_slots: Vec::new(),
            running: false,
            run_frames: 0,
            goal_status: 0,
            sound_queue: Vec::new(),
            workshop_mode: false,
            player_color: 3,
            pick_background: false,
            show_background: true,
            holiday_flags: [true, true, true, true],
            force_queue: Vec::new(),
            snapshot: None,
            history: Vec::new(),
            next_id: 0,
            rng_state: 0x1234_5678,
        }
    }

    pub fn set_anim_meta(&mut self, anims: &HashMap<u16, AnimAsset>) {
        self.anim_meta.clear();
        for (&ptype, anim) in anims {
            self.anim_meta.insert(
                ptype,
                AnimMeta {
                    count: anim.count(),
                    tags: anim.tags.iter().map(|t| (t.frame, t.id)).collect(),
                    frame_bounds: (0..anim.count())
                        .map(|i| anim.anim_bounds(i).unwrap_or((0, 0, 0, 0)))
                        .collect(),
                },
            );
        }
    }

    #[inline]
    pub fn anim_count(&self, ptype: u16) -> usize {
        self.anim_meta.get(&ptype).map(|m| m.count).unwrap_or(0)
    }

    #[inline]
    pub fn anim_start(&self, ptype: u16, tag_id: i32) -> i32 {
        self.anim_meta
            .get(&ptype)
            .map(|m| m.anim_start(tag_id))
            .unwrap_or(0)
    }

    #[inline]
    pub fn frame_end(&self, ptype: u16, frame: i32) -> i32 {
        self.anim_meta
            .get(&ptype)
            .map(|m| m.frame_end(frame))
            .unwrap_or(-1)
    }

    #[inline]
    pub fn anim_frame_bounds(&self, ptype: u16, frame: i32) -> Option<(i32, i32, i32, i32)> {
        if frame < 0 {
            return None;
        }
        self.anim_meta
            .get(&ptype)
            .and_then(|m| m.frame_bounds.get(frame as usize).copied())
    }

    /// Spawn a runtime-created part (e.g., Explosion `41`, Phazer pulse `20`, Cannonball, Remote Explosives `55`).
    pub fn spawn_created_part(
        &mut self,
        part_type: u16,
        x: i32,
        y: i32,
        force_static: Option<bool>,
    ) -> PartId {
        let id = self.next_id;
        self.next_id += 1;
        let mt = mapped_type(part_type);
        let td = self.part_types[mt].clone();
        let sz = (td.desc.size.0.max(0) as i32, td.desc.size.1.max(0) as i32);
        let ext = if td.extent.0 > 0 || td.extent.1 > 0 {
            td.extent
        } else {
            sz
        };
        let mut p = Part {
            id,
            part_type,
            flags: (td.desc.flags & !0x8000) | 0x0010,
            flags2: td.desc.flags2,
            flags3: td.desc.flags3 & !0x0140,
            saved_flags2: td.desc.flags2,
            pos: (x, y),
            prev_pos: (x, y),
            old_pos: (x, y),
            saved_pos: (x, y),
            size: if sz.0 > 0 && sz.1 > 0 { sz } else { ext },
            default_size: if sz.0 > 0 && sz.1 > 0 { sz } else { ext },
            extent: ext,
            mass: td.mass,
            ..Default::default()
        };
        if td.vertex_count > 0 || !td.shared_outlines.is_empty() || part_type == 97 {
            if p.size.0 <= 0 {
                p.size.0 = 16;
                p.default_size.0 = 16;
            }
            if p.size.1 <= 0 {
                p.size.1 = 16;
                p.default_size.1 = 16;
            }
        }
        p.sync_fixed_from_pos();
        let is_static = force_static.unwrap_or((p.flags & 0x4000) != 0);
        p.flags &= !0x3800;
        if is_static {
            p.flags |= 0x4000 | 0x2000;
        } else {
            p.flags &= !0x4000;
            p.flags |= 0x1000;
        }
        if !td.shared_outlines.is_empty() {
            if let Some(ol) = td.shared_outlines.first() {
                p.vertices = ol
                    .iter()
                    .map(|v| Vertex {
                        x: v.x as i32,
                        y: v.y as i32,
                        angle: v.angle as i32,
                    })
                    .collect();
                p.recompute_vertex_angles();
            }
        } else if td.vertex_count == 4 || part_type == 97 {
            p.set_rect_vertices();
        } else {
            p.vertices.clear();
        }
        self.parts.push(p);
        if is_static {
            self.static_ids.push(id);
        } else {
            self.dynamic_ids.push(id);
        }
        id
    }

    /// Matching `src/nearby.c` / `find_in_box` / `find_neighbors`.
    /// `list_mask`: `0x1000` = dynamic, `0x2000` = static, `0x3000` = both.
    fn use_default_bounds(&self, p: &Part) -> bool {
        match p.part_type {
            6 => {
                let s6 = self.anim_start(6, 6);
                p.frame < s6 && p.frame != 0
            }
            12 => {
                let s_idle1 = self.anim_start(12, 9);
                let side = usize::from(p.frame >= s_idle1);
                let lo = self.anim_start(12, if side == 0 { 8 } else { 11 });
                let hi = self.anim_start(12, if side == 0 { 5 } else { 10 });
                p.frame >= lo && p.frame < hi
            }
            42 => {
                let split = self.anim_start(42, 10);
                let side = usize::from(p.frame >= split);
                let lo = self.anim_start(42, if side == 0 { 9 } else { 14 });
                p.frame >= lo
            }
            _ => false,
        }
    }

    /// Live bounds matching `GET_LIMITS` (`src/search.c:9-16`) and `finish_part` (`src/clone.c:114-136`).
    pub fn part_neighbor_limits(&self, p: &Part) -> (i32, i32, i32, i32) {
        if self.use_default_bounds(p) {
            return (
                p.pos.0,
                p.pos.0 + p.default_size.0,
                p.pos.1,
                p.pos.1 + p.default_size.1,
            );
        }
        let fb = self.anim_frame_bounds(p.part_type, p.frame);
        let (sw, sh) = match p.part_type {
            8 | 10 | 76 => (0, 0),
            1 | 2 | 5 | 46 | 48 | 56 | 60 | 82 | 83 | 84 | 85 | 97 | 99 | 100 | 101 | 102
            | 111 | 112 | 113 | 118 | 121 | 122 | 123 | 124 | 125 | 126 | 127 | 203 | 205
            | 271 | 280 => {
                if p.default_size.0 > 0 || p.default_size.1 > 0 {
                    p.default_size
                } else {
                    p.size
                }
            }
            _ => fb.map(|(_, _, w, h)| (w, h)).unwrap_or(p.size),
        };
        let ext = if matches!(p.part_type, 4 | 7 | 57 | 58 | 71 | 88) {
            (sw, sh)
        } else {
            p.extent
        };
        let (mut dx, mut dy) = p.pos;
        if self.anim_count(p.part_type) > 0 {
            if let Some((rx, ry, _, _)) = fb {
                dx += if (p.flags2 & 0x10) != 0 {
                    ext.0 - rx - sw
                } else {
                    rx
                };
                dy += if (p.flags2 & 0x20) != 0 {
                    ext.1 - ry - sh
                } else {
                    ry
                };
            }
        }
        (dx, dx + sw, dy, dy + sh)
    }

    /// Ported verbatim from `src/search.c:find_neighbors`.
    /// Returns `(neighbor_id, separation_x, separation_y)` in DOS head-inserted order.
    pub fn find_neighbors(
        &self,
        id: PartId,
        list_mask: u16,
        left: i32,
        right: i32,
        top: i32,
        bottom: i32,
    ) -> Vec<(PartId, i32, i32)> {
        let Some(p) = self.part(id) else {
            return Vec::new();
        };
        let (l, r, t, b) = self.part_neighbor_limits(p);
        let check_static = (list_mask & 0x2000) != 0;
        let check_dyn = (list_mask & 0x1000) != 0;
        let iter_static = self.static_ids.iter().filter(|_| check_static);
        let iter_dyn = self.dynamic_ids.iter().filter(|_| check_dyn);
        let mut out = Vec::new();
        for &qid in iter_static.chain(iter_dyn) {
            if qid == id {
                continue;
            }
            let Some(q) = self.part(qid) else {
                continue;
            };
            if (q.flags2 & 0x2000) != 0 || (q.flags3 & 0x4000) != 0 {
                continue;
            }
            if matches!(q.part_type, 8 | 10 | 76 | 49) {
                continue;
            }
            let (ql, qr, qt, qb) = self.part_neighbor_limits(q);
            let mut dx = qr - l;
            if dx < left {
                continue;
            }
            let low = if dx >= 0 { -1 } else { dx };
            let dist_x = ql - r;
            if dist_x > right {
                continue;
            }
            let high = if dist_x <= 0 { 1 } else { dist_x };
            dx = if dist_x.abs() < dx.abs() { high } else { low };

            let mut dy = qb - t;
            if dy < top {
                continue;
            }
            let low = if dy >= 0 { -1 } else { dy };
            let dist_y = qt - b;
            if dist_y > bottom {
                continue;
            }
            let high = if dist_y <= 0 { 1 } else { dist_y };
            dy = if dist_y.abs() < dy.abs() { high } else { low };

            out.push((qid, dx, dy));
        }
        out.reverse();
        out
    }

    /// Refresh runtime `size` (and `extent`/`default_size` for animated types) matching `src/clone.c:size_part`.
    pub fn refresh_part_size(&mut self, id: PartId) {
        let (ptype, frame) = match self.part(id) {
            Some(p) => (p.part_type, p.frame),
            None => return,
        };
        match ptype {
            8 | 10 | 76 => {
                if let Some(p) = self.part_mut(id) {
                    p.size = (0, 0);
                    p.extent = (0, 0);
                }
            }
            1 | 2 | 5 | 46 | 48 | 56 | 60 | 82 | 83 | 84 | 85 | 97 | 99 | 100 | 101 | 102
            | 111 | 112 | 113 | 118 | 121 | 122 | 123 | 124 | 125 | 126 | 127 | 203 | 205
            | 271 | 280 => {}
            4 | 7 | 57 | 58 | 71 | 88 => {
                if let Some((_, _, w, h)) = self.anim_frame_bounds(ptype, frame) {
                    if let Some(p) = self.part_mut(id) {
                        p.size = (w, h);
                        p.extent = (w, h);
                        p.default_size = (w, h);
                    }
                }
            }
            _ => {
                if let Some((_, _, w, h)) = self.anim_frame_bounds(ptype, frame) {
                    if let Some(p) = self.part_mut(id) {
                        p.size = (w, h);
                    }
                }
            }
        }
    }

    pub fn find_in_box(
        &self,
        exclude: Option<PartId>,
        list_mask: u16,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
    ) -> Vec<PartId> {
        let mut out = Vec::new();
        let check_static = (list_mask & 0x2000) != 0;
        let check_dyn = (list_mask & 0x1000) != 0;
        let iter_static = self.static_ids.iter().filter(|_| check_static);
        let iter_dyn = self.dynamic_ids.iter().filter(|_| check_dyn);
        for &id in iter_static.chain(iter_dyn) {
            if Some(id) == exclude {
                continue;
            }
            if let Some(p) = self.part(id) {
                if (p.flags2 & 0x2000) != 0 || (p.flags3 & 0x4000) != 0 {
                    continue;
                }
                if matches!(p.part_type, 8 | 10 | 76 | 49) {
                    continue;
                }
                let px0 = p.pos.0;
                let py0 = p.pos.1;
                let px1 = px0 + p.default_size.0;
                let py1 = py0 + p.default_size.1;
                if px0 < x1 && px1 > x0 && py0 < y1 && py1 > y0 {
                    out.push(id);
                }
            }
        }
        out.reverse();
        out
    }

    pub fn rand_u16(&mut self) -> u16 {
        self.rng_state = self.rng_state.wrapping_mul(1103515245).wrapping_add(12345);
        ((self.rng_state >> 16) & 0xFFFF) as u16
    }

    pub fn clear(&mut self) {
        self.parts.clear();
        self.static_ids.clear();
        self.dynamic_ids.clear();
        self.goals.clear();
        self.goals_enabled = 0;
        self.goal_delay = 0;
        self.goal_ticks = 0;
        self.hints.clear();
        self.bin_slots.clear();
        self.running = false;
        self.run_frames = 0;
        self.goal_status = 0;
        self.snapshot = None;
        self.history.clear();
        self.force_queue.clear();
        self.next_id = 0;
    }

    /// Ported from `src/history.c:recycle_forces`.
    pub fn recycle_forces(&mut self) {
        self.force_queue.clear();
    }

    /// Ported from `src/history.c:can_pull`.
    pub fn can_pull(&mut self, target: PartId, force: i32) -> bool {
        if self.force_queue.iter().any(|&(id, f)| id == target && f >= force) {
            return false;
        }
        let pos = self
            .force_queue
            .iter()
            .position(|&(_, f)| f <= force)
            .unwrap_or(self.force_queue.len());
        self.force_queue.insert(pos, (target, force));
        true
    }

    /// Sync the canonical `RopeState` stored on `owner_id` to every pulley and endpoint referencing it.
    pub fn sync_rope_state(&mut self, owner_id: PartId) {
        let Some(rope) = self.part(owner_id).and_then(|o| o.ropes[0].clone()) else {
            return;
        };
        for p in &mut self.parts {
            for slot in 0..2 {
                if p.ropes[slot].as_ref().map(|r| r.owner == owner_id).unwrap_or(false) {
                    p.ropes[slot] = Some(rope.clone());
                }
            }
        }
    }

    /// Select the correct mirrored/unmirrored outline from `shared_outlines` (`src/partload.c`).
    pub fn set_part_outline(&mut self, id: PartId, raw_frame: usize) {
        let (ptype, flags2) = match self.part(id) {
            Some(p) => (p.part_type, p.flags2),
            None => return,
        };
        let mt = mapped_type(ptype);
        let td = &self.part_types[mt];
        if td.shared_outlines.is_empty() {
            return;
        }
        let orig_f = td.orig_frame_count.max(1);
        let fi = raw_frame.min(orig_f - 1);
        let has_mx = (td.par_options & 8) != 0;
        let has_my = (td.par_options & 16) != 0;
        let mx = has_mx && (flags2 & 0x10) != 0;
        let my = has_my && (flags2 & 0x20) != 0;
        let block = match (mx, my) {
            (false, false) => 0,
            (true, false) => 1,
            (false, true) => 1 + usize::from(has_mx),
            (true, true) => 1 + usize::from(has_mx) + usize::from(has_my),
        };
        let idx = block * orig_f + fi;
        let outline = td
            .shared_outlines
            .get(idx)
            .or_else(|| td.shared_outlines.get(fi))
            .or_else(|| td.shared_outlines.first());
        let verts: Option<Vec<Vertex>> = outline.map(|ol| {
            ol.iter()
                .map(|v| Vertex {
                    x: v.x as i32,
                    y: v.y as i32,
                    angle: v.angle as i32,
                })
                .collect()
        });
        if let (Some(vs), Some(p)) = (verts, self.part_mut(id)) {
            p.vertices = vs;
            p.recompute_vertex_angles();
        }
    }

    #[inline]
    pub fn part(&self, id: PartId) -> Option<&Part> {
        self.parts.iter().find(|p| p.id == id)
    }

    #[inline]
    pub fn part_mut(&mut self, id: PartId) -> Option<&mut Part> {
        self.parts.iter_mut().find(|p| p.id == id)
    }

    #[inline]
    pub fn part_index(&self, id: PartId) -> Option<usize> {
        self.parts.iter().position(|p| p.id == id)
    }

    /// Load a parsed `.LEV` file into the simulation world.
    /// `puzzle_mode = true` moves unlocked parts (`!(flags3 & 0x40)`) into the parts bin,
    /// matching `src/level.c:setup_puzzle`.
    pub fn load_level(
        &mut self,
        level: &LevelData,
        anims: &HashMap<u16, AnimAsset>,
        puzzle_mode: bool,
    ) {
        let mode = if puzzle_mode {
            LevelLoadMode::Puzzle
        } else {
            LevelLoadMode::Workshop
        };
        self.load_level_with_mode(level, anims, mode);
    }

    /// Load a parsed `.LEV` file using DOS `mode == 9` semantics (`src/level.c:516`):
    /// solution parts (`!(flags3 & 0x0140)`) stay unlocked on the playfield, locked parts
    /// (`flags3 & 0x0040`) stay locked, and extra/decoy parts (`(flags3 & 0x0100) != 0 &&
    /// (flags3 & 0x0040) == 0`) are moved to the parts bin.
    pub fn load_level_solution(&mut self, level: &LevelData, anims: &HashMap<u16, AnimAsset>) {
        self.load_level_with_mode(level, anims, LevelLoadMode::Solution);
    }

    fn move_parts_to_bin(&mut self, mut to_bin: Vec<PartId>) {
        // Expand `22` / `55` pairs so both halves always move together (`src/level.c:556`, `src/tools.c:596-612`).
        let mut extra_paired: Vec<PartId> = Vec::new();
        for &id in &to_bin {
            if let Some(p) = self.part(id) {
                if matches!(p.part_type, 22 | 55) {
                    if let Some(partner_id) = p.links[1] {
                        if !to_bin.contains(&partner_id) && !extra_paired.contains(&partner_id) {
                            extra_paired.push(partner_id);
                        }
                    }
                }
            }
        }
        to_bin.extend(extra_paired);

        // If any pulley is unlocked, also remove the rope attached to it (`src/level.c:518-537`).
        let mut extra_ropes: Vec<PartId> = Vec::new();
        for &id in &to_bin {
            if let Some(p) = self.part(id) {
                if p.part_type == PULLEY {
                    if let Some(r) = &p.ropes[1] {
                        if !to_bin.contains(&r.owner) && !extra_ropes.contains(&r.owner) {
                            extra_ropes.push(r.owner);
                        }
                    }
                }
            }
        }
        to_bin.extend(extra_ropes);

        // Also remove any belt/rope referencing an unlocked part going to the bin.
        let mut dangling: Vec<PartId> = Vec::new();
        for p in &self.parts {
            if to_bin.contains(&p.id) {
                continue;
            }
            if p.part_type == BELT {
                if let Some(b) = &p.belt {
                    if b.first.map(|f| to_bin.contains(&f)).unwrap_or(false)
                        || b.last.map(|l| to_bin.contains(&l)).unwrap_or(false)
                    {
                        dangling.push(p.id);
                    }
                }
            } else if matches!(p.part_type, ROPE | 76) {
                if let Some(r) = &p.ropes[0] {
                    if r.first.map(|f| to_bin.contains(&f)).unwrap_or(false)
                        || r.last.map(|l| to_bin.contains(&l)).unwrap_or(false)
                    {
                        dangling.push(p.id);
                    }
                }
            }
        }
        to_bin.extend(dangling);

        for id in to_bin {
            self.return_part_to_bin(id);
        }
    }

    fn load_level_with_mode(
        &mut self,
        level: &LevelData,
        anims: &HashMap<u16, AnimAsset>,
        mode: LevelLoadMode,
    ) {
        self.clear();
        self.set_anim_meta(anims);
        self.workshop_mode = mode == LevelLoadMode::Workshop;
        self.name = level.name.clone();
        self.goal_text = level.goal.clone();
        self.air_density = level.air_density as i32;
        self.gravity = level.gravity as i32;
        self.sound_id = level.sound_id as i32;
        self.player_color = if (1..=15).contains(&level.player_color) {
            level.player_color
        } else {
            3
        };
        self.pick_background = false;
        self.show_background = true;
        self.hints = level
            .hints
            .iter()
            .filter(|h| !h.text.is_empty())
            .map(|h| Hint {
                x: h.x as i32,
                y: h.y as i32,
                direction: h.direction as i32,
                text: h.text.clone(),
            })
            .collect();

        physics::update_part_forces(self);

        let total = level.static_parts.len() + level.bin_parts.len();
        let mut id_table: Vec<PartId> = Vec::with_capacity(total);
        for _ in 0..total {
            let id = self.next_id;
            self.next_id += 1;
            id_table.push(id);
            self.parts.push(Part {
                id,
                ..Default::default()
            });
        }

        let resolve = |num: i16| -> Option<PartId> {
            if num < 0 {
                None
            } else {
                id_table.get(num as usize).copied()
            }
        };

        for (i, rec) in level.static_parts.iter().enumerate() {
            let id = id_table[i];
            self.init_part_from_record(id, rec, &resolve);
            if let Some(p) = self.part_mut(id) {
                p.flags = (p.flags & !0x3800) | 0x2000;
            }
            self.static_ids.push(id);
        }
        let base_b = level.static_parts.len();
        for (i, rec) in level.bin_parts.iter().enumerate() {
            let id = id_table[base_b + i];
            self.init_part_from_record(id, rec, &resolve);
            if let Some(p) = self.part_mut(id) {
                p.flags = (p.flags & !0x3800) | 0x1000;
            }
            self.dynamic_ids.push(id);
        }

        // Wire endpoint rope references matching `src/level.c:183-184`.
        let rope_links: Vec<(PartId, u8, PartId, u8, RopeState)> = self
            .parts
            .iter()
            .filter_map(|p| {
                if !matches!(p.part_type, ROPE | 76) {
                    return None;
                }
                let r = p.ropes[0].as_ref()?;
                Some((r.first?, r.first_slot, r.last?, r.last_slot, r.clone()))
            })
            .collect();
        for (fid, fslot, lid, lslot, rstate) in rope_links {
            if let Some(fp) = self.part_mut(fid) {
                let s = (fslot as usize).min(1);
                fp.ropes[s] = Some(rstate.clone());
            }
            if let Some(lp) = self.part_mut(lid) {
                let s = (lslot as usize).min(1);
                lp.ropes[s] = Some(rstate);
            }
        }

        // Resolve pulley secondary ropes (`links[0]` chain -> `ropes[1]`).
        for (i, rec) in level
            .static_parts
            .iter()
            .chain(level.bin_parts.iter())
            .enumerate()
        {
            if rec.part_type == PULLEY {
                if let Some(q_id) = resolve(rec.pulley_link) {
                    let q_rope = self.part(q_id).and_then(|q| q.ropes[0].clone());
                    if let Some(p) = self.part_mut(id_table[i]) {
                        p.ropes[1] = q_rope;
                    }
                }
            }
        }

        // Resolve appliance socket slot indices from loaded outlet `links[4..6]`.
        let outlet_sockets: Vec<(PartId, u8, PartId)> = self
            .parts
            .iter()
            .filter(|p| (p.flags3 & 2) != 0)
            .flat_map(|p| {
                let mut v = Vec::new();
                if let Some(t) = p.links[4] {
                    v.push((p.id, 0u8, t));
                }
                if let Some(t) = p.links[5] {
                    v.push((p.id, 1u8, t));
                }
                v
            })
            .collect();
        for (outlet_id, slot, app_id) in outlet_sockets {
            if let Some(app) = self.part_mut(app_id) {
                app.socket = slot;
                app.links[4] = Some(outlet_id);
            }
        }

        // Reset outlines and animations for all loaded parts.
        let all_ids: Vec<PartId> = id_table.clone();
        for id in all_ids {
            self.reset_part(id, anims);
        }

        // Load goals.
        self.goals_enabled = level.goals_enabled;
        self.goal_delay = level.goal_delay as u32;
        for g in &level.goals {
            if g.part_index >= 0 {
                if let Some(pid) = resolve(g.part_index) {
                    let ptype = self.part(pid).map(|p| p.part_type).unwrap_or(0);
                    self.goals.push(Goal {
                        part_id: Some(pid),
                        part_type: ptype,
                        first: g.first as i32,
                        last: g.last as i32,
                        count: g.count as i32,
                        x: g.x as i32,
                        y: g.y as i32,
                        w: g.w as i32,
                        h: g.h as i32,
                    });
                }
            }
        }

        // Separate unlocked/decoy parts into the parts bin (`src/level.c:setup_puzzle`).
        match mode {
            LevelLoadMode::Puzzle => {
                // First mark EVERY loaded part as locked (`0x8000`). All parts remaining on
                // the playfield keep this lock flag so players cannot move pre-placed parts.
                for p in &mut self.parts {
                    p.flags |= 0x8000;
                }
                let mut to_bin: Vec<PartId> = Vec::new();
                let all_ordered: Vec<PartId> = self
                    .static_ids
                    .iter()
                    .chain(self.dynamic_ids.iter())
                    .copied()
                    .collect();
                for id in &all_ordered {
                    let Some(p) = self.part(*id) else { continue };
                    if (p.flags3 & 0x0040) != 0 {
                        continue;
                    }
                    to_bin.push(*id);
                }
                self.move_parts_to_bin(to_bin);
            }
            LevelLoadMode::Solution => {
                for p in &mut self.parts {
                    p.flags |= 0x8000;
                }
                let mut to_bin: Vec<PartId> = Vec::new();
                let all_ordered: Vec<PartId> = self
                    .static_ids
                    .iter()
                    .chain(self.dynamic_ids.iter())
                    .copied()
                    .collect();
                for id in all_ordered {
                    let Some(p) = self.part(id) else { continue };
                    if (p.flags3 & 0x0140) == 0 {
                        if let Some(pm) = self.part_mut(id) {
                            pm.flags &= !0x8000;
                        }
                    } else if (p.flags3 & 0x0040) == 0 {
                        to_bin.push(id);
                    }
                }
                self.move_parts_to_bin(to_bin);
            }
            LevelLoadMode::Workshop => {
                // Workshop mode: unlock everything and provide full catalog bin.
                for p in &mut self.parts {
                    p.flags &= !0x8000;
                }
                self.rebuild_workshop_bin();
            }
        }

        // Update gear meshing, belts, ropes, and laser beams.
        super::behaviors::reset_all_links(self);
        super::belts_ropes::update_all_belts_and_ropes(self);
    }

    fn init_part_from_record(
        &mut self,
        id: PartId,
        rec: &PartRecord,
        resolve: &impl Fn(i16) -> Option<PartId>,
    ) {
        let mt = mapped_type(rec.part_type);
        let td = self.part_types[mt].clone();
        let p = match self.part_mut(id) {
            Some(p) => p,
            None => return,
        };
        p.part_type = rec.part_type;
        p.flags = td.desc.flags | rec.flags;
        p.flags2 = td.desc.flags2 | rec.flags2;
        p.flags3 = td.desc.flags3 | rec.flags3;
        p.saved_flags2 = p.flags2;
        p.saved_frame = rec.saved_frame as i32;
        p.frame = p.saved_frame;
        p.prev_frame = p.saved_frame;
        p.saved_state = rec.saved_state as i32;
        p.state = p.saved_state;
        p.size = (rec.size.0 as i32, rec.size.1 as i32);
        p.default_size = (rec.default_size.0 as i32, rec.default_size.1 as i32);
        if p.default_size.0 == 0 && p.default_size.1 == 0 {
            if p.size.0 != 0 || p.size.1 != 0 {
                p.default_size = p.size;
            } else {
                p.default_size = (td.desc.size.0 as i32, td.desc.size.1 as i32);
            }
        }
        if p.size.0 == 0 && p.size.1 == 0 {
            p.size = p.default_size;
        }
        p.saved_pos = (rec.saved_pos.0 as i32, rec.saved_pos.1 as i32);
        p.pos = p.saved_pos;
        p.prev_pos = p.saved_pos;
        p.sync_fixed_from_pos();
        p.span_a[0] = rec.span_a0 as i32;
        p.hub = (rec.hub.0 as i32, rec.hub.1 as i32);
        p.radius = rec.radius as i32;
        p.mass = td.mass;
        p.extent = if td.extent.0 > 0 || td.extent.1 > 0 {
            td.extent
        } else {
            p.default_size
        };
        p.anchors = [
            (rec.anchors[0].0 as i32, rec.anchors[0].1 as i32),
            (rec.anchors[1].0 as i32, rec.anchors[1].1 as i32),
        ];

        if let Some(b) = &rec.belt {
            p.belt = Some(BeltState {
                owner: id,
                first: resolve(b.first),
                last: resolve(b.last),
                ends: [(0, 0); 4],
            });
        }
        for i in 0..2 {
            if let Some(r) = &rec.ropes[i] {
                p.ropes[i] = Some(RopeState {
                    owner: id,
                    first: resolve(r.first),
                    last: resolve(r.last),
                    saved_first: resolve(r.first),
                    saved_last: resolve(r.last),
                    first_slot: r.first_slot,
                    last_slot: r.last_slot,
                    length: 0,
                    slack: 0,
                    ends: [(0, 0); 2],
                });
            }
        }
        p.links[0] = resolve(rec.paths[0]);
        p.links[1] = resolve(rec.paths[1]);
        p.links[2] = p.links[0];
        p.links[3] = p.links[1];
        p.links[4] = resolve(rec.links45[0]);
        p.links[5] = resolve(rec.links45[1]);

        if rec.part_type == MATERIAL {
            if let Some(m) = &rec.material {
                p.material = Some(MaterialState {
                    density: m.density as i32,
                    bounce: m.bounce as i32,
                    friction: m.friction as i32,
                    acceleration: m.acceleration as i32,
                });
                p.mass = m.mass as i32;
            } else {
                p.material = Some(MaterialState {
                    density: td.density,
                    bounce: td.bounce,
                    friction: td.friction,
                    acceleration: td.acceleration,
                });
            }
        }
    }

    /// Ported from `src/clone.c:138-264` (`size_part`).
    pub fn size_part(&mut self, id: PartId, anims: &HashMap<u16, AnimAsset>) {
        let (ptype, frame, flags3) = match self.part(id) {
            Some(p) => (p.part_type, p.frame, p.flags3),
            None => return,
        };
        let mt = mapped_type(ptype);
        let td_extent = self.part_types[mt].extent;
        let td_size = (
            self.part_types[mt].desc.size.0 as i32,
            self.part_types[mt].desc.size.1 as i32,
        );
        match ptype {
            // Empty (connector) parts.
            8 | 10 | 76 => {
                if let Some(p) = self.part_mut(id) {
                    p.size = (0, 0);
                    p.extent = (0, 0);
                }
            }
            // Fixed-size parts (keep `default_size` and mirror it into `extent`).
            1 | 2 | 5 | 46 | 48 | 56 | 60 | 82 | 83 | 84 | 85 | 97 | 99 | 100 | 101 | 102
            | 111 | 112 | 113 | 118 | 121 | 122 | 123 | 124 | 125 | 126 | 127 | 203 | 205
            | 271 | 280 => {
                if let Some(p) = self.part_mut(id) {
                    if p.default_size.0 > 0 || p.default_size.1 > 0 {
                        p.size = p.default_size;
                    } else if p.size.0 > 0 || p.size.1 > 0 {
                        p.default_size = p.size;
                    }
                    p.extent = p.size;
                }
            }
            // Animated parts (size, extent, and default_size all track the current frame bounds).
            4 | 7 | 57 | 58 | 71 | 88 => {
                if let Some(anim) = anims.get(&ptype) {
                    let idx = (frame.max(0) as usize).min(anim.count().saturating_sub(1));
                    if let Some((_, _, w, h)) = anim.anim_bounds(idx) {
                        if let Some(p) = self.part_mut(id) {
                            p.size = (w, h);
                            p.extent = (w, h);
                            p.default_size = (w, h);
                        }
                    }
                }
            }
            // Normal parts.
            _ => {
                if let Some(anim) = anims.get(&ptype) {
                    let idx = (frame.max(0) as usize).min(anim.count().saturating_sub(1));
                    if let Some((_, _, w, h)) = anim.anim_bounds(idx) {
                        if let Some(p) = self.part_mut(id) {
                            p.size = (w, h);
                            p.extent = if (flags3 & 0x1000) != 0 {
                                (w, h)
                            } else if td_extent.0 > 0 || td_extent.1 > 0 {
                                td_extent
                            } else {
                                (w, h)
                            };
                            p.default_size = if td_size.0 != 0 || td_size.1 != 0 {
                                td_size
                            } else {
                                p.extent
                            };
                        }
                    }
                }
            }
        }
    }

    /// Initialize part vertices and type-specific runtime state.
    pub fn reset_part(&mut self, id: PartId, anims: &HashMap<u16, AnimAsset>) {
        self.size_part(id, anims);
        let ptype = match self.part(id) {
            Some(p) => p.part_type,
            None => return,
        };
        let mt = mapped_type(ptype);
        let td = self.part_types[mt].clone();
        let (size, _flags2, frame) = {
            let p = self.part(id).unwrap();
            (p.size, p.flags2, p.frame)
        };

        if !td.shared_outlines.is_empty() {
            if ptype == 47 {
                // Curved Pipe (`src/behavior/type47.c:reset_47`): 4 outlines indexed directly by `frame`.
                let fidx = (frame.clamp(0, 3) as usize).min(td.shared_outlines.len() - 1);
                let verts: Vec<Vertex> = td.shared_outlines[fidx]
                    .iter()
                    .map(|v| Vertex {
                        x: v.x as i32,
                        y: v.y as i32,
                        angle: v.angle as i32,
                    })
                    .collect();
                if let Some(p) = self.part_mut(id) {
                    p.vertices = verts;
                    p.recompute_vertex_angles();
                }
            } else {
                let outline_frame = match ptype {
                    2 | 99 | 100 | 101 | 102 | 126 => frame.max(0) as usize,
                    5 => ((size.0 - 32) / 16).clamp(0, 4) as usize,
                    21 => usize::from(frame >= 4),
                    22 => usize::from(frame != 0),
                    71 => self.part(id).map(|p| p.saved_frame.max(0) as usize).unwrap_or(0),
                    88 => usize::from(frame >= self.anim_start(88, 21).max(1)),
                    95 => {
                        let mf = super::behaviors::mixer_idle_frames(self);
                        mf.iter().position(|&s| s == frame).unwrap_or(0)
                    }
                    117 => (frame / 7).clamp(0, 7) as usize,
                    119 => frame.rem_euclid(8) as usize,
                    _ => frame.max(0) as usize,
                };
                self.set_part_outline(id, outline_frame);
            }
        } else if ptype == 118 {
            // Pool Wall (`src/rectvert.c:inset_vertices`): 4px/3px inset cushion edge.
            if let Some(p) = self.part_mut(id) {
                let w = p.size.0.max(1);
                let h = p.size.1.max(1);
                let (left, right, top, bottom) = if h > w {
                    if (p.flags2 & 0x20) != 0 {
                        (3, 1, 0, 1)
                    } else {
                        (0, 4, 0, 1)
                    }
                } else if (p.flags2 & 0x20) != 0 {
                    (0, 1, 3, 1)
                } else {
                    (0, 1, 0, 4)
                };
                p.vertices = vec![
                    Vertex { x: left, y: top, angle: 0 },
                    Vertex { x: w - right, y: top, angle: 0 },
                    Vertex { x: w - right, y: h - bottom, angle: 0 },
                    Vertex { x: left, y: h - bottom, angle: 0 },
                ];
                p.recompute_vertex_angles();
            }
        } else if td.vertex_count == 4 || ptype == 97 {
            if let Some(p) = self.part_mut(id) {
                p.set_rect_vertices();
            }
        } else if let Some(p) = self.part_mut(id) {
            p.vertices.clear();
        }

        // Gear hub setup matching `src/gears.c:reset_gear`.
        if ptype == 14 {
            if let Some(p) = self.part_mut(id) {
                p.hub = (17, 17);
                p.radius = 5;
            }
        } else if ptype == 86 {
            if let Some(p) = self.part_mut(id) {
                p.hub = (8, 8);
                p.radius = 3;
            }
        } else if ptype == 87 {
            let (g, air) = physics::environment_forces(self.gravity, self.air_density);
            if let Some(p) = self.part_mut(id) {
                if let Some(m) = &mut p.material {
                    m.acceleration = physics::relative_acceleration(m.density, air, g);
                }
            }
        }
        // Apply per-part behavior reset (hubs, anchors, fuse contacts, socket frames).
        super::behaviors::reset_part_behavior(self, id);
    }

    pub fn take_editor_snapshot(&self, selected: Option<PartId>) -> EditorSnapshot {
        EditorSnapshot {
            parts: self.parts.clone(),
            static_ids: self.static_ids.clone(),
            dynamic_ids: self.dynamic_ids.clone(),
            bin_slots: self.bin_slots.clone(),
            goals: self.goals.clone(),
            goals_enabled: self.goals_enabled,
            goal_delay: self.goal_delay,
            gravity: self.gravity,
            air_density: self.air_density,
            player_color: self.player_color,
            pick_background: self.pick_background,
            show_background: self.show_background,
            next_id: self.next_id,
            selected,
        }
    }

    pub fn restore_editor_snapshot(&mut self, snap: &EditorSnapshot) -> Option<PartId> {
        self.parts = snap.parts.clone();
        self.static_ids = snap.static_ids.clone();
        self.dynamic_ids = snap.dynamic_ids.clone();
        self.bin_slots = snap.bin_slots.clone();
        self.goals = snap.goals.clone();
        self.goals_enabled = snap.goals_enabled;
        self.goal_delay = snap.goal_delay;
        self.gravity = snap.gravity;
        self.air_density = snap.air_density;
        self.player_color = snap.player_color;
        self.pick_background = snap.pick_background;
        self.show_background = snap.show_background;
        self.next_id = snap.next_id;
        physics::update_part_forces(self);
        super::behaviors::reset_all_links(self);
        super::belts_ropes::update_all_belts_and_ropes(self);
        snap.selected
    }

    /// Spawn a fresh unlocked part by canonical type (for Workshop catalog placement).
    pub fn spawn_part_by_type(
        &mut self,
        ptype: u16,
        x: i32,
        y: i32,
        anims: &HashMap<u16, AnimAsset>,
    ) -> PartId {
        let id = self.next_id;
        self.next_id += 1;
        let mt = mapped_type(ptype);
        let td = self.part_types[mt].clone();
        let sz = (
            td.desc.size.0.max(0) as i32,
            td.desc.size.1.max(0) as i32,
        );
        let default_size = (
            if sz.0 > 0 { sz.0 } else if td.extent.0 > 0 { td.extent.0 } else { 16 },
            if sz.1 > 0 { sz.1 } else if td.extent.1 > 0 { td.extent.1 } else { 16 },
        );
        let mut p = Part {
            id,
            part_type: ptype,
            flags: td.desc.flags & !0x8000,
            flags2: td.desc.flags2,
            flags3: td.desc.flags3 & !0x0140,
            pos: (x, y),
            prev_pos: (x, y),
            old_pos: (x, y),
            saved_pos: (x, y),
            size: default_size,
            default_size,
            extent: if td.extent.0 > 0 || td.extent.1 > 0 { td.extent } else { default_size },
            mass: td.mass,
            saved_flags2: td.desc.flags2,
            ..Default::default()
        };
        if ptype == BELT {
            p.belt = Some(BeltState {
                owner: id,
                first: None,
                last: None,
                ends: [(0, 0); 4],
            });
        } else if matches!(ptype, ROPE | 76) {
            p.ropes[0] = Some(RopeState {
                owner: id,
                first: None,
                last: None,
                saved_first: None,
                saved_last: None,
                first_slot: 0,
                last_slot: 0,
                length: 0,
                slack: 0,
                ends: [(0, 0); 2],
            });
        } else if ptype == MATERIAL {
            p.material = Some(MaterialState {
                density: td.density,
                bounce: td.bounce,
                friction: td.friction,
                acceleration: td.acceleration,
            });
        }
        p.sync_fixed_from_pos();
        let is_static = (p.flags & 0x4000) != 0;
        p.flags = (p.flags & !0x3800) | if is_static { 0x2000 } else { 0x1000 };
        self.parts.push(p);
        if is_static {
            self.static_ids.push(id);
        } else {
            self.dynamic_ids.push(id);
        }
        self.reset_part(id, anims);
        super::behaviors::reset_all_links(self);
        super::belts_ropes::update_all_belts_and_ropes(self);
        id
    }

    pub fn spawn_part_from_bin(
        &mut self,
        slot_index: usize,
        x: i32,
        y: i32,
        anims: &HashMap<u16, AnimAsset>,
    ) -> Option<PartId> {
        let slot = self.bin_slots.get_mut(slot_index)?;
        if slot.count <= 0 {
            return None;
        }
        let ptype = slot.part_type;
        let size = slot.size;
        let default_size = slot.default_size;
        let saved_frame = slot.saved_frame;
        let saved_flags2 = slot.saved_flags2;
        let reused_id = slot.saved_ids.pop();
        if !self.workshop_mode {
            slot.count -= 1;
            if slot.count == 0 {
                self.bin_slots.remove(slot_index);
            }
        }

        let id = reused_id.unwrap_or_else(|| {
            let id = self.next_id;
            self.next_id += 1;
            id
        });
        let mt = mapped_type(ptype);
        let td = self.part_types[mt].clone();
        let mut p = Part {
            id,
            part_type: ptype,
            flags: td.desc.flags & !0x8000,
            flags2: saved_flags2,
            flags3: td.desc.flags3 & !0x0140,
            frame: saved_frame,
            saved_frame,
            prev_frame: saved_frame,
            pos: (x, y),
            prev_pos: (x, y),
            saved_pos: (x, y),
            size,
            default_size,
            extent: if td.extent.0 > 0 || td.extent.1 > 0 {
                td.extent
            } else {
                default_size
            },
            mass: td.mass,
            saved_flags2,
            ..Default::default()
        };
        if ptype == BELT {
            p.belt = Some(BeltState {
                owner: id,
                first: None,
                last: None,
                ends: [(0, 0); 4],
            });
        } else if matches!(ptype, ROPE | 76) {
            p.ropes[0] = Some(RopeState {
                owner: id,
                first: None,
                last: None,
                saved_first: None,
                saved_last: None,
                first_slot: 0,
                last_slot: 0,
                length: 0,
                slack: 0,
                ends: [(0, 0); 2],
            });
        } else if ptype == MATERIAL {
            p.material = Some(MaterialState {
                density: td.density,
                bounce: td.bounce,
                friction: td.friction,
                acceleration: td.acceleration,
            });
        }
        p.sync_fixed_from_pos();

        let is_static = (p.flags & 0x4000) != 0;
        p.flags = (p.flags & !0x3800) | if is_static { 0x2000 } else { 0x1000 };
        self.parts.push(p);
        if is_static {
            self.static_ids.push(id);
        } else {
            self.dynamic_ids.push(id);
        }
        self.reset_part(id, anims);
        super::behaviors::reset_all_links(self);
        super::belts_ropes::update_all_belts_and_ropes(self);
        Some(id)
    }

    pub fn return_part_to_bin(&mut self, id: PartId) {
        let p = match self.part_index(id) {
            Some(idx) => self.parts.remove(idx),
            None => return,
        };
        let paired_partner = if matches!(p.part_type, 22 | 55) {
            p.links[1]
        } else {
            None
        };
        self.static_ids.retain(|&x| x != id);
        self.dynamic_ids.retain(|&x| x != id);

        // Detach electrical sockets cleanly before removing.
        if (p.flags3 & 0x0003) != 0 {
            let affected_outlets: Vec<PartId> = self
                .parts
                .iter()
                .filter(|o| (o.flags3 & 2) != 0 && (o.links[4] == Some(id) || o.links[5] == Some(id)))
                .map(|o| o.id)
                .collect();
            for oid in affected_outlets {
                if let Some(o) = self.part_mut(oid) {
                    if o.links[4] == Some(id) { o.links[4] = None; }
                    if o.links[5] == Some(id) { o.links[5] = None; }
                }
                super::behaviors::reset_part_behavior(self, oid);
                if let Some(o) = self.part_mut(oid) {
                    o.saved_frame = o.frame;
                }
            }
        }
        // Clean up Belt (`8`) endpoint flags when removing a belt directly.
        if p.part_type == BELT {
            if let Some(b) = &p.belt {
                for ep_id in [b.first, b.last].into_iter().flatten() {
                    if let Some(ep) = self.part_mut(ep_id) {
                        ep.flags2 &= !2;
                        ep.saved_flags2 = ep.flags2;
                    }
                }
            }
        }
        // Clean up Rope (`10`/`76`) references on all endpoints and pulleys when removing a rope directly.
        if matches!(p.part_type, ROPE | 76) {
            for other in &mut self.parts {
                if other.part_type == 7 && other.ropes[1].as_ref().map(|r| r.owner) == Some(id) {
                    other.ropes[0] = None;
                    other.ropes[1] = None;
                    other.links[0] = None;
                    other.links[1] = None;
                    other.links[2] = None;
                    other.links[3] = None;
                    other.frame = 0;
                    other.saved_frame = 0;
                    continue;
                }
                for s in 0..2 {
                    if other.ropes[s].as_ref().map(|r| r.owner) == Some(id) {
                        other.ropes[s] = None;
                        other.links[s] = None;
                        other.links[s + 2] = None;
                    }
                }
            }
        }
        // Detach any belt or rope referencing this part (and remove orphaned belt/rope owners).
        let mut orphan_connectors: Vec<PartId> = Vec::new();
        if p.part_type == 7 {
            if let Some(r) = &p.ropes[1] {
                if r.owner != id && !orphan_connectors.contains(&r.owner) {
                    orphan_connectors.push(r.owner);
                }
            }
        }
        for other in &self.parts {
            if other.part_type == BELT {
                if let Some(b) = &other.belt {
                    if (b.first == Some(id) || b.last == Some(id)) && !orphan_connectors.contains(&other.id) {
                        orphan_connectors.push(other.id);
                    }
                }
            } else if matches!(other.part_type, ROPE | 76) {
                if let Some(r) = &other.ropes[0] {
                    if (r.first == Some(id) || r.last == Some(id)) && !orphan_connectors.contains(&other.id) {
                        orphan_connectors.push(other.id);
                    }
                }
            }
        }
        for other in &mut self.parts {
            if orphan_connectors.contains(&other.id) {
                continue;
            }
            if let Some(b) = &mut other.belt {
                if b.first == Some(id) { b.first = None; }
                if b.last == Some(id) { b.last = None; }
            }
            for r in other.ropes.iter_mut().flatten() {
                if r.first == Some(id) { r.first = None; }
                if r.last == Some(id) { r.last = None; }
            }
            for l in &mut other.links {
                if *l == Some(id) { *l = None; }
            }
        }
        // Recursively return orphaned belts/ropes (clears endpoint flags, slots, and pulleys).
        for cid in orphan_connectors {
            if cid != id && self.part(cid).is_some() {
                self.return_part_to_bin(cid);
            }
        }

        if !self.workshop_mode && p.part_type != 55 {
            let is_goal_part = self.goals.iter().any(|g| g.part_id == Some(id));
            if let Some(slot) = self.bin_slots.iter_mut().find(|s| s.part_type == p.part_type) {
                slot.count += 1;
                if is_goal_part {
                    slot.saved_ids.push(id);
                }
            } else {
                let d = &self.part_types[mapped_type(p.part_type)];
                let sz = if p.default_size.0 > 0 { p.default_size } else { (d.desc.size.0.max(16) as i32, d.desc.size.1.max(16) as i32) };
                self.bin_slots.push(BinSlot {
                    part_type: p.part_type,
                    count: 1,
                    size: sz,
                    default_size: sz,
                    saved_frame: 0,
                    saved_flags2: d.desc.flags2,
                    saved_ids: if is_goal_part { vec![id] } else { Vec::new() },
                });
            }
        }
        if let Some(partner_id) = paired_partner {
            if partner_id != id && self.part(partner_id).is_some() {
                self.return_part_to_bin(partner_id);
            }
        }
        super::behaviors::reset_all_links(self);
        super::belts_ropes::update_all_belts_and_ropes(self);
    }

    pub fn flip_part(&mut self, id: PartId, dir: u16, anims: &HashMap<u16, AnimAsset>) -> bool {
        let (ptype, flags) = match self.part(id) {
            Some(p) => (p.part_type, p.flags),
            None => return false,
        };
        let flip_mask = flags & 0x600;
        if (flags & 0x8000) != 0 || flip_mask == 0 || dir == 0 {
            return false;
        }
        let rotate_only = matches!(
            ptype,
            18 | 36 | 47 | 53 | 57 | 70 | 88 | 91 | 92 | 93 | 94 | 95 | 117 | 119
        );
        let effective_dir = if rotate_only {
            15
        } else if flip_mask == 0x400 {
            1
        } else if flip_mask == 0x200 {
            2
        } else {
            dir
        };
        let max_tries = if effective_dir == 15 { 8 } else { 1 };
        for _ in 0..max_tries {
            super::behaviors::flip_part_behavior(self, id, effective_dir);
            self.reset_part(id, anims);
            if ptype == 21 && !self.running {
                if let Some(p) = self.part_mut(id) {
                    p.saved_frame = p.frame;
                }
            }
            if effective_dir != 15 || !self.check_overlap(id) {
                break;
            }
        }
        super::behaviors::reset_all_links(self);
        super::belts_ropes::update_all_belts_and_ropes(self);
        true
    }

    /// Snap a world-space drag position to the authentic DOS TIM2 grid (`src/tools.c:436-464`).
    pub fn snap_part_pos(&self, ptype: u16, flags3: u16, wx: i32, wy: i32) -> (i32, i32) {
        if (flags3 & 8) != 0 {
            (wx, wy)
        } else if matches!(ptype, 3 | 14 | 86 | 139) {
            (wx & !7, wy & !7)
        } else {
            let oy = if matches!(ptype, 57 | 88 | 97 | 98) { 3 } else { 8 };
            ((wx & !15) + 8, (wy & !15) + oy)
        }
    }

    /// Edge-anchored resizing ported from `src/tools.c:646-822`, `src/rectvert.c:59-79`,
    /// `src/walls.c:23-28`, `src/behavior/type5.c:248-259`, and `src/behavior/type97.c:135-150`.
    pub fn resize_part_to_edge(
        &mut self,
        id: PartId,
        edge: ResizeEdge,
        target_coord: i32,
        anims: &HashMap<u16, AnimAsset>,
    ) -> bool {
        let (ptype, orig_pos, orig_size, orig_frame, flags, flags2) = match self.part(id) {
            Some(p) => (p.part_type, p.pos, p.size, p.frame, p.flags, p.flags2),
            None => return false,
        };
        if (flags & 0x8000) != 0 {
            return false;
        }
        let can_h = (flags2 & 0x80) != 0;
        let can_v = (flags2 & 0x100) != 0;
        if matches!(edge, ResizeEdge::Left | ResizeEdge::Right) && !can_h {
            return false;
        }
        if matches!(edge, ResizeEdge::Top | ResizeEdge::Bottom) && !can_v {
            return false;
        }
        let mt = mapped_type(ptype);
        let is_incline = matches!(ptype, 2 | 99 | 100 | 101 | 102 | 126);
        let is_conveyor = ptype == 5;
        let is_pipe97 = ptype == 97;
        let is_pool_wall = ptype == 118;
        let is_bg_rect = matches!(ptype, 111..=113 | 121..=124 | 127);
        let min_x = if is_conveyor {
            32
        } else if is_incline || is_bg_rect {
            16
        } else {
            self.part_types[mt].min_size.0.max(16)
        };
        let max_x = if is_conveyor {
            96
        } else if is_incline {
            64
        } else if is_bg_rect {
            512
        } else {
            self.part_types[mt].max_size.0.max(min_x)
        };
        let min_y = if is_pipe97 {
            38
        } else if is_pool_wall {
            32
        } else if is_bg_rect {
            16
        } else {
            self.part_types[mt].min_size.1.max(16)
        };
        let max_y = if is_bg_rect {
            384
        } else {
            self.part_types[mt].max_size.1.max(min_y)
        };

        let snapped_x = (target_coord & !15) + 8;
        let snapped_y = (target_coord & !15) + if is_pipe97 { 3 } else { 8 };

        let (mut new_pos, mut new_size) = (orig_pos, orig_size);
        match edge {
            ResizeEdge::Left => {
                let mut pos_x = snapped_x;
                let mut size_x = orig_size.0 + (orig_pos.0 - pos_x);
                if size_x > max_x {
                    pos_x += size_x - max_x;
                    size_x = max_x;
                } else if size_x < min_x {
                    pos_x -= min_x - size_x;
                    size_x = min_x;
                }
                new_pos.0 = pos_x;
                new_size.0 = size_x;
                if is_incline {
                    new_size.1 = 32;
                } else if is_pipe97 {
                    new_size.1 = 38;
                } else if is_pool_wall {
                    new_size.1 = 32;
                } else if !is_conveyor && !is_bg_rect {
                    new_size.1 = 16;
                }
            }
            ResizeEdge::Right => {
                let mut size_x = snapped_x - orig_pos.0;
                size_x = ((size_x + 8) / 16) * 16;
                size_x = size_x.clamp(min_x, max_x);
                new_size.0 = size_x;
                if is_incline {
                    new_size.1 = 32;
                } else if is_pipe97 {
                    new_size.1 = 38;
                } else if is_pool_wall {
                    new_size.1 = 32;
                } else if !is_conveyor && !is_bg_rect {
                    new_size.1 = 16;
                }
            }
            ResizeEdge::Top => {
                let mut pos_y = snapped_y;
                let mut size_y = orig_size.1 + (orig_pos.1 - pos_y);
                if size_y > max_y {
                    pos_y += size_y - max_y;
                    size_y = max_y;
                } else if size_y < min_y {
                    pos_y -= min_y - size_y;
                    size_y = min_y;
                }
                new_pos.1 = pos_y;
                new_size.1 = size_y;
                if is_pipe97 {
                    new_size.0 = 38;
                } else if is_pool_wall {
                    new_size.0 = 32;
                } else if !is_bg_rect {
                    new_size.0 = 16;
                }
            }
            ResizeEdge::Bottom => {
                let mut size_y = snapped_y - orig_pos.1;
                size_y = ((size_y + 8) / 16) * 16;
                size_y = size_y.clamp(min_y, max_y);
                new_size.1 = size_y;
                if is_pipe97 {
                    new_size.0 = 38;
                } else if is_pool_wall {
                    new_size.0 = 32;
                } else if !is_bg_rect {
                    new_size.0 = 16;
                }
            }
        }

        if new_pos == orig_pos && new_size == orig_size {
            return false;
        }

        // Apply candidate, stepping back in 16px increments if it overlaps another part (`src/tools.c:708-717`).
        loop {
            if let Some(p) = self.part_mut(id) {
                p.pos = new_pos;
                p.saved_pos = new_pos;
                p.sync_fixed_from_pos();
                p.size = new_size;
                p.default_size = new_size;
                p.extent = new_size;
                if is_incline {
                    let step = (new_size.0 / 16).clamp(1, 4);
                    p.frame = step - 1;
                    p.saved_frame = p.frame;
                } else if is_conveyor {
                    let idx = ((new_size.0 - 32) / 16).clamp(0, 4);
                    p.frame = idx * 5;
                    p.saved_frame = p.frame;
                }
            }
            self.reset_part(id, anims);
            if !self.check_overlap(id) {
                super::belts_ropes::update_all_belts_and_ropes(self);
                return true;
            }
            // Step back by 16px along the active axis.
            let mut backed_out = false;
            match edge {
                ResizeEdge::Left => {
                    new_pos.0 += 16;
                    new_size.0 -= 16;
                    if new_size.0 < min_x { backed_out = true; }
                    if is_incline { new_size.1 = 32; }
                }
                ResizeEdge::Right => {
                    new_size.0 -= 16;
                    if new_size.0 < min_x { backed_out = true; }
                    if is_incline { new_size.1 = 32; }
                }
                ResizeEdge::Top => {
                    new_pos.1 += 16;
                    new_size.1 -= 16;
                    if new_size.1 < min_y { backed_out = true; }
                }
                ResizeEdge::Bottom => {
                    new_size.1 -= 16;
                    if new_size.1 < min_y { backed_out = true; }
                }
            }
            if backed_out {
                if let Some(p) = self.part_mut(id) {
                    p.pos = orig_pos;
                    p.saved_pos = orig_pos;
                    p.sync_fixed_from_pos();
                    p.size = orig_size;
                    p.default_size = orig_size;
                    p.extent = orig_size;
                    p.frame = orig_frame;
                    p.saved_frame = orig_frame;
                }
                self.reset_part(id, anims);
                return false;
            }
        }
    }

    /// Keyboard grow/shrink (`+`/`-`) ported from `src/tools.c:521-550`.
    pub fn grow_or_shrink_part(
        &mut self,
        id: PartId,
        delta: i32,
        anims: &HashMap<u16, AnimAsset>,
    ) -> bool {
        let Some(p) = self.part(id) else { return false };
        if (p.flags & 0x8000) != 0 {
            return false;
        }
        let is_incline = matches!(p.part_type, 2 | 99 | 100 | 101 | 102 | 126);
        let horizontal = p.size.1 <= p.size.0 || is_incline || p.part_type == 5;
        if horizontal {
            self.resize_part_to_edge(id, ResizeEdge::Right, p.pos.0 + p.size.0 + delta, anims)
        } else {
            self.resize_part_to_edge(id, ResizeEdge::Bottom, p.pos.1 + p.size.1 + delta, anims)
        }
    }

    pub fn begin_run(&mut self) {
        if self.running {
            return;
        }
        // Snapshot current editor state so Stop restores it identically.
        self.snapshot = Some(SavedSnapshot {
            parts: self.parts.clone(),
            static_ids: self.static_ids.clone(),
            dynamic_ids: self.dynamic_ids.clone(),
            goals: self.goals.clone(),
            goals_enabled: self.goals_enabled,
            goal_delay: self.goal_delay,
        });
        self.history.clear();
        for p in &mut self.parts {
            p.saved_pos = p.pos;
            p.prev_pos = p.pos;
            p.old_pos = p.pos;
            p.saved_frame = p.frame;
            p.prev_frame = p.frame;
            p.old_frame = p.frame;
            p.saved_state = p.state;
            p.saved_flags2 = p.flags2;
            p.vel = (0, 0);
            p.sync_fixed_from_pos();
        }
        physics::update_part_forces(self);
        super::behaviors::reset_all_links(self);
        super::belts_ropes::update_all_belts_and_ropes(self);
        self.goal_ticks = 0;
        self.goal_status = 0;
        self.run_frames = 0;
        self.running = true;
    }

    pub fn end_run(&mut self) {
        if !self.running {
            return;
        }
        if let Some(snap) = self.snapshot.take() {
            self.parts = snap.parts;
            self.static_ids = snap.static_ids;
            self.dynamic_ids = snap.dynamic_ids;
            self.goals = snap.goals;
            self.goals_enabled = snap.goals_enabled;
            self.goal_delay = snap.goal_delay;
        }
        self.running = false;
        self.history.clear();
        self.goal_ticks = 0;
        self.goal_status = 0;
        self.run_frames = 0;
        self.sound_queue.push(SoundEvent::StopAll);
        super::behaviors::reset_all_links(self);
        super::belts_ropes::update_all_belts_and_ropes(self);
    }

    pub fn step(&mut self) {
        if !self.running {
            return;
        }
        // Record multi-frame rewind history every 4 ticks (`src/history.c:save_frame_history`).
        if self.run_frames % 4 == 0 {
            if self.history.len() >= 120 {
                self.history.remove(0);
            }
            self.history.push(SavedSnapshot {
                parts: self.parts.clone(),
                static_ids: self.static_ids.clone(),
                dynamic_ids: self.dynamic_ids.clone(),
                goals: self.goals.clone(),
                goals_enabled: self.goals_enabled,
                goal_delay: self.goal_delay,
            });
        }
        self.run_frames += 1;
        physics::step_machine(self);
    }

    pub fn can_rewind(&self) -> bool {
        self.running && !self.history.is_empty()
    }

    /// Restore machine state from multi-frame rewind buffer (`src/history.c:restore_machine`).
    pub fn rewind_steps(&mut self, steps: usize) -> bool {
        if !self.running || self.history.is_empty() {
            return false;
        }
        let target_idx = self.history.len().saturating_sub(steps.max(1));
        let snap = self.history.swap_remove(target_idx);
        self.history.truncate(target_idx);
        self.parts = snap.parts;
        self.static_ids = snap.static_ids;
        self.dynamic_ids = snap.dynamic_ids;
        self.goals = snap.goals;
        self.goals_enabled = snap.goals_enabled;
        self.goal_delay = snap.goal_delay;
        self.run_frames = (target_idx as u32) * 4;
        self.goal_status = 0;
        true
    }

    pub fn check_overlap(&self, id: PartId) -> bool {
        let p = match self.part(id) {
            Some(p) => p,
            None => return false,
        };
        if matches!(p.part_type, 8 | 10 | 76) || (p.flags3 & 0x1000) != 0 {
            return false;
        }
        let left = p.pos.0;
        let top = p.pos.1;
        let right = left + p.default_size.0;
        let bottom = top + p.default_size.1;
        for &oid in self.static_ids.iter().chain(self.dynamic_ids.iter()) {
            if oid == id {
                continue;
            }
            if let Some(o) = self.part(oid) {
                if physics::allow_overlap(p.part_type, o.part_type) {
                    continue;
                }
                if matches!(o.part_type, 8 | 10 | 76)
                    || (o.flags2 & 0x2000) != 0
                    || (o.flags3 & 0x5000) != 0
                {
                    continue;
                }
                let x1 = o.pos.0;
                let y1 = o.pos.1;
                let x2 = x1 + o.default_size.0;
                let y2 = y1 + o.default_size.1;
                if x1 < right && x2 > left && y1 < bottom && y2 > top {
                    if !p.vertices.is_empty() && !o.vertices.is_empty() {
                        if edges_cross(p, o) || contains_center(p, o) || contains_center(o, p) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    pub fn rebuild_workshop_bin(&mut self) {
        self.bin_slots.clear();
        if self.pick_background {
            let bg_types: &[u16] = &[
                110, 111, 112, 113, 114, 115, 121, 122, 123, 124, 127, 128, 129, 130, 131, 132,
                133, 134, 135, 140, 141, 142, 143, 144, 145, 146, 147,
            ];
            for &ty in bg_types {
                let d = &self.part_types[mapped_type(ty)];
                let sz = (d.desc.size.0.max(32) as i32, d.desc.size.1.max(32) as i32);
                self.bin_slots.push(BinSlot {
                    part_type: ty,
                    count: 99,
                    size: sz,
                    default_size: sz,
                    saved_frame: if ty == 127 { 5 } else { 0 },
                    saved_flags2: d.desc.flags2,
                    saved_ids: Vec::new(),
                });
            }
        } else {
            let palette_types: &[u16] = &[
                0, 9, 28, 44, 68, 87, 1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13, 14, 86, 15, 16, 17,
                18, 21, 22, 23, 24, 25, 26, 27, 29, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 42,
                45, 46, 47, 50, 51, 52, 57, 58, 62, 67, 70, 71, 72, 74, 76, 77, 78, 88, 91, 92,
                93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 108, 116, 117, 118, 120, 125, 126,
                136, 137, 138, 139, 148,
            ];
            for &ty in palette_types {
                // Filter seasonal holiday parts (`src/partbin.c:388-395`, `src/calendar.c:init_holidays`).
                match ty {
                    33 if !self.holiday_flags[0] => continue, // Valentine's
                    65 if !self.holiday_flags[1] => continue, // St. Patrick's
                    32 if !self.holiday_flags[2] => continue, // Halloween
                    34 if !self.holiday_flags[3] => continue, // Christmas
                    _ => {}
                }
                let d = &self.part_types[mapped_type(ty)];
                let sz = (d.desc.size.0.max(16) as i32, d.desc.size.1.max(16) as i32);
                self.bin_slots.push(BinSlot {
                    part_type: ty,
                    count: 99,
                    size: sz,
                    default_size: sz,
                    saved_frame: 0,
                    saved_flags2: d.desc.flags2,
                    saved_ids: Vec::new(),
                });
            }
        }
    }

    pub fn toggle_background_picker(&mut self) {
        if !self.workshop_mode {
            return;
        }
        self.pick_background = !self.pick_background;
        if self.pick_background {
            self.show_background = true;
        }
        self.rebuild_workshop_bin();
    }

    /// Move part to the front (drawn last) within its list (`src/tools.c:202-214`).
    pub fn bring_part_forward(&mut self, id: PartId) {
        if let Some(pos) = self.static_ids.iter().position(|&x| x == id) {
            let v = self.static_ids.remove(pos);
            self.static_ids.push(v);
        } else if let Some(pos) = self.dynamic_ids.iter().position(|&x| x == id) {
            let v = self.dynamic_ids.remove(pos);
            self.dynamic_ids.push(v);
        }
    }

    /// Move part to the back (drawn first) within its list (`src/tools.c:215-234`).
    pub fn send_part_backward(&mut self, id: PartId) {
        if let Some(pos) = self.static_ids.iter().position(|&x| x == id) {
            let v = self.static_ids.remove(pos);
            self.static_ids.insert(0, v);
        } else if let Some(pos) = self.dynamic_ids.iter().position(|&x| x == id) {
            let v = self.dynamic_ids.remove(pos);
            self.dynamic_ids.insert(0, v);
        }
    }

    pub fn hit_test(&self, wx: i32, wy: i32) -> Option<PartId> {
        // Check dynamic parts first (on top), then static.
        for &id in self.dynamic_ids.iter().rev().chain(self.static_ids.iter().rev()) {
            if let Some(p) = self.part(id) {
                if (p.flags2 & 0x2000) != 0 || (p.flags3 & 0x4000) != 0 {
                    continue;
                }
                if matches!(p.part_type, 8 | 10 | 76) {
                    continue;
                }
                let is_bg = (p.flags3 & 0x1000) != 0;
                if self.workshop_mode {
                    if self.pick_background != is_bg {
                        continue;
                    }
                } else if is_bg {
                    continue;
                }
                let (x0, y0, x1, y1) = p.bounds();
                if wx >= x0 && wx <= x1 && wy >= y0 && wy <= y1 {
                    return Some(id);
                }
            }
        }
        None
    }

    /// Hit-test visible parts matching `flags2_mask` (`4` for ropes, `1` for belts).
    /// Ported from `src/pick.c:57-58` (`pick_filter`), with a `±10 px` anchor/hub fallback so
    /// rope/belt endpoints remain easy to click even behind overlapping balls.
    pub fn hit_test_filtered(&self, wx: i32, wy: i32, flags2_mask: u16) -> Option<PartId> {
        let eligible = |p: &Part| -> bool {
            if (p.flags2 & 0x2000) != 0 || (p.flags3 & 0x4000) != 0 {
                return false;
            }
            if matches!(p.part_type, 8 | 10 | 76) || (p.flags2 & flags2_mask) == 0 {
                return false;
            }
            let is_bg = (p.flags3 & 0x1000) != 0;
            if self.workshop_mode {
                if self.pick_background != is_bg {
                    return false;
                }
            } else if is_bg {
                return false;
            }
            true
        };
        // Pass 1: exact bounding box match (dynamic parts first, matching z-order).
        for &id in self.dynamic_ids.iter().rev().chain(self.static_ids.iter().rev()) {
            if let Some(p) = self.part(id) {
                if !eligible(p) {
                    continue;
                }
                let (x0, y0, x1, y1) = p.bounds();
                if wx >= x0 && wx <= x1 && wy >= y0 && wy <= y1 {
                    return Some(id);
                }
            }
        }
        // Pass 2: anchor / hub proximity fallback within +-10 px.
        let mut best: Option<(i32, PartId)> = None;
        for &id in self.dynamic_ids.iter().rev().chain(self.static_ids.iter().rev()) {
            let Some(p) = self.part(id) else { continue };
            if !eligible(p) {
                continue;
            }
            if (flags2_mask & 4) != 0 {
                let slots = if super::belts_ropes::is_two_anchor_part(p) { 2 } else { 1 };
                for s in 0..slots {
                    let (ax, ay) = super::belts_ropes::rope_anchor_world_pos(p, s);
                    let dx = (wx - ax).abs();
                    let dy = (wy - ay).abs();
                    if dx <= 10 && dy <= 10 {
                        let d = dx + dy;
                        if best.map(|(bd, _)| d < bd).unwrap_or(true) {
                            best = Some((d, id));
                        }
                    }
                }
            } else if (flags2_mask & 1) != 0 {
                let hx = p.pos.0 + p.hub.0;
                let hy = p.pos.1 + p.hub.1;
                let r = p.radius.max(8) + 4;
                let dx = (wx - hx).abs();
                let dy = (wy - hy).abs();
                if dx <= r && dy <= r {
                    let d = dx + dy;
                    if best.map(|(bd, _)| d < bd).unwrap_or(true) {
                        best = Some((d, id));
                    }
                }
            }
        }
        best.map(|(_, id)| id)
    }

    /// Export current world into a DOS-compatible `.LEV` v`0x0113` `LevelData`
    /// (`src/level.c:write_level`).
    pub fn export_level_data(&self) -> LevelData {
        use crate::res::level::{BeltData, GoalData, HintData, MaterialData, RopeData, MAX_GOALS, MAX_HINTS};

        let mut id_to_idx: HashMap<PartId, i16> = HashMap::new();
        let mut idx = 0i16;
        for &id in &self.static_ids {
            id_to_idx.insert(id, idx);
            idx += 1;
        }
        for &id in &self.dynamic_ids {
            id_to_idx.insert(id, idx);
            idx += 1;
        }
        let resolve_idx = |opt: Option<PartId>| -> i16 {
            opt.and_then(|pid| id_to_idx.get(&pid).copied()).unwrap_or(-1)
        };

        let make_rec = |id: PartId| -> Option<PartRecord> {
            let p = self.part(id)?;
            let belt = if p.part_type == BELT {
                Some(BeltData {
                    first: resolve_idx(p.belt.as_ref().and_then(|b| b.first)),
                    last: resolve_idx(p.belt.as_ref().and_then(|b| b.last)),
                })
            } else {
                None
            };
            let rope0 = if matches!(p.part_type, ROPE | PULLEY | 76) {
                p.ropes[0].as_ref().map(|r| RopeData {
                    first: resolve_idx(r.first),
                    last: resolve_idx(r.last),
                    first_slot: r.first_slot,
                    last_slot: r.last_slot,
                })
            } else {
                None
            };
            let pulley_link = if p.part_type == PULLEY {
                p.ropes[1]
                    .as_ref()
                    .and_then(|r| id_to_idx.get(&r.owner).copied())
                    .unwrap_or(-1)
            } else {
                -1
            };
            let material = if p.part_type == MATERIAL {
                let m = p.material.unwrap_or_default();
                Some(MaterialData {
                    density: m.density as i16,
                    bounce: m.bounce as i16,
                    friction: m.friction as i16,
                    acceleration: m.acceleration as i16,
                    mass: p.mass as i16,
                    saved_frame: p.saved_frame as i16,
                })
            } else {
                None
            };
            Some(PartRecord {
                part_type: p.part_type,
                flags: p.flags & !0x8000,
                flags2: p.saved_flags2 & 0x0032,
                flags3: (p.flags3 & 0x1140) | if (p.flags3 & 0x1000) != 0 { 0x0040 } else { 0 },
                saved_frame: p.saved_frame as i16,
                saved_state: p.saved_state as i16,
                size: (p.size.0 as i16, p.size.1 as i16),
                default_size: (p.default_size.0 as i16, p.default_size.1 as i16),
                saved_pos: (p.pos.0 as i16, p.pos.1 as i16),
                span_a0: p.span_a[0] as i16,
                hub: (p.hub.0 as u8, p.hub.1 as u8),
                radius: p.radius as i16,
                belt,
                anchors: [
                    (p.anchors[0].0 as i8, p.anchors[0].1 as i8),
                    (p.anchors[1].0 as i8, p.anchors[1].1 as i8),
                ],
                ropes: [rope0, None],
                paths: [resolve_idx(p.links[0]), resolve_idx(p.links[1])],
                links45: [resolve_idx(p.links[4]), resolve_idx(p.links[5])],
                pulley_link,
                material,
            })
        };

        let static_parts: Vec<PartRecord> = self
            .static_ids
            .iter()
            .filter_map(|&id| make_rec(id))
            .collect();
        let bin_parts: Vec<PartRecord> = self
            .dynamic_ids
            .iter()
            .filter_map(|&id| make_rec(id))
            .collect();

        let mut hints = Vec::with_capacity(MAX_HINTS);
        for i in 0..MAX_HINTS {
            if let Some(h) = self.hints.get(i) {
                hints.push(HintData {
                    x: h.x as i16,
                    y: h.y as i16,
                    direction: h.direction as i16,
                    text: h.text.clone(),
                });
            } else {
                hints.push(HintData::default());
            }
        }

        let mut goals = Vec::with_capacity(MAX_GOALS);
        for g in self.goals.iter().take(MAX_GOALS) {
            goals.push(GoalData {
                part_index: resolve_idx(g.part_id),
                first: g.first as i16,
                last: g.last as i16,
                count: g.count as i16,
                x: g.x as i16,
                y: g.y as i16,
                w: g.w as i16,
                h: g.h as i16,
            });
        }

        LevelData {
            version: 0x0113,
            status_color: 15,
            player_color: if (1..=15).contains(&self.player_color) {
                self.player_color
            } else {
                3
            },
            name: self.name.clone(),
            goal: self.goal_text.clone(),
            hints,
            air_density: self.air_density as i16,
            gravity: self.gravity as i16,
            sound_id: self.sound_id as i16,
            static_parts,
            bin_parts,
            goals_enabled: self.goals_enabled,
            goals,
            goal_delay: self.goal_delay as u16,
        }
    }

    /// Toggle puzzle-lock (`flags3 & 0x40`) on a single part and its paired partner (`22`+`55`).
    pub fn toggle_part_lock(&mut self, id: PartId) -> bool {
        let partner = self.part(id).and_then(|p| {
            if matches!(p.part_type, 22 | 55) {
                p.links[1]
            } else {
                None
            }
        });
        let mut now_locked = false;
        if let Some(p) = self.part_mut(id) {
            p.flags3 ^= 0x0040;
            now_locked = (p.flags3 & 0x0040) != 0;
        }
        if let Some(pid) = partner {
            if let Some(q) = self.part_mut(pid) {
                if now_locked {
                    q.flags3 |= 0x0040;
                } else {
                    q.flags3 &= !0x0040;
                }
            }
        }
        now_locked
    }

    /// Lock all foreground parts (`flags3 |= 0x40`, `src/panel.c:273-305`).
    pub fn lock_all_parts(&mut self) -> usize {
        let mut count = 0;
        for p in &mut self.parts {
            if (p.flags3 & 0x1000) == 0 && (p.flags3 & 0x0040) == 0 {
                p.flags3 |= 0x0040;
                count += 1;
            }
        }
        count
    }

    /// Unlock all foreground parts (`flags3 &= !0x40`, `src/panel.c:307-335`).
    pub fn unlock_all_parts(&mut self) -> usize {
        let mut count = 0;
        for p in &mut self.parts {
            if (p.flags3 & 0x1000) == 0 && (p.flags3 & 0x0040) != 0 {
                p.flags3 &= !0x0040;
                count += 1;
            }
        }
        count
    }
}

/// Ported from `src/overlap.c:edges_cross`.
fn edges_cross(a: &Part, b: &Part) -> bool {
    let an = a.vertices.len();
    let bn = b.vertices.len();
    if an < 2 || bn < 2 {
        return false;
    }
    let (x1, y1) = a.pos;
    let (x2, y2) = b.pos;
    for i in 0..an {
        let inx = (i + 1) % an;
        let ax = x1 + a.vertices[i].x;
        let ay = y1 + a.vertices[i].y;
        let ax2 = x1 + a.vertices[inx].x;
        let ay2 = y1 + a.vertices[inx].y;
        let ea = super::trig::Edge {
            x1: 0,
            y1: 0,
            x2: ax2 - ax,
            y2: ay2 - ay,
        };
        for j in 0..bn {
            let jnx = (j + 1) % bn;
            let bx = x2 + b.vertices[j].x;
            let by = y2 + b.vertices[j].y;
            let bx2 = x2 + b.vertices[jnx].x;
            let by2 = y2 + b.vertices[jnx].y;
            let eb = super::trig::Edge {
                x1: bx - ax,
                y1: by - ay,
                x2: bx2 - ax,
                y2: by2 - ay,
            };
            if let Some((hx, hy)) = super::trig::intersect_edges(&ea, &eb) {
                if hy != ea.y2 || hx != ea.x2 {
                    return true;
                }
            }
        }
    }
    false
}

/// Ported from `src/overlap.c:contains_center`.
fn contains_center(p: &Part, shape: &Part) -> bool {
    if p.vertices.is_empty() || shape.vertices.is_empty() {
        return false;
    }
    let cx = p.pos.0 + p.extent.0 / 2;
    let cy = p.pos.1 + p.extent.1 / 2;
    let (mut above, mut left, mut below, mut right) = (false, false, false, false);
    let (x, y) = shape.pos;
    let n = shape.vertices.len();
    let mut end_x = x + shape.vertices[n - 1].x;
    let mut end_y = y + shape.vertices[n - 1].y;
    for v in &shape.vertices {
        let start_x = end_x;
        let start_y = end_y;
        end_x = x + v.x;
        end_y = y + v.y;
        let crosses_x = (start_x <= cx && end_x >= cx) || (end_x <= cx && start_x >= cx);
        let crosses_y = (start_y <= cy && end_y >= cy) || (end_y <= cy && start_y >= cy);
        if crosses_y || crosses_x {
            if crosses_x && !crosses_y {
                if cy >= start_y {
                    above = true;
                } else {
                    below = true;
                }
            }
            if crosses_y && !crosses_x {
                if cx >= start_x {
                    left = true;
                } else {
                    right = true;
                }
            }
            if crosses_y && crosses_x {
                let dx = (start_x - end_x) as i64;
                let dy = (start_y - end_y) as i64;
                let cx64 = cx as i64;
                let cy64 = cy as i64;
                let sx64 = start_x as i64;
                let sy64 = start_y as i64;
                if dx != 0 {
                    if (dy * cx64) / dx + sy64 - (dy * sx64) / dx < cy64 {
                        above = true;
                    } else {
                        below = true;
                    }
                }
                if dy != 0 {
                    if (dx * cy64) / dy + sx64 - (dx * sy64) / dy < cx64 {
                        left = true;
                    } else {
                        right = true;
                    }
                }
            }
        }
        if left && right && above && below {
            return true;
        }
    }
    false
}
