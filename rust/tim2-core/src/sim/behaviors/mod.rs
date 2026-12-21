use super::part::PartId;
use super::world::SimWorld;
use crate::gfx::framebuffer::SoundEvent;

/// Rebuild gear meshing and laser beams (called on load, edit, and run start).
pub fn reset_all_links(world: &mut SimWorld) {
    let ids: Vec<PartId> = world
        .static_ids
        .iter()
        .chain(world.dynamic_ids.iter())
        .copied()
        .collect();

    // Gear meshing (`src/gears.c:reset_gear`).
    for &id in &ids {
        let (ptype, sp) = match world.part(id) {
            Some(p) if p.part_type == 14 || p.part_type == 86 => (p.part_type, p.pos),
            _ => continue,
        };
        let mut links = [None; 4];
        for &qid in &ids {
            if qid == id {
                continue;
            }
            let (qtype, qp) = match world.part(qid) {
                Some(q) if q.part_type == 14 || q.part_type == 86 => (q.part_type, q.pos),
                _ => continue,
            };
            let dx = sp.0 - qp.0;
            let dy = sp.1 - qp.1;
            let (lx, ly, rx, ry, ax, ay, bx, by) = if ptype == 14 {
                if qtype == 14 {
                    (32, 0, -32, 0, 0, 32, 0, -32)
                } else {
                    (16, -8, -32, -8, -8, 16, -8, -32)
                }
            } else if qtype == 86 {
                (16, 0, -16, 0, 0, 16, 0, -16)
            } else {
                (32, 8, -16, 8, 8, 32, 8, -16)
            };
            if dx == rx && dy == ry {
                links[1] = Some(qid);
            } else if dx == lx && dy == ly {
                links[0] = Some(qid);
            } else if dx == ax && dy == ay {
                links[2] = Some(qid);
            } else if dx == bx && dy == by {
                links[3] = Some(qid);
            }
        }
        if let Some(p) = world.part_mut(id) {
            p.links[0] = links[0];
            p.links[1] = links[1];
            p.links[2] = links[2];
            p.links[3] = links[3];
        }
    }

    // Recompute laser beams.
    trace_all_lasers(world);
}

/// Collision hook for interactive part types (`src/behavior/type*.c`, `src/gears.c`, `src/pipes.c`).
pub fn on_collide(world: &mut SimWorld, a_id: PartId, b_id: PartId) {
    let (a_type, b_type, a_vy, b_state, a_pos, b_pos) = match (world.part(a_id), world.part(b_id)) {
        (Some(a), Some(b)) => (a.part_type, b.part_type, a.vel.1, b.state, a.pos, b.pos),
        _ => return,
    };

    match b_type {
        // Gear pushes colliding objects tangentially (`src/gears.c:collide_gear`).
        14 | 86 => {
            if b_state != 0 {
                if let Some(ap) = world.part_mut(a_id) {
                    let push = if b_state > 0 { 0x600 } else { -0x600 };
                    ap.vel.0 = (ap.vel.0 + push).clamp(-0x1000, 0x1000);
                }
            }
        }
        // Teeter-totter (`3`) tilts when hit on left or right side.
        3 => {
            let side = a_pos.0 - b_pos.0;
            let new_state = if side < 30 { -1 } else if side > 48 { 1 } else { 0 };
            if new_state != 0 {
                if let Some(bp) = world.part_mut(b_id) {
                    bp.state = new_state;
                    bp.frame = if new_state < 0 { 0 } else { 2 };
                }
            }
        }
        // Switch (`21`) toggles on impact.
        21 => {
            if a_vy.abs() > 150 {
                if let Some(bp) = world.part_mut(b_id) {
                    bp.state = 1 - bp.state;
                    bp.frame = if bp.state != 0 { 1 } else { 0 };
                }
                world.sound_queue.push(SoundEvent::PlaySfx(3002));
            }
        }
        // Boxing glove (`16`) triggers on contact.
        16 => {
            let flipped = world.part(b_id).map(|p| (p.flags2 & 0x10) != 0).unwrap_or(false);
            if let Some(bp) = world.part_mut(b_id) {
                bp.state = 1;
            }
            if let Some(ap) = world.part_mut(a_id) {
                ap.vel.0 += if flipped { -0x1800 } else { 0x1800 };
                ap.vel.1 -= 0x400;
            }
            world.sound_queue.push(SoundEvent::PlaySfx(3035));
        }
        // Bumper / pinball flipper (`32`, `33`, `35`).
        32 | 33 | 35 => {
            if let Some(ap) = world.part_mut(a_id) {
                let dx = ap.pos.0 - b_pos.0;
                let dy = ap.pos.1 - b_pos.1;
                ap.vel.0 += dx.signum() * 0xA00;
                ap.vel.1 += dy.signum() * 0xA00;
            }
            if let Some(bp) = world.part_mut(b_id) {
                bp.state = 1;
            }
            world.sound_queue.push(SoundEvent::PlaySfx(3025));
        }
        // Gun (`17`) / Cannon (`24`) / Scissors (`25`) fire/snip when triggered.
        17 | 24 | 25 => {
            if let Some(bp) = world.part_mut(b_id) {
                if bp.state == 0 {
                    bp.state = 1;
                }
            }
        }
        // Pipe entrance (`97`, `98`, `88`, `57`): accelerate through horizontal/vertical pipes.
        97 | 98 | 88 => {
            let boost = if b_type == 88 {
                let flipped = world.part(b_id).map(|p| (p.flags2 & 0x10) != 0).unwrap_or(false);
                Some(if flipped { -0x1000 } else { 0x1000 })
            } else {
                None
            };
            if let (Some(boost), Some(ap)) = (boost, world.part_mut(a_id)) {
                ap.vel.0 = boost;
            }
        }
        // Balloon (`4`) pops on sharp objects (`25` scissors, `20` bullet, `91..93` laser).
        _ if a_type == 4 && matches!(b_type, 20 | 25) => {
            if let Some(ap) = world.part_mut(a_id) {
                ap.flags2 |= 0x2000;
            }
            world.sound_queue.push(SoundEvent::PlaySfx(3061));
        }
        _ => {}
    }
}

