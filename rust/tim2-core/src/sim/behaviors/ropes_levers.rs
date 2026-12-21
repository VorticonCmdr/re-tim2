use super::super::belts_ropes::{init_rope_spans, rope_direction, update_all_belts_and_ropes};
use super::super::part::PartId;
use super::super::physics::resolve_motion;
use super::super::trig::{intersect_edges, Edge};
use super::super::world::SimWorld;
use crate::gfx::framebuffer::SoundEvent;

const EDGES_3: [Edge; 3] = [
    Edge { x1: 0, y1: 32, x2: 79, y2: 3 },
    Edge { x1: 0, y1: 17, x2: 79, y2: 17 },
    Edge { x1: 0, y1: 3, x2: 79, y2: 32 },
];

/// Ported from `src/behavior/type3.c:speed_for_mass_3`.
#[inline]
fn speed_for_mass_3(mass: i32) -> i32 {
    if mass < 2 {
        0x1C00
    } else if mass < 6 {
        0x1A00
    } else if mass < 10 {
        0x1800
    } else if mass < 21 {
        0x1600
    } else if mass < 121 {
        0x1400
    } else if mass < 151 {
        0x1200
    } else {
        0x1000
    }
}

/// Ported from `src/search.c:find_on_line`.
fn find_on_line(world: &SimWorld, teeter_id: PartId, line: &Edge) -> Vec<PartId> {
    let Some(tp) = world.part(teeter_id) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for &qid in &world.dynamic_ids {
        let Some(q) = world.part(qid) else { continue };
        if (q.flags2 & 0x2000) != 0 || (q.flags3 & 0x4000) != 0 || q.vertices.is_empty() {
            continue;
        }
        let n = q.vertices.len();
        let mut hit = false;
        for i in 0..n {
            let next = (i + 1) % n;
            let e = Edge {
                x1: q.pos.0 + q.vertices[i].x - tp.pos.0,
                y1: q.pos.1 + q.vertices[i].y - tp.pos.1,
                x2: q.pos.0 + q.vertices[next].x - tp.pos.0,
                y2: q.pos.1 + q.vertices[next].y - tp.pos.1,
            };
            if intersect_edges(line, &e).is_some() {
                hit = true;
                break;
            }
        }
        if hit {
            found.push(qid);
        }
    }
    found
}

/// Ported from `src/behavior/type3.c:helper_06bb`.
/// Returns `true` if any connected rope partner blocked the pull.
fn propagate_teeter_ropes(
    world: &mut SimWorld,
    from_id: PartId,
    teeter_id: PartId,
    dry_run: bool,
    force: i32,
) -> bool {
    let (flags2, state, ropes_info) = match world.part(teeter_id) {
        Some(t) => {
            if (t.flags2 & 0x200) != 0 {
                return true;
            }
            let rs = [
                t.ropes[0].as_ref().map(|r| (r.owner, r.first, r.last, r.first_slot, r.last_slot)),
                t.ropes[1].as_ref().map(|r| (r.owner, r.first, r.last, r.first_slot, r.last_slot)),
            ];
            (t.flags2, t.state, rs)
        }
        None => return false,
    };
    let _ = flags2;
    let mut blocked = false;
    for r_opt in ropes_info {
        if blocked {
            break;
        }
        let Some((owner, first, last, fslot, lslot)) = r_opt else {
            continue;
        };
        let other_opt = if first == Some(teeter_id) { last } else { first };
        let Some(other_id) = other_opt else { continue };
        if other_id == from_id {
            continue;
        }
        let (side, my_slot, other_slot) = if first == Some(teeter_id) {
            (0usize, fslot as i32, lslot as i32)
        } else {
            (1usize, lslot as i32, fslot as i32)
        };
        let reverse = (state > 0 && my_slot != 0) || (state <= 0 && my_slot == 0);
        let mut dir = rope_direction(world, owner, side, reverse);
        if dry_run {
            dir |= 0x8000;
        }
        blocked = super::on_pull_checked(world, teeter_id, other_id, other_slot, dir, 1000, force);
    }
    blocked
}

