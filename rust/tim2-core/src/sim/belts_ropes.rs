use super::part::{BeltState, Part, PartId, RopeState};
use super::trig::vector_angle;
use super::world::SimWorld;

/// Ported from `src/physics.c:link_slot`.
pub fn link_slot(world: &SimWorld, p: PartId, q: PartId) -> i32 {
    if let Some(qp) = world.part(q) {
        if qp.links[0] == Some(p) {
            return 0;
        }
        if qp.links[1] == Some(p) {
            return 1;
        }
    }
    -1
}

/// Find the belt owner part ID (`type == 8`) attached to `id`, if any.
pub fn belt_owner_of(world: &SimWorld, id: PartId) -> Option<PartId> {
    for &bid in &world.static_ids {
        let Some(bp) = world.part(bid) else { continue };
        if bp.part_type != 8 || (bp.flags2 & 0x2000) != 0 {
            continue;
        }
        if let Some(b) = &bp.belt {
            if b.first == Some(id) || b.last == Some(id) {
                return Some(bid);
            }
        }
    }
    None
}

/// Find the belt partner of part `id` (searching all active belt parts `type == 8`).
pub fn belt_partner(world: &SimWorld, id: PartId) -> Option<PartId> {
    for &bid in &world.static_ids {
        let Some(bp) = world.part(bid) else { continue };
        if bp.part_type != 8 || (bp.flags2 & 0x2000) != 0 {
            continue;
        }
        if let Some(b) = &bp.belt {
            if b.first == Some(id) {
                return b.last;
            }
            if b.last == Some(id) {
                return b.first;
            }
        }
    }
    None
}

/// Exact distance check from `src/edit.c:259-265` (`belt_in_range`).
pub fn belt_distance_ok(c1: (i32, i32), c2: (i32, i32)) -> bool {
    let dx = c1.0 - c2.0;
    let dy = c1.1 - c2.1;
    let dist_sq = (dx as i64) * (dx as i64) + (dy as i64) * (dy as i64);
    dist_sq > 64 && dist_sq < 140 * 140
}

/// Check if a part can accept a new belt connection (`flags2 & 1` and not already belted).
pub fn can_attach_belt(world: &SimWorld, id: PartId) -> bool {
    let Some(p) = world.part(id) else { return false };
    if (p.flags2 & 1) == 0 || (p.flags2 & 0x2000) != 0 {
        return false;
    }
    belt_partner(world, id).is_none()
}

/// Return the world-space rope anchor point for `p` at `slot`.
/// Unattached pulleys (`type == 7`) have zeroed anchors, so return their visual center.
pub fn rope_anchor_world_pos(p: &Part, slot: usize) -> (i32, i32) {
    if p.part_type == 7 && p.links[0].is_none() && p.links[1].is_none() {
        let w = p.size.0.max(p.default_size.0).max(16);
        let h = p.size.1.max(p.default_size.1).max(16);
        (p.pos.0 + w / 2, p.pos.1 + h / 2)
    } else {
        let a = p.anchors.get(slot.min(1)).copied().unwrap_or((0, 0));
        (p.pos.0 + a.0, p.pos.1 + a.1)
    }
}

/// Check if a part has two independent rope anchors (`flags2 & 8`, e.g., teeter-totters `3`/`139`).
pub fn is_two_anchor_part(p: &Part) -> bool {
    (p.flags2 & 8) != 0 || matches!(p.part_type, 3 | 139)
}

/// Check if a part can accept a new rope connection (`flags2 & 4`) at the anchor nearest `(wx, wy)`.
/// Ported from `src/pick.c:pick_anchor`.
pub fn free_rope_slot_at(world: &SimWorld, id: PartId, wx: i32, wy: i32) -> Option<u8> {
    let p = world.part(id)?;
    if (p.flags2 & 4) == 0 || (p.flags2 & 0x2000) != 0 {
        return None;
    }
    if p.part_type == 7 {
        if p.links[0].is_none() && p.links[1].is_none() {
            Some(0)
        } else {
            None
        }
    } else if is_two_anchor_part(p) {
        let a0 = rope_anchor_world_pos(p, 0);
        let a1 = rope_anchor_world_pos(p, 1);
        let d0 = (wx - a0.0).abs() + (wy - a0.1).abs();
        let d1 = (wx - a1.0).abs() + (wy - a1.1).abs();
        let slot = if d0 <= d1 { 0usize } else { 1usize };
        if p.ropes[slot].is_none() && p.links[slot].is_none() {
            Some(slot as u8)
        } else {
            None
        }
    } else if p.ropes[0].is_none() && p.links[0].is_none() {
        Some(0)
    } else {
        None
    }
}

/// Check if a part can accept a new rope connection (`flags2 & 4`), returning a free slot.
pub fn free_rope_slot(world: &SimWorld, id: PartId) -> Option<u8> {
    let p = world.part(id)?;
    if (p.flags2 & 4) == 0 || (p.flags2 & 0x2000) != 0 {
        return None;
    }
    // Single-anchor parts vs two-anchor parts (`3`/`139` teeter-totters, `7` pulley).
    if is_two_anchor_part(p) {
        if p.ropes[0].is_none() && p.links[0].is_none() {
            return Some(0);
        }
        if p.ropes[1].is_none() && p.links[1].is_none() {
            return Some(1);
        }
        None
    } else if p.part_type == 7 {
        if p.links[0].is_none() && p.links[1].is_none() {
            Some(0)
        } else {
            None
        }
    } else if p.ropes[0].is_none() && p.links[0].is_none() {
        Some(0)
    } else {
        None
    }
}