/// Advance all per-part behaviors for one tick (`rolling.c`, `gears.c`, `lasers.c`, `ignite.c`, `behavior/*`).
pub fn update_all_behaviors(world: &mut SimWorld) {
    let ids: Vec<PartId> = world
        .dynamic_ids
        .iter()
        .chain(world.static_ids.iter())
        .copied()
        .collect();

    // Propagate electrical power along wire links (`links[4]`/`links[5]`) and switches.
    for &id in &ids {
        let (ptype, state, l4, l5) = match world.part(id) {
            Some(p) => (p.part_type, p.state, p.links[4], p.links[5]),
            None => continue,
        };
        if matches!(ptype, 21 | 22 | 26 | 38 | 96 | 120) && state != 0 {
            for target in [l4, l5].into_iter().flatten() {
                if let Some(tp) = world.part_mut(target) {
                    if matches!(tp.part_type, 6 | 18 | 46 | 67 | 78 | 91 | 92 | 93) && tp.state == 0 {
                        tp.state = 1;
                    }
                }
            }
        }
    }

    // Propagate gear rotation across meshed gears.
    let gear_ids: Vec<PartId> = ids
        .iter()
        .copied()
        .filter(|&id| world.part(id).map(|p| p.part_type == 14 || p.part_type == 86).unwrap_or(false))
        .collect();
    for gid in gear_ids {
        let (state, links) = match world.part(gid) {
            Some(p) => (p.state, [p.links[0], p.links[1], p.links[2], p.links[3]]),
            None => continue,
        };
        if state != 0 {
            for l in links.into_iter().flatten() {
                if let Some(np) = world.part_mut(l) {
                    if np.state == 0 {
                        np.state = -state;
                    }
                }
            }
        }
    }

    // Update individual parts.
    for id in ids {
        let ptype = match world.part(id) {
            Some(p) if (p.flags2 & 0x2000) == 0 => p.part_type,
            _ => continue,
        };
        match ptype {
            // Rolling balls (`src/rolling.c`).
            0 | 9 | 28 | 44 | 68 | 87 => {
                if let Some(p) = world.part_mut(id) {
                    let dx = if (p.flags & 1) != 0 {
                        p.pos.0 - p.prev_pos.0
                    } else {
                        p.vel.0 >> 9
                    };
                    p.span_a[0] = p.span_a[0].wrapping_add(dx);
                    let mask = if ptype == 9 { 15 } else { 7 };
                    if ptype == 87 {
                        if p.frame >= 5 && p.frame <= 20 {
                            p.frame = p.saved_frame + ((p.span_a[0] / 6) & 7);
                        }
                    } else {
                        p.frame = (p.span_a[0] / 6) & mask;
                    }
                }
            }
            // Gears (`src/gears.c:animate_gear`).
            14 | 86 => {
                if let Some(p) = world.part_mut(id) {
                    if p.state > 0 {
                        p.frame = (p.frame + 1) % 5;
                        if p.frame == 0 {
                            p.frame = 1;
                        }
                    } else if p.state < 0 {
                        p.frame -= 1;
                        if p.frame <= 0 {
                            p.frame = 4;
                        }
                    }
                }
            }
            // Electric motor (`6`), Conveyor (`5`), Fan (`18`), Mixer (`46`), Mouse motor (`15`).
            5 | 6 | 15 | 18 | 46 => {
                if let Some(p) = world.part_mut(id) {
                    if p.state != 0 {
                        p.frame = (p.frame + 1) % 4;
                    }
                }
                // Fan (`18`) blows nearby dynamic parts horizontally.
                if ptype == 18 {
                    let (fpos, fstate, fflip) = match world.part(id) {
                        Some(p) => (p.pos, p.state, (p.flags2 & 0x10) != 0),
                        None => continue,
                    };
                    if fstate != 0 {
                        let dir = if fflip { -1 } else { 1 };
                        for &did in &world.dynamic_ids.clone() {
                            if let Some(dp) = world.part_mut(did) {
                                let dy = (dp.pos.1 - fpos.1).abs();
                                let dx = (dp.pos.0 - fpos.0) * dir;
                                if dy < 48 && dx > 0 && dx < 220 {
                                    dp.vel.0 += dir * 120;
                                }
                            }
                        }
                    }
                }
            }
            // Light bulb (`67`) / Toaster (`78`) animate when powered.
            67 | 78 => {
                if let Some(p) = world.part_mut(id) {
                    if p.state != 0 && p.frame == 0 {
                        p.frame = 1;
                        world.sound_queue.push(SoundEvent::PlaySfx(3006));
                    }
                }
            }
            // Rocket (`47`, `50`) thrusts upward when lit.
            47 | 50 => {
                if let Some(p) = world.part_mut(id) {
                    if p.state != 0 {
                        p.vel.1 = (p.vel.1 - 350).max(-0x2000);
                        p.frame = (p.frame + 1) % 4;
                    }
                }
            }
            // Cannon (`24`) / Gun (`17`) fires sound when triggered.
            17 | 24 => {
                let fire = if let Some(p) = world.part_mut(id) {
                    if p.state == 1 {
                        p.state = 2;
                        p.frame = 1;
                        true
                    } else {
                        false
                    }
                } else {
                    false
                };
                if fire {
                    world.sound_queue.push(SoundEvent::PlaySfx(3018));
                }
            }
            // Candle (`39`) / Match (`40`) ignite nearby heat-sensitive parts.
            39 | 40 | 51 | 52 | 55 => {
                let (pos, state) = match world.part(id) {
                    Some(p) => (p.pos, p.state),
                    None => continue,
                };
                if state != 0 {
                    for &did in &world.dynamic_ids.clone() {
                        if did == id {
                            continue;
                        }
                        if let Some(dp) = world.part_mut(did) {
                            let dist2 = (dp.pos.0 - pos.0).pow(2) + (dp.pos.1 - pos.1).pow(2);
                            if dist2 < 48 * 48 && matches!(dp.part_type, 4 | 47 | 50 | 58 | 62) {
                                dp.state = 1;
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    trace_all_lasers(world);
}

/// Trace laser beams (`91..93`, `95`) bouncing off mirrors (`94`).
/// Ported from `src/lasers.c`.
fn trace_all_lasers(world: &mut SimWorld) {
    const LASER_PORT: [(i32, i32); 4] = [(51, 26), (26, 51), (-1, 26), (26, -1)];
    const DIRS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
    const REFLECTION: [[usize; 4]; 4] = [
        [4, 4, 1, 3],
        [0, 4, 4, 2],
        [3, 1, 4, 4],
        [4, 0, 2, 4],
    ];

    let laser_ids: Vec<PartId> = world
        .static_ids
        .iter()
        .copied()
        .filter(|&id| world.part(id).map(|p| matches!(p.part_type, 91 | 92 | 93)).unwrap_or(false))
        .collect();

    for lid in laser_ids {
        let (pos, frame, state) = match world.part(lid) {
            Some(p) => (p.pos, (p.saved_frame.clamp(0, 3)) as usize, p.state),
            None => continue,
        };
        let mut path = Vec::new();
        if state != 0 {
            let mut dir = frame;
            let mut cx = pos.0 + LASER_PORT[dir].0;
            let mut cy = pos.1 + LASER_PORT[dir].1;
            path.push((cx, cy));
            for _ in 0..8 {
                let (dx, dy) = DIRS[dir];
                let mut hit_mirror = None;
                let mut best_t = 600i32;
                for &oid in &world.static_ids {
                    if oid == lid {
                        continue;
                    }
                    if let Some(o) = world.part(oid) {
                        let (x0, y0, x1, y1) = o.bounds();
                        let t = if dx > 0 && cy >= y0 && cy <= y1 && x0 > cx {
                            Some(x0 - cx)
                        } else if dx < 0 && cy >= y0 && cy <= y1 && x1 < cx {
                            Some(cx - x1)
                        } else if dy > 0 && cx >= x0 && cx <= x1 && y0 > cy {
                            Some(y0 - cy)
                        } else if dy < 0 && cx >= x0 && cx <= x1 && y1 < cy {
                            Some(cy - y1)
                        } else {
                            None
                        };
                        if let Some(t) = t {
                            if t < best_t {
                                best_t = t;
                                hit_mirror = Some((oid, o.part_type, o.frame.clamp(0, 3) as usize));
                            }
                        }
                    }
                }
                cx += dx * best_t;
                cy += dy * best_t;
                path.push((cx, cy));
                if let Some((_oid, 94, mframe)) = hit_mirror {
                    let next_dir = REFLECTION[mframe][dir];
                    if next_dir >= 4 {
                        break;
                    }
                    dir = next_dir;
                } else {
                    break;
                }
            }
        }
        if let Some(lp) = world.part_mut(lid) {
            lp.beam_path = path;
        }
    }
}