pub fn reset(world: &mut SimWorld, id: PartId, ptype: u16) {
    match ptype {
        // Tipsy Trailer (`3`) & Teeter-Totter (`139`) — `src/behavior/type3.c:reset_3`.
        3 | 139 => {
            let f = if let Some(p) = world.part_mut(id) {
                let f = p.frame.clamp(0, 2);
                match f {
                    0 => {
                        p.anchors[0] = (5, 26);
                        p.anchors[1] = (72, 2);
                    }
                    1 => {
                        p.anchors[0] = (6, 14);
                        p.anchors[1] = (76, 14);
                    }
                    _ => {
                        p.anchors[0] = (10, 2);
                        p.anchors[1] = (78, 26);
                    }
                }
                f
            } else {
                return;
            };
            world.set_part_outline(id, f as usize);
        }
        // Laundry Basket (`11` — `src/behavior/type11.c:reset_11`).
        11 => {
            if let Some(p) = world.part_mut(id) {
                p.anchors[0] = (31, 2);
            }
        }
        // Bucket (`17` — `src/behavior/type17.c:reset_17`).
        17 => {
            if let Some(p) = world.part_mut(id) {
                p.anchors[0] = (18, 1);
            }
        }
        // Leaky Bucket (`108` — `src/behavior/type108.c:reset_108`).
        108 => {
            const THRESHOLDS_108: [i32; 6] = [0, 99, 199, 299, 499, 800];
            const TAGS_108: [i32; 6] = [4, 5, 6, 7, 8, 9];
            let starts: [i32; 6] = TAGS_108.map(|t| world.anim_start(108, t));
            if let Some(p) = world.part_mut(id) {
                if p.frame == 0 {
                    p.frame = 1;
                    p.saved_frame = 1;
                }
                let mut matched = false;
                for i in 0..6 {
                    if p.frame == starts[i] {
                        p.span_b[0] = THRESHOLDS_108[i];
                        matched = true;
                    }
                }
                if !matched && p.span_b[0] == 0 && p.frame != starts[0] {
                    p.span_b[0] = 800;
                }
                p.anchors[0] = (16, 1);
            }
            world.set_part_outline(id, 0);
        }
        // Boat Cleat (`23` — `src/behavior/type23.c:8-10`).
        23 => {
            if let Some(p) = world.part_mut(id) {
                p.anchors[0] = (14, if (p.flags2 & 0x20) != 0 { 8 } else { 7 });
            }
        }
        // Peg (`72` — `src/behavior/type72.c:3-5,39-58`).
        72 => {
            const ANCHORS_72: [(i32, i32); 10] = [
                (13, 7), (13, 6), (13, 5), (12, 5), (11, 5),
                (2, 7), (2, 6), (2, 5), (3, 5), (4, 5),
            ];
            if let Some(p) = world.part_mut(id) {
                let fi = p.frame.clamp(0, 4) as usize;
                let off = if (p.flags2 & 0x10) != 0 { 5 } else { 0 };
                p.anchors[0] = ANCHORS_72[fi + off];
            }
        }
        // Hedge Trimmers (`37`) / Tin Snips (`77`) — `src/behavior/type37.c:reset_37`.
        37 | 77 => {
            let idle_end = if ptype == 37 {
                world.anim_start(37, 11)
            } else {
                0
            };
            let is_closed = match world.part(id) {
                Some(p) => {
                    if ptype == 37 {
                        p.frame > idle_end
                    } else {
                        p.frame != 0
                    }
                }
                None => return,
            };
            world.set_part_outline(id, usize::from(is_closed));
        }
        _ => {}
    }
}