/// Returns `true` if parts `a` and `b` already have a rope connecting them directly (`src/tools.c:355-358`).
pub fn already_rope_connected(world: &SimWorld, a: PartId, b: PartId) -> bool {
    let Some(pa) = world.part(a) else {
        return false;
    };
    for r in pa.ropes.iter().flatten() {
        if (r.first == Some(a) && r.last == Some(b)) || (r.first == Some(b) && r.last == Some(a)) {
            return true;
        }
    }
    false
}

/// Hit-test unlocked attached Ropes (`10`/`76`, by knot) and Belts (`8`, by hub).
/// Intentionally works even when the endpoint part itself is locked (`flags & 0x8000`).
/// Ported from `src/pick.c:82-120`.
pub fn hit_test_connector(world: &SimWorld, wx: i32, wy: i32) -> Option<PartId> {
    for &cid in world.static_ids.iter().rev() {
        let Some(cp) = world.part(cid) else { continue };
        if (cp.flags & 0x8000) != 0 || (cp.flags2 & 0x2000) != 0 {
            continue;
        }
        if matches!(cp.part_type, 10 | 76) {
            if let Some(r) = &cp.ropes[0] {
                for (end_opt, slot) in [(r.first, r.first_slot as usize), (r.last, r.last_slot as usize)] {
                    if let Some(eid) = end_opt {
                        if let Some(ep) = world.part(eid) {
                            let (kx, ky) = rope_anchor_world_pos(ep, slot);
                            if (wx - kx).abs() <= 10 && (wy - ky).abs() <= 10 {
                                return Some(cid);
                            }
                        }
                    }
                }
            }
        } else if cp.part_type == 8 {
            if let Some(b) = &cp.belt {
                for end_opt in [b.first, b.last] {
                    if let Some(eid) = end_opt {
                        if let Some(ep) = world.part(eid) {
                            let hx = ep.pos.0 + ep.hub.0;
                            let hy = ep.pos.1 + ep.hub.1;
                            let rad = ep.radius.max(6) + 2;
                            if (wx - hx).abs() <= rad && (wy - hy).abs() <= rad {
                                return Some(cid);
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

/// Return world-space selection bounds `(x, y, w, h)` for any part, including Belts (`8`) and Ropes (`10`/`76`).
/// Ported from `src/edit.c:116-150` (`part_bounds`).
pub fn part_selection_bounds(world: &SimWorld, p: &Part) -> (i32, i32, i32, i32) {
    if p.part_type == 8 {
        if let Some(b) = &p.belt {
            if let Some(ep) = b.first.or(b.last).and_then(|eid| world.part(eid)) {
                let r = ep.radius.max(8);
                return (ep.pos.0 + ep.hub.0 - r, ep.pos.1 + ep.hub.1 - r, r * 2, r * 2);
            }
        }
    } else if matches!(p.part_type, 10 | 76) {
        if let Some(r) = &p.ropes[0] {
            let end_info = r
                .first
                .map(|id| (id, r.first_slot as usize))
                .or_else(|| r.last.map(|id| (id, r.last_slot as usize)));
            if let Some((eid, slot)) = end_info {
                if let Some(ep) = world.part(eid) {
                    let (ax, ay) = rope_anchor_world_pos(ep, slot);
                    return (ax - 8, ay - 7, 16, 14);
                }
            }
        }
    }
    (
        p.pos.0,
        p.pos.1,
        p.size.0.max(p.default_size.0).max(16),
        p.size.1.max(p.default_size.1).max(16),
    )
}

/// Create and attach a Belt (`8`) between two belt-capable parts.
pub fn connect_belt(world: &mut SimWorld, first_id: PartId, last_id: PartId) -> Option<PartId> {
    if first_id == last_id || !can_attach_belt(world, first_id) || !can_attach_belt(world, last_id) {
        return None;
    }
    let c1 = world.part(first_id).map(|p| (p.pos.0 + p.hub.0, p.pos.1 + p.hub.1))?;
    let c2 = world.part(last_id).map(|p| (p.pos.0 + p.hub.0, p.pos.1 + p.hub.1))?;
    if !belt_distance_ok(c1, c2) {
        return None;
    }
    let bid = world.spawn_created_part(8, -1, -1, Some(true));
    if let Some(bp) = world.part_mut(bid) {
        bp.flags &= !0x0010;
        bp.belt = Some(BeltState {
            owner: bid,
            first: Some(first_id),
            last: Some(last_id),
            ends: [(0, 0); 4],
        });
    }
    for pid in [first_id, last_id] {
        if let Some(p) = world.part_mut(pid) {
            p.flags2 |= 2;
            p.saved_flags2 = p.flags2;
        }
    }
    update_belt_endpoints(world, bid);
    Some(bid)
}

/// Create and attach a Rope (`10`) or Steel Cable (`76`) between two endpoints through optional pulleys.
pub fn connect_rope(
    world: &mut SimWorld,
    rope_type: u16,
    first_id: PartId,
    first_slot: u8,
    pulleys: &[PartId],
    last_id: PartId,
    last_slot: u8,
) -> Option<PartId> {
    if first_id == last_id || already_rope_connected(world, first_id, last_id) {
        return None;
    }
    let rid = world.spawn_created_part(rope_type, -1, -1, Some(true));
    let rstate = RopeState {
        owner: rid,
        first: Some(first_id),
        last: Some(last_id),
        saved_first: Some(first_id),
        saved_last: Some(last_id),
        first_slot,
        last_slot,
        length: 0,
        slack: 0,
        ends: [(0, 0); 2],
    };
    if let Some(rp) = world.part_mut(rid) {
        rp.flags &= !0x0010;
        rp.ropes[0] = Some(rstate.clone());
    }
    // Wire chain links: first -> pulleys[0] -> ... -> last.
    let mut prev = first_id;
    let mut prev_slot = first_slot as usize;
    for &pul_id in pulleys {
        if let Some(pp) = world.part_mut(prev) {
            pp.links[prev_slot] = Some(pul_id);
            pp.links[prev_slot + 2] = Some(pul_id);
        }
        if let Some(pu) = world.part_mut(pul_id) {
            pu.links[1] = Some(prev);
            pu.links[3] = Some(prev);
            pu.ropes[1] = Some(rstate.clone());
        }
        prev = pul_id;
        prev_slot = 0;
    }
    if let Some(pp) = world.part_mut(prev) {
        pp.links[prev_slot] = Some(last_id);
        pp.links[prev_slot + 2] = Some(last_id);
    }
    if let Some(lp) = world.part_mut(last_id) {
        let ls = last_slot as usize;
        lp.links[ls] = Some(prev);
        lp.links[ls + 2] = Some(prev);
        lp.ropes[ls] = Some(rstate.clone());
    }
    if let Some(fp) = world.part_mut(first_id) {
        fp.ropes[first_slot as usize] = Some(rstate);
    }
    for &pul_id in pulleys {
        orient_pulley(world, pul_id);
    }
    update_rope_endpoints(world, rid);
    Some(rid)
}

/// Ported from `src/connect.c:anchor_angle` (uses DOS `vector_angle`, 0 = +y).
fn anchor_angle(world: &SimWorld, p_id: PartId, q_id: PartId) -> u16 {
    let Some(p) = world.part(p_id) else { return 0 };
    let Some(q) = world.part(q_id) else { return 0 };
    let (dx, dy) = if q.part_type == 7 {
        (p.pos.0 - q.pos.0, p.pos.1 - q.pos.1)
    } else {
        let slot = link_slot(world, p_id, q_id).max(0) as usize;
        let a = q.anchors.get(slot).copied().unwrap_or((0, 0));
        (p.pos.0 - (q.pos.0 + a.0), p.pos.1 - (q.pos.1 + a.1))
    };
    vector_angle(dx as i64, dy as i64) as u16
}

/// Ported from `src/connect.c:orient_pulley`.
pub fn orient_pulley(world: &mut SimWorld, p_id: PartId) {
    let (first_id, last_id) = match world.part(p_id) {
        Some(p) if p.part_type == 7 => match (p.links[1], p.links[0]) {
            (Some(f), Some(l)) => (f, l),
            _ => return,
        },
        _ => return,
    };
    let a = anchor_angle(world, p_id, first_id).wrapping_add(0x2000);
    let b = anchor_angle(world, p_id, last_id).wrapping_add(0x2000);
    let delta = b.wrapping_sub(a);
    let mid = if delta < 0x8000 {
        a.wrapping_add(delta >> 1)
    } else {
        b.wrapping_add(delta.wrapping_neg() >> 1)
    };
    let quadrant = ((mid >> 14) & 3) as usize;
    let (a0, a1) = match quadrant {
        0 | 2 => {
            let ay = if quadrant == 0 { 4 } else { 17 };
            if (quadrant == 0 && delta < 0x8000) || (quadrant == 2 && delta >= 0x8000) {
                ((0, ay), (17, ay))
            } else {
                ((17, ay), (0, ay))
            }
        }
        _ => {
            let ax = if quadrant == 1 { 17 } else { 4 };
            if (quadrant == 1 && delta < 0x8000) || (quadrant == 3 && delta >= 0x8000) {
                ((ax, 4), (ax, 21))
            } else {
                ((ax, 21), (ax, 4))
            }
        }
    };
    if let Some(p) = world.part_mut(p_id) {
        p.anchors[0] = a0;
        p.anchors[1] = a1;
        p.frame = quadrant as i32;
        p.saved_frame = quadrant as i32;
    }
}

/// Ported from `src/connect.c:update_pulleys`.
pub fn update_pulleys(world: &mut SimWorld, p_id: PartId) {
    let (ptype, l0, l1) = match world.part(p_id) {
        Some(p) => (p.part_type, p.links[0], p.links[1]),
        None => return,
    };
    if ptype == 7 {
        orient_pulley(world, p_id);
    }
    for n in [l0, l1].into_iter().flatten() {
        if world.part(n).map(|q| q.part_type == 7).unwrap_or(false) {
            orient_pulley(world, n);
        }
    }
}

/// Ported from `src/connect.c:attach_socket`.
pub fn attach_socket(world: &mut SimWorld, app_id: PartId) {
    let (flags3, old_outlet, old_slot, pos, size) = match world.part(app_id) {
        Some(p) => (p.flags3, p.links[4], p.socket, p.pos, p.size),
        None => return,
    };
    if (flags3 & 1) == 0 {
        return;
    }
    // Look for nearby outlets (`flags3 & 2`) within +-8 px.
    let candidates = world.find_in_box(
        Some(app_id),
        0x2000,
        pos.0 - 8,
        pos.1 - 8,
        pos.0 + size.0.max(16) + 8,
        pos.1 + size.1.max(16) + 8,
    );
    let mut target: Option<(PartId, u8)> = None;
    for cid in candidates {
        let Some(cp) = world.part(cid) else { continue };
        if (cp.flags3 & 2) == 0 {
            continue;
        }
        if Some(cid) == old_outlet {
            target = Some((cid, old_slot));
            break;
        }
        if cp.links[4].is_none() {
            target = Some((cid, 0));
            break;
        }
        if cp.links[5].is_none() {
            target = Some((cid, 1));
            break;
        }
    }
    if let Some(old_id) = old_outlet {
        if target.map(|(t, _)| t) != Some(old_id) {
            if let Some(op) = world.part_mut(old_id) {
                let s = (old_slot as usize).min(1);
                if op.links[4 + s] == Some(app_id) {
                    op.links[4 + s] = None;
                }
            }
            if let Some(ap) = world.part_mut(app_id) {
                ap.links[4] = None;
            }
            super::behaviors::reset_part_behavior(world, old_id);
            if let Some(op) = world.part_mut(old_id) {
                op.saved_frame = op.frame;
            }
        }
    }
    if let Some((tid, slot)) = target {
        let s = (slot as usize).min(1);
        if let Some(tp) = world.part_mut(tid) {
            tp.links[4 + s] = Some(app_id);
        }
        if let Some(ap) = world.part_mut(app_id) {
            ap.links[4] = Some(tid);
            ap.socket = slot;
        }
        super::behaviors::reset_part_behavior(world, tid);
        if let Some(tp) = world.part_mut(tid) {
            tp.saved_frame = tp.frame;
        }
    }
}

/// Ported from `src/connect.c:detach_socket`.
pub fn detach_socket(world: &mut SimWorld, p_id: PartId) {
    let (flags3, l4, l5, slot) = match world.part(p_id) {
        Some(p) => (p.flags3, p.links[4], p.links[5], p.socket),
        None => return,
    };
    if (flags3 & 2) != 0 {
        for q in [l4, l5].into_iter().flatten() {
            if let Some(qp) = world.part_mut(q) {
                if qp.links[4] == Some(p_id) {
                    qp.links[4] = None;
                }
            }
            super::behaviors::reset_part_behavior(world, q);
        }
        if let Some(p) = world.part_mut(p_id) {
            p.links[4] = None;
            p.links[5] = None;
        }
        super::behaviors::reset_part_behavior(world, p_id);
        if let Some(p) = world.part_mut(p_id) {
            p.saved_frame = p.frame;
        }
    } else if let Some(oid) = l4 {
        if let Some(op) = world.part_mut(oid) {
            let s = (slot as usize).min(1);
            if op.links[4 + s] == Some(p_id) {
                op.links[4 + s] = None;
            }
        }
        if let Some(p) = world.part_mut(p_id) {
            p.links[4] = None;
        }
        super::behaviors::reset_part_behavior(world, p_id);
        super::behaviors::reset_part_behavior(world, oid);
        if let Some(op) = world.part_mut(oid) {
            op.saved_frame = op.frame;
        }
    }
}

/// Recompute belt tangent endpoints and rope/pulley endpoints and slack.
/// Ported from `src/links.c` and `src/connect.c`.
pub fn update_all_belts_and_ropes(world: &mut SimWorld) {
    let ids: Vec<PartId> = world
        .static_ids
        .iter()
        .chain(world.dynamic_ids.iter())
        .copied()
        .collect();
    if !world.running {
        for &id in &ids {
            let ptype = match world.part(id) {
                Some(p) if (p.flags2 & 0x2000) == 0 => p.part_type,
                _ => continue,
            };
            if ptype == 7 {
                orient_pulley(world, id);
            }
        }
    }
    for id in ids {
        let ptype = match world.part(id) {
            Some(p) if (p.flags2 & 0x2000) == 0 => p.part_type,
            _ => continue,
        };
        if ptype == 8 {
            update_belt_endpoints(world, id);
        } else if matches!(ptype, 10 | 76) {
            update_rope_endpoints(world, id);
        }
    }
}

fn update_belt_endpoints(world: &mut SimWorld, belt_id: PartId) {
    let (first_id, last_id) = match world.part(belt_id).and_then(|p| p.belt.as_ref()) {
        Some(b) => (b.first, b.last),
        None => return,
    };
    let (Some(fid), Some(lid)) = (first_id, last_id) else {
        return;
    };
    let (c1, r1) = match world.part(fid) {
        Some(p) => ((p.pos.0 + p.hub.0, p.pos.1 + p.hub.1), p.radius.max(4)),
        None => return,
    };
    let (c2, r2) = match world.part(lid) {
        Some(p) => ((p.pos.0 + p.hub.0, p.pos.1 + p.hub.1), p.radius.max(4)),
        None => return,
    };
    let dx = (c2.0 - c1.0) as f32;
    let dy = (c2.1 - c1.1) as f32;
    let dist = (dx * dx + dy * dy).sqrt().max(1.0);
    let nx = -dy / dist;
    let ny = dx / dist;
    let ends = [
        (c1.0 + (nx * r1 as f32) as i32, c1.1 + (ny * r1 as f32) as i32),
        (c2.0 + (nx * r2 as f32) as i32, c2.1 + (ny * r2 as f32) as i32),
        (c1.0 - (nx * r1 as f32) as i32, c1.1 - (ny * r1 as f32) as i32),
        (c2.0 - (nx * r2 as f32) as i32, c2.1 - (ny * r2 as f32) as i32),
    ];
    if let Some(b) = world.part_mut(belt_id).and_then(|p| p.belt.as_mut()) {
        b.ends = ends;
    }
}

/// Segment descriptor matching `src/sprites.c:draw_rope`:
/// `(p1, p2, curved, draw_knot_start, draw_knot_end)`.
pub fn rope_segments(world: &SimWorld, rope_id: PartId) -> Vec<((i32, i32), (i32, i32), bool, bool, bool)> {
    let mut segs = Vec::new();
    let Some(r) = world.part(rope_id).and_then(|p| p.ropes[0].as_ref()) else {
        return segs;
    };
    let (Some(first_id), Some(last_id)) = (r.first, r.last) else {
        return segs;
    };
    let mut a_id = first_id;
    let mut b_opt = world
        .part(a_id)
        .and_then(|a| a.links[r.first_slot as usize])
        .or(Some(last_id));
    let mut guard = 0usize;
    while let Some(b_id) = b_opt {
        if guard >= 16 {
            break;
        }
        guard += 1;
        let (Some(a), Some(b)) = (world.part(a_id), world.part(b_id)) else {
            break;
        };
        let mut curved = false;
        let p1 = if a.part_type == 7 {
            (a.pos.0 + a.anchors[1].0, a.pos.1 + a.anchors[1].1)
        } else {
            curved = true;
            let s = (r.first_slot as usize).min(1);
            (a.pos.0 + a.anchors[s].0, a.pos.1 + a.anchors[s].1)
        };
        let p2 = if b.part_type == 7 {
            (b.pos.0 + b.anchors[0].0, b.pos.1 + b.anchors[0].1)
        } else {
            curved = true;
            let s = (r.last_slot as usize).min(1);
            (b.pos.0 + b.anchors[s].0, b.pos.1 + b.anchors[s].1)
        };
        let knot1 = a.part_type != 49 && a.part_type != 7;
        let knot2 = b.part_type != 49 && b.part_type != 7;
        segs.push((p1, p2, curved, knot1, knot2));
        if b.part_type != 7 || b_id == last_id {
            break;
        }
        a_id = b_id;
        b_opt = b.links[0];
    }
    segs
}

/// Collect world-space polyline points along a rope chain (including pulleys).
/// Matches `src/sprites.c:draw_rope` entry on `anchors[0]`, exit on `anchors[1]`.
pub fn rope_chain_points(world: &SimWorld, rope_id: PartId) -> Vec<(i32, i32)> {
    let segs = rope_segments(world, rope_id);
    let mut pts = Vec::with_capacity(segs.len() * 2);
    for (p1, p2, _, _, _) in segs {
        pts.push(p1);
        pts.push(p2);
    }
    pts
}

/// Ported from `src/physics.c:rope_direction`.
/// Returns bitmask: `1` = slack, `2` = pull up, `4` = pull down, `8` = pull right, `16` = pull left.
pub fn rope_direction(world: &SimWorld, rope_id: PartId, side: usize, reverse: bool) -> i32 {
    let Some(r) = world.part(rope_id).and_then(|p| p.ropes[0].as_ref()) else {
        return 0;
    };
    let (Some(fid), Some(lid)) = (r.first, r.last) else {
        return 0;
    };
    let other = 1 - side;
    let (a_id, slot_a, b_id, slot_b) = if side != 0 {
        (lid, r.last_slot as usize, fid, r.first_slot as usize)
    } else {
        (fid, r.first_slot as usize, lid, r.last_slot as usize)
    };
    let (Some(a), Some(b)) = (world.part(a_id), world.part(b_id)) else {
        return 0;
    };
    let near_a = a.links[slot_a.min(1)];
    let near_b = b.links[slot_b.min(1)];
    let (left_ends, right_ends, i, j) = if near_a == Some(b_id) {
        (r.ends, r.ends, other, side)
    } else {
        let le = near_a
            .and_then(|nid| world.part(nid))
            .map(|p| [(p.pos.0 + p.anchors[0].0, p.pos.1 + p.anchors[0].1), (p.pos.0 + p.anchors[1].0, p.pos.1 + p.anchors[1].1)])
            .unwrap_or(r.ends);
        let re = near_b
            .and_then(|nid| world.part(nid))
            .map(|p| [(p.pos.0 + p.anchors[0].0, p.pos.1 + p.anchors[0].1), (p.pos.0 + p.anchors[1].0, p.pos.1 + p.anchors[1].1)])
            .unwrap_or(r.ends);
        (le, re, 1 - side, 1 - other)
    };
    let horiz = if r.ends[other].0 > right_ends[j].0 { 8 } else { 16 };
    if !reverse {
        if r.ends[side].1 > left_ends[i].1 {
            return 1;
        }
        if r.ends[other].1 >= right_ends[j].1 {
            return 2 | horiz;
        }
        4 | horiz
    } else {
        if r.ends[side].1 < left_ends[i].1 {
            return 1;
        }
        if r.ends[other].1 <= right_ends[j].1 {
            return 4 | horiz;
        }
        2 | horiz
    }
}

fn approx_len(a: (i32, i32), b: (i32, i32)) -> i32 {
    let dx = (b.0 - a.0).abs();
    let dy = (b.1 - a.1).abs();
    if dy > dx {
        (dx >> 2) + (dx >> 3) + dy
    } else {
        (dy >> 2) + (dy >> 3) + dx
    }
}

/// Ported from `src/connect.c:update_rope`.
pub fn update_rope_endpoints(world: &mut SimWorld, rope_id: PartId) {
    let (first_id, last_id, slot0, slot1, saved_len) =
        match world.part(rope_id).and_then(|p| p.ropes[0].as_ref()) {
            Some(r) => (r.first, r.last, r.first_slot as usize, r.last_slot as usize, r.length),
            None => return,
        };
    let (Some(fid), Some(lid)) = (first_id, last_id) else {
        return;
    };
    let p1 = match world.part(fid) {
        Some(p) => {
            let a = p.anchors.get(slot0).copied().unwrap_or((p.default_size.0 / 2, p.default_size.1 / 2));
            (p.pos.0 + a.0, p.pos.1 + a.1)
        }
        None => return,
    };
    let p2 = match world.part(lid) {
        Some(p) => {
            let a = p.anchors.get(slot1).copied().unwrap_or((p.default_size.0 / 2, p.default_size.1 / 2));
            (p.pos.0 + a.0, p.pos.1 + a.1)
        }
        None => return,
    };

    // Update pulley tangent endpoints along the chain (`src/connect.c:147-154`).
    let mut cur_opt = world.part(fid).and_then(|p| p.links[slot0.min(1)]);
    let mut guard = 0usize;
    while let Some(cid) = cur_opt {
        if guard >= 16 {
            break;
        }
        guard += 1;
        let (is_pulley, ppos, a0, a1, next) = match world.part(cid) {
            Some(cp) => (cp.part_type == 7, cp.pos, cp.anchors[0], cp.anchors[1], cp.links[0]),
            None => break,
        };
        if !is_pulley {
            break;
        }
        if let Some(cp) = world.part_mut(cid) {
            let ends = [(ppos.0 + a0.0, ppos.1 + a0.1), (ppos.0 + a1.0, ppos.1 + a1.1)];
            if let Some(pr) = cp.ropes[0].as_mut() {
                pr.ends = ends;
            } else {
                cp.ropes[0] = Some(RopeState {
                    owner: cid,
                    ends,
                    ..Default::default()
                });
            }
        }
        cur_opt = next;
    }

    let segs = rope_segments(world, rope_id);
    let total_dist: i32 = if !segs.is_empty() {
        segs.iter().map(|&(a, b, _, _, _)| approx_len(a, b)).sum()
    } else {
        approx_len(p1, p2)
    };
    let running = world.running;
    let length = if !running || saved_len == 0 { total_dist } else { saved_len };
    let slack = if !running { 0 } else { (length - total_dist).max(0) / 3 };
    if let Some(r) = world.part_mut(rope_id).and_then(|p| p.ropes[0].as_mut()) {
        r.ends = [p1, p2];
        r.length = length;
        r.slack = slack;
    }
    if let Some(rp) = world.part_mut(rope_id) {
        if !running && !segs.is_empty() {
            rp.span_a[0] = approx_len(segs[0].0, segs[0].1);
            let last = segs[segs.len() - 1];
            rp.span_b[0] = approx_len(last.0, last.1);
        }
    }
}

/// Recompute `span_a[0]` and `span_b[0]` from current rope segments (e.g., after a rope is cut mid-run).
pub fn init_rope_spans(world: &mut SimWorld, rope_id: PartId) {
    let segs = rope_segments(world, rope_id);
    if segs.is_empty() {
        return;
    }
    let len_a = approx_len(segs[0].0, segs[0].1);
    let last = segs[segs.len() - 1];
    let len_b = approx_len(last.0, last.1);
    if let Some(rp) = world.part_mut(rope_id) {
        rp.span_a[0] = len_a;
        rp.span_b[0] = len_b;
    }
}

/// Transfer rotational state across belts connecting gears, motors, conveyors, windmills, fans, etc.
pub fn transfer_belt_drives(world: &mut SimWorld) {
    let belt_ids: Vec<PartId> = world
        .static_ids
        .iter()
        .copied()
        .filter(|&id| {
            world
                .part(id)
                .map(|p| p.part_type == 8 && (p.flags2 & 0x2000) == 0)
                .unwrap_or(false)
        })
        .collect();
    for bid in belt_ids {
        let (f, l) = match world.part(bid).and_then(|p| p.belt.as_ref()) {
            Some(b) => (b.first, b.last),
            None => continue,
        };
        let (Some(fid), Some(lid)) = (f, l) else { continue };
        let (ft, fs, ff2) = world.part(fid).map(|p| (p.part_type, p.state, p.flags2)).unwrap_or((0, 0, 0));
        let (lt, ls, lf2) = world.part(lid).map(|p| (p.part_type, p.state, p.flags2)).unwrap_or((0, 0, 0));
        let drive = |dt: u16, ds: i32, df2: u16| -> i32 {
            if matches!(dt, 40 | 50) && (df2 & 0x10) != 0 { -ds } else { ds }
        };
        // Active drivers push their state onto their partner (`src/behavior/type6.c`, `type50.c`, `type31.c`, `type40.c`).
        // Type `89` drives its partner directly during frames `2..=7` inside `update_89`.
        let f_driver = matches!(ft, 6 | 31 | 40 | 50);
        let l_driver = matches!(lt, 6 | 31 | 40 | 50);
        if ft == 89 || lt == 89 {
            continue;
        }
        if f_driver && !l_driver {
            let mul = if matches!(ft, 6 | 40 | 50) { 2 } else { 1 };
            let out_s = drive(ft, fs, ff2);
            let target_s = if out_s == 0 {
                0
            } else if matches!(lt, 14 | 86) {
                out_s.signum()
            } else {
                out_s * mul
            };
            if let Some(lp) = world.part_mut(lid) {
                if (lp.flags2 & 0x800) == 0 {
                    lp.state = target_s;
                }
            }
        } else if l_driver && !f_driver {
            let mul = if matches!(lt, 6 | 40 | 50) { 2 } else { 1 };
            let out_s = drive(lt, ls, lf2);
            let target_s = if out_s == 0 {
                0
            } else if matches!(ft, 14 | 86) {
                out_s.signum()
            } else {
                out_s * mul
            };
            if let Some(fp) = world.part_mut(fid) {
                if (fp.flags2 & 0x800) == 0 {
                    fp.state = target_s;
                }
            }
        } else if fs != 0 && ls == 0 {
            if let Some(lp) = world.part_mut(lid) {
                lp.state = fs;
            }
        } else if ls != 0 && fs == 0 {
            if let Some(fp) = world.part_mut(fid) {
                fp.state = ls;
            }
        }
    }
}

/// Ported from `src/tension.c:rope_vector`.
/// Returns `Some((length, dx, dy))` from the next link anchor (or pulley tangent end) to `part_id`'s anchor.
pub fn rope_vector(world: &SimWorld, owner_id: PartId, part_id: PartId) -> Option<(i32, i32, i32)> {
    let r = world.part(owner_id)?.ropes[0].as_ref()?;
    let slot = if r.first == Some(part_id) {
        r.first_slot as usize
    } else if r.last == Some(part_id) {
        r.last_slot as usize
    } else {
        return None;
    };
    let a = world.part(part_id)?;
    let start = (
        a.pos.0 + a.anchors[slot.min(1)].0,
        a.pos.1 + a.anchors[slot.min(1)].1,
    );
    let b_id = a.links[slot.min(1)]?;
    let b = world.part(b_id)?;
    let j = link_slot(world, part_id, b_id);
    let end = if b.part_type == 7 {
        let idx = if j >= 0 { (1 - j).clamp(0, 1) as usize } else { 0 };
        b.ropes[0]
            .as_ref()
            .map(|pr| pr.ends[idx])
            .unwrap_or((b.pos.0 + b.anchors[idx].0, b.pos.1 + b.anchors[idx].1))
    } else {
        let idx = j.clamp(0, 1) as usize;
        (b.pos.0 + b.anchors[idx].0, b.pos.1 + b.anchors[idx].1)
    };
    let dx = start.0 - end.0;
    let dy = start.1 - end.1;
    let length = approx_len(start, end);
    Some((length, dx, dy))
}

/// Exact port of `src/tension.c:constrain_rope`.
/// Called from `physics::move_part` (`src/motion.asm:3594-3651`).
pub fn constrain_rope_part(world: &mut SimWorld, p_id: PartId, depth: u8) -> bool {
    if depth > 8 {
        return false;
    }
    let owner_id = match world.part(p_id).and_then(|p| p.ropes[0].as_ref()).map(|r| r.owner) {
        Some(oid) => oid,
        None => return false,
    };
    let r = match world.part(owner_id) {
        Some(op) if (op.flags2 & 0x2000) == 0 => match op.ropes[0].clone() {
            Some(r) => r,
            None => return false,
        },
        _ => return false,
    };
    let is_first = r.first == Some(p_id);
    if !is_first && r.last != Some(p_id) {
        return false;
    }
    let other_id = match if is_first { r.last } else { r.first } {
        Some(oid) => oid,
        None => return false,
    };
    let side = usize::from(!is_first);
    let my_slot = if is_first { r.first_slot as usize } else { r.last_slot as usize };
    let other_slot = if is_first { r.last_slot as i32 } else { r.first_slot as i32 };

    let (p_pos, p_prev_pos, via_pulley) = match world.part(p_id) {
        Some(p) => {
            let vp = p.links[my_slot.min(1)]
                .and_then(|nid| world.part(nid))
                .map(|n| n.part_type == 7)
                .unwrap_or(false);
            (p.pos, p.prev_pos, vp)
        }
        None => return false,
    };
    let motion = if p_pos.1 < p_prev_pos.1 {
        0
    } else if p_pos.1 > p_prev_pos.1 {
        1
    } else {
        -1
    };

    let (mut limit, mut other_limit) = match world.part(owner_id) {
        Some(op) => {
            if is_first {
                (op.span_a[0], op.span_b[0])
            } else {
                (op.span_b[0], op.span_a[0])
            }
        }
        None => return false,
    };

    let Some((mut other_length, _, _)) = rope_vector(world, owner_id, other_id) else {
        return false;
    };
    let Some((length, x, y)) = rope_vector(world, owner_id, p_id) else {
        return false;
    };
    let mut stretch = length - limit;

    let p_type = match world.part(p_id) {
        Some(p) => p.part_type,
        None => return false,
    };

    // Slack redistribution (`src/tension.c:79-96`).
    if p_type != 49 {
        let mut excess = other_length - other_limit;
        if stretch > 0 && excess < 0 {
            stretch += excess;
            if stretch > 0 {
                excess = 0;
            } else {
                excess = stretch;
                stretch = 0;
            }
            limit = length - stretch;
            other_limit = other_length - excess;
            if let Some(op) = world.part_mut(owner_id) {
                if is_first {
                    op.span_a[0] = limit;
                    op.span_b[0] = other_limit;
                } else {
                    op.span_b[0] = limit;
                    op.span_a[0] = other_limit;
                }
            }
        }
    }

    // Pull lighter dynamic partner (`src/tension.c:98-110`).
    let (other_flags, other_type, other_mass) = match world.part(other_id) {
        Some(o) => (o.flags, o.part_type, o.mass),
        None => return false,
    };
    let p_mass = world.part(p_id).map(|p| p.mass).unwrap_or(0);
    if stretch > 0
        && (other_flags & 0x1000) != 0
        && other_type != 49
        && p_type != 49
        && p_mass > other_mass
        && p_mass > 0
    {
        let prod = (stretch.abs() as i64) * ((p_mass - other_mass) as i64);
        let mut transfer = ((prod + p_mass as i64) / (p_mass as i64)) as i32;
        transfer = other_limit.abs().min(transfer.max(1));
        if transfer != 0 {
            if let Some(op) = world.part_mut(owner_id) {
                let far = if is_first { &mut op.span_b[0] } else { &mut op.span_a[0] };
                *far -= transfer;
                other_limit = *far;
            }
            let _ = constrain_rope_part(world, other_id, depth + 1);
            if let Some(o) = world.part_mut(other_id) {
                o.flags &= !15;
            }
            let _ = super::physics::resolve_motion(world, other_id);
            other_length = rope_vector(world, owner_id, other_id)
                .map(|v| v.0)
                .unwrap_or(other_limit);
            let excess = other_length - other_limit;
            if excess != 0 {
                if let Some(op) = world.part_mut(owner_id) {
                    let far = if is_first { &mut op.span_b[0] } else { &mut op.span_a[0] };
                    *far += excess;
                }
                transfer -= excess;
            }
            if transfer != 0 {
                if let Some(op) = world.part_mut(owner_id) {
                    let near = if is_first { &mut op.span_a[0] } else { &mut op.span_b[0] };
                    *near += transfer;
                    limit = *near;
                }
                stretch = length - limit;
            }
        }
    }

    let mut moved = false;
    // Hard constraint, UNWIND, and pull callbacks (`src/tension.c:112-155`).
    if stretch > 0 {
        if other_type == 49 && p_type != 49 {
            if via_pulley {
                let mut adj_stretch = stretch;
                let far_after = if let Some(op) = world.part_mut(owner_id) {
                    let far = if is_first { &mut op.span_b[0] } else { &mut op.span_a[0] };
                    *far -= adj_stretch;
                    *far
                } else {
                    0
                };
                if far_after < 0 {
                    adj_stretch += far_after;
                    let end_idx = usize::from(is_first);
                    let oslot = other_slot.clamp(0, 1) as usize;
                    let pulley_opt = world.part(other_id).and_then(|o| o.links[oslot]);
                    if let Some(pulley_id) = pulley_opt {
                        let next_opt = world
                            .part(pulley_id)
                            .filter(|pu| pu.part_type == 7)
                            .and_then(|pu| pu.links[end_idx]);
                        if let Some(next_id) = next_opt {
                            let idx = link_slot(world, pulley_id, next_id);
                            if let Some(o) = world.part_mut(other_id) {
                                o.links[oslot] = Some(next_id);
                            }
                            if let Some(n) = world.part_mut(next_id) {
                                if idx >= 0 {
                                    n.links[idx as usize] = Some(other_id);
                                }
                            }
                            if let Some(pu) = world.part_mut(pulley_id) {
                                pu.links[0] = None;
                                pu.links[1] = None;
                            }
                            if let Some((new_far, _, _)) = rope_vector(world, owner_id, other_id) {
                                if let Some(op) = world.part_mut(owner_id) {
                                    let far = if is_first { &mut op.span_b[0] } else { &mut op.span_a[0] };
                                    *far = new_far;
                                }
                            }
                        }
                    }
                }
                if let Some(op) = world.part_mut(owner_id) {
                    let near = if is_first { &mut op.span_a[0] } else { &mut op.span_b[0] };
                    *near += adj_stretch;
                }
            }
        } else {
            moved = true;
            let tv = super::physics::part_term_vel(world, p_type);
            if let Some(p) = world.part_mut(p_id) {
                if length > 0 {
                    let new_x = ((x as i64 * limit as i64) / (length as i64)) as i32;
                    let new_y = ((y as i64 * limit as i64) / (length as i64)) as i32;
                    p.pos.0 += new_x - x;
                    p.pos.1 += new_y - y;
                    p.sync_fixed_from_pos();
                }
                // `motion_delta(p, 0, 0, 1)` (`src/physics.c:182-193`).
                p.vel.0 = (p.pos.0 - p.prev_pos.0) << 9;
                super::physics::limit_velocity(tv, p);
                if p.pos.0 == p.prev_pos.0 {
                    p.vel.1 = 0;
                }
            }
            if p_type != 49 && motion != -1 {
                let direction = rope_direction(world, owner_id, side, motion != 0);
                let (p_force, p_mass_now) = world
                    .part(p_id)
                    .map(|p| (p.force, p.mass))
                    .unwrap_or((0, p_mass));
                if matches!(other_type, 3 | 139) {
                    let o_frame = world.part(other_id).map(|o| o.frame).unwrap_or(0);
                    let step = if (direction & 4) != 0 {
                        if other_slot == 0 {
                            if o_frame > 0 { -1 } else { 0 }
                        } else if o_frame < 2 {
                            1
                        } else {
                            0
                        }
                    } else if other_slot == 0 {
                        if o_frame < 2 { 1 } else { 0 }
                    } else if o_frame > 0 {
                        -1
                    } else {
                        0
                    };
                    if world.can_pull(other_id, p_force) {
                        if let Some(o) = world.part_mut(other_id) {
                            o.state = step;
                            o.force = p_force;
                        }
                    }
                } else {
                    super::behaviors::on_pull(
                        world,
                        p_id,
                        other_id,
                        0,
                        direction,
                        p_mass_now,
                        p_force,
                    );
                }
            }
        }
    }
    moved
}
