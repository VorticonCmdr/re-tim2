use super::super::belts_ropes::{rope_direction, update_all_belts_and_ropes};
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
        // Leaky Bucket (`108` — `src/behavior/type108.c:55-56`).
        108 => {
            if let Some(p) = world.part_mut(id) {
                p.anchors[0] = (16, 1);
            }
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
        // Hedge Trimmers (`37`) / Tin Snips (`77`).
        37 | 77 => {
            if let Some(p) = world.part_mut(id) {
                p.frame = 0;
            }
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
        // Hedge Trimmers (`37`) / Tin Snips (`77`): handle bump closes blades & pops balloons at tips.
        37 | 77 => {
            let mtype = world.part(mover_id).map(|p| p.part_type).unwrap_or(0);
            if matches!(mtype, 4 | 109) {
                if let Some(mp) = world.part_mut(mover_id) {
                    mp.state = 1;
                }
                return true;
            }
            if let Some(tp) = world.part_mut(target_id) {
                if tp.state == 0 {
                    tp.state = 1;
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
        // Laundry Basket (`11`) / Bucket (`17`) / Leaky Bucket (`108`): lift upward when pulled by heavier object.
        11 | 17 | 108 => {
            if (direction & 2) != 0 {
                if let Some(t) = world.part_mut(target_id) {
                    if force > t.force {
                        t.vel.1 -= 0x200;
                        t.state += 1;
                    } else {
                        return true;
                    }
                }
            }
            false
        }
        // Peg (`72`): resists unless puller has strictly more force.
        72 => {
            let tforce = world.part(target_id).map(|t| t.force).unwrap_or(0);
            force <= tforce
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

pub fn update(world: &mut SimWorld, id: PartId, ptype: u16) {
    match ptype {
        // Teeter-Totter (`3`, `139`) — `src/behavior/type3.c:update_3`.
        3 | 139 => {
            let (state, flags2, prev_frame, force, ppos, pdef_w) = match world.part(id) {
                Some(p) => (p.state, p.flags2, p.prev_frame, p.force, p.pos, p.default_size.0),
                None => return,
            };
            if state == 0 {
                return;
            }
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
            let new_frame = if let Some(p) = world.part_mut(id) {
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
                let p_mid_x = ppos.0 + (pdef_w >> 1);
                let line = EDGES_3[new_frame.clamp(0, 2) as usize];
                let riders = find_on_line(world, id, &line);
                for qid in riders {
                    let (q_mid_x, q_mass) = match world.part(qid) {
                        Some(q) => (q.pos.0 + (q.default_size.0 >> 1), q.mass),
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
        // Hedge Trimmers (`37`) / Tin Snips (`77`): close blades & cut overlapping ropes (`10`; `77` also cuts `76`).
        37 | 77 => {
            let (state, frame, pos, size) = match world.part(id) {
                Some(p) => (p.state, p.frame, p.pos, p.size),
                None => return,
            };
            let count = world.anim_count(ptype).max(2) as i32;
            if state != 0 && frame < count - 1 {
                if let Some(p) = world.part_mut(id) {
                    p.frame += 1;
                }
                // Check for ropes passing through the blade area and cut them!
                let bx0 = pos.0 - 10;
                let by0 = pos.1 - 10;
                let bx1 = pos.0 + size.0.max(40) + 10;
                let by1 = pos.1 + size.1.max(24) + 10;
                let cut_types: &[u16] = if ptype == 77 { &[10, 76] } else { &[10] };
                let ropes_to_cut: Vec<PartId> = world
                    .static_ids
                    .iter()
                    .copied()
                    .filter(|&rid| {
                        let Some(rp) = world.part(rid) else { return false };
                        if !cut_types.contains(&rp.part_type) || (rp.flags2 & 0x2000) != 0 {
                            return false;
                        }
                        if let Some(r) = &rp.ropes[0] {
                            let mx = (r.ends[0].0 + r.ends[1].0) / 2;
                            let my = (r.ends[0].1 + r.ends[1].1) / 2;
                            let seg_hit = (r.ends[0].0 >= bx0 && r.ends[0].0 <= bx1 && r.ends[0].1 >= by0 && r.ends[0].1 <= by1)
                                || (r.ends[1].0 >= bx0 && r.ends[1].0 <= bx1 && r.ends[1].1 >= by0 && r.ends[1].1 <= by1)
                                || (mx >= bx0 && mx <= bx1 && my >= by0 && my <= by1);
                            seg_hit
                        } else {
                            false
                        }
                    })
                    .collect();
                for rid in ropes_to_cut {
                    if let Some(rp) = world.part_mut(rid) {
                        rp.flags2 |= 0x2000;
                        rp.ropes[0] = None;
                    }
                    // Clear references from endpoints.
                    for p in &mut world.parts {
                        for r in p.ropes.iter_mut() {
                            if r.as_ref().map(|x| x.owner == rid).unwrap_or(false) {
                                *r = None;
                            }
                        }
                    }
                    world.sound_queue.push(SoundEvent::PlaySfx(3063));
                }
            }
        }
        // Leaky Bucket (`108`): slowly drains water, reducing its mass.
        108 => {
            if let Some(p) = world.part_mut(id) {
                p.span_a[0] += 1;
                if p.span_a[0] >= 12 && p.mass > 40 {
                    p.span_a[0] = 0;
                    p.mass = (p.mass - 8).max(40);
                }
            }
        }
        _ => {}
    }
}