pub fn on_collide(
    world: &mut SimWorld,
    mover_id: PartId,
    target_id: PartId,
    target_type: u16,
    _edge: i32,
    _impact_angle: i32,
) -> bool {
    match target_type {
        // Teeter-Totter (`3`, `139`) — `src/behavior/type3.c:collide_3`.
        3 | 139 => {
            let (mpos, mdef_w, mforce) = match world.part(mover_id) {
                Some(m) => (m.pos, m.default_size.0, m.force),
                None => return true,
            };
            let (tpos, tframe, tflags2) = match world.part(target_id) {
                Some(t) => (t.pos, t.frame, t.flags2),
                None => return true,
            };
            if (tflags2 & 0x200) != 0 {
                return true;
            }
            let edge = _edge;
            let desired = match edge {
                0 => {
                    let rel_x = (mpos.0 + (mdef_w >> 1)) - tpos.0;
                    if rel_x >= 0x2C {
                        if tframe != 2 { 1 } else { return true }
                    } else if rel_x <= 0x24 {
                        if tframe != 0 { -1 } else { return true }
                    } else {
                        return true;
                    }
                }
                2 => {
                    if tframe != 0 { -1 } else { return true }
                }
                6 => {
                    if tframe != 2 { 1 } else { return true }
                }
                _ => return true,
            };
            if world.can_pull(target_id, mforce) {
                if let Some(t) = world.part_mut(target_id) {
                    t.state = desired;
                    t.force = mforce;
                }
                if let Some(m) = world.part_mut(mover_id) {
                    m.contact_part = None;
                }
                return false;
            }
            true
        }
        // Hedge Trimmers (`37`) / Tin Snips (`77`) — `src/behavior/type37.c:collide_37`.
        37 | 77 => {
            let idle_end = if target_type == 37 {
                world.anim_start(37, 11)
            } else {
                0
            };
            let (tframe, flipped, vc) = match world.part(target_id) {
                Some(tp) => (tp.frame, (tp.flags2 & 0x10) != 0, tp.vertices.len().max(7) as i32),
                None => return true,
            };
            let active = if target_type == 37 {
                tframe == 0 || tframe < idle_end
            } else {
                tframe == 0
            };
            if !active {
                return true;
            }
            let edge = _edge;
            let eff_edge = if flipped {
                ((vc - edge - 2) % vc + vc) % vc
            } else {
                edge
            };
            if matches!(eff_edge, 0 | 1 | 5 | 6) {
                if let Some(tp) = world.part_mut(target_id) {
                    tp.state = 1;
                }
            } else if eff_edge == 3 {
                let mtype = world.part(mover_id).map(|p| p.part_type).unwrap_or(0);
                if matches!(mtype, 4 | 109) {
                    if let Some(mp) = world.part_mut(mover_id) {
                        mp.state = 1;
                    }
                } else if mtype == 79 {
                    if let Some(mp) = world.part_mut(mover_id) {
                        mp.state = 2;
                    }
                }
            }
            true
        }
        _ => true,
    }
}

