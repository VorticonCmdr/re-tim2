use super::part::PartId;
use super::world::SimWorld;

/// Recompute belt tangent endpoints and rope/pulley endpoints and slack.
/// Ported from `src/links.c` and `src/connect.c`.
pub fn update_all_belts_and_ropes(world: &mut SimWorld) {
    let ids: Vec<PartId> = world.static_ids.iter().chain(world.dynamic_ids.iter()).copied().collect();
    for id in ids {
        let ptype = match world.part(id) {
            Some(p) => p.part_type,
            None => continue,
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

fn update_rope_endpoints(world: &mut SimWorld, rope_id: PartId) {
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
    let dx = (p2.0 - p1.0) as f32;
    let dy = (p2.1 - p1.1) as f32;
    let dist = (dx * dx + dy * dy).sqrt() as i32;
    let length = if saved_len == 0 { dist } else { saved_len };
    let slack = (length - dist).max(0) / 3;
    if let Some(r) = world.part_mut(rope_id).and_then(|p| p.ropes[0].as_mut()) {
        r.ends = [p1, p2];
        r.length = length;
        r.slack = slack;
    }
}

/// Transfer rotational state across belts connecting gears, motors, conveyors, windmills, fans, etc.
pub fn transfer_belt_drives(world: &mut SimWorld) {
    let belt_ids: Vec<PartId> = world
        .static_ids
        .iter()
        .copied()
        .filter(|&id| world.part(id).map(|p| p.part_type == 8).unwrap_or(false))
        .collect();
    for bid in belt_ids {
        let (f, l) = match world.part(bid).and_then(|p| p.belt.as_ref()) {
            Some(b) => (b.first, b.last),
            None => continue,
        };
        let (Some(fid), Some(lid)) = (f, l) else { continue; };
        let fs = world.part(fid).map(|p| p.state).unwrap_or(0);
        let ls = world.part(lid).map(|p| p.state).unwrap_or(0);
        if fs != 0 && ls == 0 {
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

/// Apply basic rope constraint tension between connected dynamic endpoints.
pub fn constrain_ropes(world: &mut SimWorld) {
    let rope_ids: Vec<PartId> = world
        .static_ids
        .iter()
        .copied()
        .filter(|&id| world.part(id).map(|p| matches!(p.part_type, 10 | 76)).unwrap_or(false))
        .collect();
    for rid in rope_ids {
        let (fid, lid, len, ends) = match world.part(rid).and_then(|p| p.ropes[0].as_ref()) {
            Some(r) => (r.first, r.last, r.length, r.ends),
            None => continue,
        };
        let (Some(fid), Some(lid)) = (fid, lid) else { continue; };
        let dx = (ends[1].0 - ends[0].0) as f32;
        let dy = (ends[1].1 - ends[0].1) as f32;
        let dist = (dx * dx + dy * dy).sqrt();
        if dist > len as f32 + 2.0 && dist > 1.0 {
            let excess = dist - len as f32;
            let ux = dx / dist;
            let uy = dy / dist;
            let f_dyn = world.part(fid).map(|p| (p.flags & 0x4000) == 0).unwrap_or(false);
            let l_dyn = world.part(lid).map(|p| (p.flags & 0x4000) == 0).unwrap_or(false);
            let pull_f = (excess * 48.0) as i32;
            if f_dyn {
                if let Some(fp) = world.part_mut(fid) {
                    fp.vel.0 += (ux * pull_f as f32) as i32;
                    fp.vel.1 += (uy * pull_f as f32) as i32;
                    // Pulling upward on switch/gun/cannon/scissors/bellows triggers state.
                    if matches!(fp.part_type, 17 | 21 | 24 | 25 | 13) && excess > 6.0 {
                        fp.state = 1;
                    }
                }
            }
            if l_dyn {
                if let Some(lp) = world.part_mut(lid) {
                    lp.vel.0 -= (ux * pull_f as f32) as i32;
                    lp.vel.1 -= (uy * pull_f as f32) as i32;
                    if matches!(lp.part_type, 17 | 21 | 24 | 25 | 13) && excess > 6.0 {
                        lp.state = 1;
                    }
                }
            }
            // Pull static triggerable parts (switches, guns, cannons, bellows, scissors).
            for sid in [fid, lid] {
                if let Some(sp) = world.part_mut(sid) {
                    if (sp.flags & 0x4000) != 0 && matches!(sp.part_type, 13 | 17 | 21 | 24 | 25 | 29 | 31) && excess > 4.0 {
                        sp.state = 1;
                    }
                }
            }
        }
    }
}