/// Returns `true` if the target blocked the pull (`src/behavior/type3.c:pull_3`, etc.).
#[allow(clippy::too_many_arguments)]
pub fn on_pull_checked(
    world: &mut SimWorld,
    puller_id: PartId,
    target_id: PartId,
    target_type: u16,
    slot: i32,
    direction: i32,
    _mass: i32,
    force: i32,
) -> bool {
    match target_type {
        // Teeter-Totter (`3`, `139`) — `src/behavior/type3.c:pull_3`.
        3 | 139 => {
            let dry_run = (direction & 0x8000) != 0;
            let dir_bits = direction & 7;
            let (old_state, frame, flags2) = match world.part(target_id) {
                Some(t) => (t.state, t.frame, t.flags2),
                None => return false,
            };
            if dir_bits == 1 {
                return false;
            }
            let (desired, mut blocked) = match dir_bits {
                4 => {
                    if slot == 0 {
                        if frame > 0 { (-1, false) } else { (0, true) }
                    } else if frame < 2 {
                        (1, false)
                    } else {
                        (0, true)
                    }
                }
                2 => {
                    if slot == 0 {
                        if frame < 2 { (1, false) } else { (0, true) }
                    } else if frame > 0 {
                        (-1, false)
                    } else {
                        (0, true)
                    }
                }
                _ => (0, false),
            };
            if !blocked && desired != 0 {
                if let Some(t) = world.part_mut(target_id) {
                    t.state = desired;
                    if !dry_run {
                        t.force = force;
                    }
                }
                blocked = propagate_teeter_ropes(world, puller_id, target_id, dry_run, force);
                if dry_run {
                    if let Some(t) = world.part_mut(target_id) {
                        t.state = old_state;
                    }
                } else if !blocked {
                    if let Some(t) = world.part_mut(target_id) {
                        t.flags2 |= 0x400;
                    }
                }
            }
            if blocked {
                if let Some(t) = world.part_mut(target_id) {
                    t.flags2 |= 0x200;
                }
            }
            let _ = flags2;
            world.part(target_id).map(|t| (t.flags2 & 0x200) != 0).unwrap_or(false)
        }
        // Laundry Basket (`11`) / Bucket (`17`) / Peg (`72`) / Leaky Bucket (`108`) —
        // `type11.c:pull_11`, `type17.c:pull_17`, `type72.c:pull_72`, `type108.c:pull_108`.
        11 | 17 | 72 | 108 => {
            let dry_run = (direction & 0x8000) != 0;
            let dir = direction & 7;
            if dir == 1 {
                return false;
            }
            let puller_type = world.part(puller_id).map(|p| p.part_type).unwrap_or(0);
            let tforce = world.part(target_id).map(|p| p.force).unwrap_or(0);
            let blocked = if matches!(puller_type, 3 | 139) {
                tforce > force
            } else {
                tforce.saturating_mul(2) > force
            };
            if blocked {
                return true;
            }
            if target_type == 11 && !dry_run && (direction & 0x7FFF) == 2 {
                if let Some(t) = world.part_mut(target_id) {
                    t.pos.1 -= 20;
                    t.state += 1;
                    t.sync_fixed_from_pos();
                }
            }
            false
        }
        _ => false,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn on_pull(
    world: &mut SimWorld,
    puller_id: PartId,
    target_id: PartId,
    target_type: u16,
    slot: i32,
    direction: i32,
    mass: i32,
    force: i32,
) {
    let _ = on_pull_checked(world, puller_id, target_id, target_type, slot, direction, mass, force);
}

/// Ported from `src/behavior/type37.c:helper_4a91`.
/// Intersects `blade` (in cutter-local coordinates) against every segment of every active Rope (`10`;
/// and Steel Cable `76` for Tin Snips `77`), splitting any intersected rope into two independent chains
/// capped by free-hanging `type 49` rope ends.
fn cut_ropes_with_blade(
    world: &mut SimWorld,
    _cutter_id: PartId,
    cutter_type: u16,
    cutter_pos: (i32, i32),
    blade: &Edge,
) {
    let rope_ids: Vec<PartId> = world
        .static_ids
        .iter()
        .copied()
        .filter(|&rid| {
            let Some(rp) = world.part(rid) else { return false };
            if (rp.flags2 & 0x2000) != 0 {
                return false;
            }
            if cutter_type == 77 {
                matches!(rp.part_type, 10 | 76)
            } else {
                rp.part_type == 10
            }
        })
        .collect();

    let mut did_cut = false;
    let mut cut_rope_ids: Vec<PartId> = Vec::new();
    for rid in rope_ids {
        let (rope_type, orig_first, orig_last, orig_fslot, orig_lslot) = match world
            .part(rid)
            .and_then(|rp| Some((rp.part_type, rp.ropes[0].as_ref()?)))
        {
            Some((rt, r)) => match (r.first, r.last) {
                (Some(f), Some(l)) => (rt, f, l, r.first_slot, r.last_slot),
                _ => continue,
            },
            None => continue,
        };

        // Walk segments along the chain: first -> optional pulleys -> last.
        let mut a_id = orig_first;
        let mut a_slot = orig_fslot as usize;
        let mut cut_info: Option<(PartId, usize, PartId, usize, (i32, i32))> = None;
        for _guard in 0..16 {
            let b_id = match world.part(a_id).and_then(|a| a.links[a_slot.min(1)]) {
                Some(bid) => bid,
                None => break,
            };
            let (Some(a), Some(b)) = (world.part(a_id), world.part(b_id)) else {
                break;
            };
            let (p1, actual_a_slot) = if a.part_type == 7 {
                ((a.pos.0 + a.anchors[1].0, a.pos.1 + a.anchors[1].1), 0usize)
            } else {
                let s = orig_fslot.min(1) as usize;
                ((a.pos.0 + a.anchors[s].0, a.pos.1 + a.anchors[s].1), s)
            };
            let (p2, actual_b_slot) = if b.part_type == 7 {
                ((b.pos.0 + b.anchors[0].0, b.pos.1 + b.anchors[0].1), 1usize)
            } else {
                let s = orig_lslot.min(1) as usize;
                ((b.pos.0 + b.anchors[s].0, b.pos.1 + b.anchors[s].1), s)
            };
            let local_seg = Edge {
                x1: p1.0 - cutter_pos.0,
                y1: p1.1 - cutter_pos.1,
                x2: p2.0 - cutter_pos.0,
                y2: p2.1 - cutter_pos.1,
            };
            if let Some(hit) = intersect_edges(blade, &local_seg) {
                cut_info = Some((a_id, actual_a_slot, b_id, actual_b_slot, hit));
                break;
            }
            if b.part_type != 7 || b_id == orig_last {
                break;
            }
            a_id = b_id;
            a_slot = 0;
        }

        let Some((seg_a, seg_a_slot, seg_b, seg_b_slot, (hx, hy))) = cut_info else {
            continue;
        };
        let wx = cutter_pos.0 + hx;
        let wy = cutter_pos.1 + hy;

        let end1 = world.spawn_created_part(49, wx, wy, Some(false));
        let end2 = world.spawn_created_part(49, wx, wy, Some(false));
        let rid2 = world.spawn_created_part(rope_type, -1, -1, Some(true));

        let r1_state = crate::sim::part::RopeState {
            owner: rid,
            first: Some(orig_first),
            last: Some(end1),
            saved_first: Some(orig_first),
            saved_last: Some(end1),
            first_slot: orig_fslot,
            last_slot: 0,
            length: 0,
            slack: 0,
            ends: [(0, 0); 2],
        };
        let r2_state = crate::sim::part::RopeState {
            owner: rid2,
            first: Some(end2),
            last: Some(orig_last),
            saved_first: Some(end2),
            saved_last: Some(orig_last),
            first_slot: 0,
            last_slot: orig_lslot,
            length: 0,
            slack: 0,
            ends: [(0, 0); 2],
        };

        if let Some(rp) = world.part_mut(rid) {
            rp.ropes[0] = Some(r1_state.clone());
            rp.span_a[0] = 0;
            rp.span_b[0] = 0;
        }
        if let Some(rp2) = world.part_mut(rid2) {
            rp2.flags &= !0x0010;
            rp2.ropes[0] = Some(r2_state.clone());
        }
        if let Some(e1) = world.part_mut(end1) {
            e1.flags |= 0x10;
            e1.pos = (wx, wy);
            e1.prev_pos = (wx, wy);
            e1.old_pos = (wx, wy);
            e1.links[0] = Some(seg_a);
            e1.ropes[0] = Some(r1_state.clone());
            e1.sync_fixed_from_pos();
        }
        if let Some(e2) = world.part_mut(end2) {
            e2.flags |= 0x10;
            e2.pos = (wx, wy);
            e2.prev_pos = (wx, wy);
            e2.old_pos = (wx, wy);
            e2.links[0] = Some(seg_b);
            e2.ropes[0] = Some(r2_state.clone());
            e2.sync_fixed_from_pos();
        }

        // Re-wire seg_a -> end1 and update rope references along the first half.
        if let Some(ap) = world.part_mut(seg_a) {
            ap.links[seg_a_slot.min(1)] = Some(end1);
            if ap.part_type == 7 {
                ap.ropes[1] = Some(r1_state.clone());
            } else {
                ap.ropes[seg_a_slot.min(1)] = Some(r1_state.clone());
            }
        }
        let mut walk1 = Some(orig_first);
        let mut walk1_slot = orig_fslot.min(1) as usize;
        for _ in 0..16 {
            let Some(wid) = walk1 else { break };
            if wid == end1 {
                break;
            }
            let next = if let Some(wp) = world.part_mut(wid) {
                if wp.part_type == 7 {
                    wp.ropes[1] = Some(r1_state.clone());
                    wp.links[0]
                } else {
                    wp.ropes[walk1_slot] = Some(r1_state.clone());
                    wp.links[walk1_slot]
                }
            } else {
                break;
            };
            walk1 = next;
            walk1_slot = 0;
        }

        // Re-wire seg_b -> end2 and update rope references along the second half.
        if let Some(bp) = world.part_mut(seg_b) {
            bp.links[seg_b_slot.min(1)] = Some(end2);
            if bp.part_type == 7 {
                bp.ropes[1] = Some(r2_state.clone());
            } else {
                bp.ropes[seg_b_slot.min(1)] = Some(r2_state.clone());
            }
        }
        let mut walk2 = Some(seg_b);
        for _ in 0..16 {
            let Some(wid) = walk2 else { break };
            let next = if let Some(wp) = world.part_mut(wid) {
                if wp.part_type == 7 {
                    wp.ropes[1] = Some(r2_state.clone());
                    wp.links[0]
                } else {
                    wp.ropes[orig_lslot.min(1) as usize] = Some(r2_state.clone());
                    None
                }
            } else {
                break;
            };
            if wid == orig_last {
                break;
            }
            walk2 = next;
        }

        cut_rope_ids.push(rid);
        cut_rope_ids.push(rid2);
        did_cut = true;
    }

    if did_cut {
        update_all_belts_and_ropes(world);
        for r_id in cut_rope_ids {
            init_rope_spans(world, r_id);
        }
        world.sound_queue.push(SoundEvent::PlaySfx(3063));
    }
}

pub fn update(world: &mut SimWorld, id: PartId, ptype: u16) {
    match ptype {
        // Teeter-Totter (`3`, `139`) — `src/behavior/type3.c:update_3`.
        3 | 139 => {
            let (state, flags2, cur_frame, prev_frame, force, ppos, p_w) = match world.part(id) {
                Some(p) => (p.state, p.flags2, p.frame, p.prev_frame, p.force, p.pos, p.size.0),
                None => return,
            };
            let mut new_frame = cur_frame;
            if state != 0 {
                if let Some(p) = world.part_mut(id) {
                    p.flags2 |= 0x40;
                }
                if (flags2 & 0x400) == 0 {
                    let blocked = propagate_teeter_ropes(world, id, id, true, force);
                    if blocked {
                        if let Some(p) = world.part_mut(id) {
                            p.flags2 |= 0x200;
                            p.state = 0;
                            p.force = 0;
                        }
                        return;
                    }
                    let _ = propagate_teeter_ropes(world, id, id, false, force);
                }
                new_frame = if let Some(p) = world.part_mut(id) {
                    let nf = (p.frame + state).clamp(0, 2);
                    p.frame = nf;
                    nf
                } else {
                    return;
                };
                if new_frame != prev_frame {
                    reset(world, id, ptype);
                    update_all_belts_and_ropes(world);
                    if prev_frame == 0 || prev_frame == 2 {
                        world.sound_queue.push(SoundEvent::PlaySfx(0xC43));
                    }
                    let p_mid_x = ppos.0 + (p_w >> 1);
                    let line = EDGES_3[new_frame.clamp(0, 2) as usize];
                    let mel_fall = world.anim_start(54, 8);
                    let riders = find_on_line(world, id, &line);
                    for qid in riders {
                        let (q_mid_x, q_mass) = match world.part(qid) {
                            Some(q) => (q.pos.0 + (q.size.0 >> 1), q.mass),
                            None => continue,
                        };
                        let speed = speed_for_mass_3(q_mass);
                        let (vx, vy) = if state == -1 {
                            if q_mid_x < p_mid_x {
                                (-(speed >> 2), speed)
                            } else {
                                (speed >> 2, -speed)
                            }
                        } else if q_mid_x < p_mid_x {
                            (-(speed >> 2), -speed)
                        } else {
                            (speed >> 2, speed)
                        };
                        if let Some(q) = world.part_mut(qid) {
                            q.vel = (vx, vy);
                            if q.part_type == 54 && q.frame < mel_fall {
                                q.frame = mel_fall;
                            }
                            let saved_y = q.pos.1;
                            if vy < 0 {
                                q.prev_pos.1 = saved_y - 16;
                            } else {
                                q.prev_pos.1 = saved_y + 16;
                            }
                        }
                        let _ = resolve_motion(world, qid);
                        if let Some(q) = world.part_mut(qid) {
                            let cur_y = q.pos.1;
                            if vy < 0 {
                                q.prev_pos.1 = cur_y + 16;
                            } else {
                                q.prev_pos.1 = cur_y - 16;
                            }
                        }
                        if let Some(tp) = world.part_mut(id) {
                            tp.flags2 |= 0x2000;
                        }
                        let _ = resolve_motion(world, qid);
                        if let Some(tp) = world.part_mut(id) {
                            tp.flags2 &= !0x2000;
                        }
                        if let Some(q) = world.part_mut(qid) {
                            q.prev_pos.1 = q.pos.1;
                            q.fixed_y = if vy < 0 {
                                q.pos.1 << 9
                            } else {
                                ((q.pos.1 + 1) << 9) - 1
                            };
                        }
                    }
                }
                if let Some(p) = world.part_mut(id) {
                    p.state = 0;
                    p.force = 0;
                }
            }
            // Apply teeter-totter slap effects even when `state == 0` if `frame != prev_frame` (`src/behavior/type3.c:388-475`).
            match (new_frame, prev_frame) {
                (1, 0) => {
                    super::apply_effects(world, id, 0, 0, 32, 16, 31);
                    super::apply_effects(world, id, 1, 52, 79, 12, 24);
                }
                (2, 1) => {
                    super::apply_effects(world, id, 0, 0, 32, 0, 16);
                    super::apply_effects(world, id, 1, 52, 79, 24, 38);
                }
                (1, 2) => {
                    super::apply_effects(world, id, 1, 0, 22, 10, 16);
                    super::apply_effects(world, id, 0, 52, 79, 16, 32);
                }
                (0, 1) => {
                    super::apply_effects(world, id, 1, 0, 22, 21, 38);
                    super::apply_effects(world, id, 0, 52, 79, 0, 16);
                }
                _ => {}
            }
        }
        // Boat Cleat (`23` — `src/behavior/type23.c:update_23`).
        23 => {
            let rf = world.run_frames as i32;
            let (frame, timer) = match world.part(id) {
                Some(p) => (p.frame, p.timer),
                None => return,
            };
            if frame == 0 {
                let mut t = if timer <= 0 { 120 } else { timer };
                t -= 1;
                if let Some(p) = world.part_mut(id) {
                    if t <= 0 {
                        p.timer = 20 + ((rf * 31 + id as i32 * 17) % 100);
                        p.frame = 1;
                    } else {
                        p.timer = t;
                    }
                }
            } else {
                let nf = frame + 1;
                let end = world.frame_end(23, nf) == -1;
                if let Some(p) = world.part_mut(id) {
                    p.frame = if end { 0 } else { nf };
                }
            }
        }
        // Hedge Trimmers (`37`) / Tin Snips (`77`) — `src/behavior/type37.c:update_37` & `helper_4a91`.
        37 | 77 => {
            let (cut_start, rest_closed, idle_end) = if ptype == 37 {
                (
                    world.anim_start(37, 3).max(1),
                    world.anim_start(37, 4).max(1),
                    world.anim_start(37, 11).max(1),
                )
            } else {
                (
                    world.anim_start(77, 6).max(1),
                    world.anim_start(77, 3).max(1),
                    0,
                )
            };
            let (state, frame, pos, flipped, timer) = match world.part(id) {
                Some(p) => (p.state, p.frame, p.pos, (p.flags2 & 0x10) != 0, p.timer),
                None => return,
            };
            if state != 0 {
                if frame < cut_start {
                    let blade = match (ptype, flipped) {
                        (77, false) => Edge { x1: 49, y1: 15, x2: 57, y2: 15 },
                        (77, true) => Edge { x1: -2, y1: 15, x2: 6, y2: 15 },
                        (_, false) => Edge { x1: 32, y1: 17, x2: 57, y2: 17 },
                        (_, true) => Edge { x1: -2, y1: 17, x2: 23, y2: 17 },
                    };
                    cut_ropes_with_blade(world, id, ptype, pos, &blade);
                    if let Some(p) = world.part_mut(id) {
                        p.frame = cut_start;
                    }
                    reset(world, id, ptype);
                } else if frame != rest_closed {
                    let nf = frame + 1;
                    let ended = world.frame_end(ptype, nf) != 0;
                    if let Some(p) = world.part_mut(id) {
                        p.frame = if ended { rest_closed } else { nf };
                    }
                }
            } else if ptype == 37 {
                if frame > 0 {
                    let nf = frame + 1;
                    if let Some(p) = world.part_mut(id) {
                        p.frame = if nf >= idle_end { 0 } else { nf };
                    }
                } else if timer <= 1 {
                    let rf = world.run_frames as i32;
                    if let Some(p) = world.part_mut(id) {
                        p.frame = 1;
                        p.timer = 40 + ((rf * 37 + id as i32 * 13) % 200);
                    }
                } else if let Some(p) = world.part_mut(id) {
                    p.timer -= 1;
                }
            }
        }
        // Peg / Pin (`72` — `src/behavior/type72.c:update_72`).
        72 => {
            let mut last_f = 2i32;
            let max_scan = world.anim_count(72) as i32;
            while last_f < max_scan && world.frame_end(72, last_f) == 0 {
                last_f += 1;
            }
            let target_f = (last_f - 1).max(0);
            let advanced = if let Some(p) = world.part_mut(id) {
                if p.frame < target_f {
                    p.frame += 1;
                    true
                } else {
                    false
                }
            } else {
                false
            };
            if advanced {
                reset(world, id, 72);
            }
        }
        // Leaky Bucket (`108` — `src/behavior/type108.c:update_108`).
        108 => {
            const TAGS_108: [i32; 6] = [4, 5, 6, 7, 8, 9];
            let starts: [i32; 6] = TAGS_108.map(|t| world.anim_start(108, t));
            let (frame, span_b) = match world.part(id) {
                Some(p) => (p.frame, p.span_b[0]),
                None => return,
            };
            if frame == starts[0] {
                return;
            }
            let si = if span_b == 0 {
                0
            } else if span_b < 100 {
                1
            } else if span_b < 200 {
                2
            } else if span_b < 300 {
                3
            } else if span_b < 500 {
                4
            } else {
                5
            };
            let nf = frame + 1;
            let ended = world.frame_end(108, nf) != 0;
            if let Some(p) = world.part_mut(id) {
                p.frame = if ended { starts[si] } else { nf };
                p.span_b[0] = (p.span_b[0] - 1).max(0);
            }
        }
        _ => {}
    }
}
