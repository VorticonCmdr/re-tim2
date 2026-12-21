use super::super::belts_ropes::belt_partner;
use super::super::part::PartId;
use super::super::world::SimWorld;
use crate::gfx::framebuffer::SoundEvent;

const CONVEYOR_HUBS: [(i32, i32); 5] = [(16, 8), (23, 9), (32, 9), (41, 8), (47, 9)];
const CONVEYOR_RADII: [i32; 5] = [7, 6, 6, 7, 6];

/// Reset metadata for rotational/belt-drive parts (`5, 6, 13, 14, 26, 31, 40, 50, 86, 89, 90`).
pub fn reset(world: &mut SimWorld, id: PartId, ptype: u16) {
    match ptype {
        5 => {
            // Conveyor belt (`src/behavior/type5.c:reset_5`).
            if let Some(p) = world.part_mut(id) {
                let idx = ((p.default_size.0 - 32) / 16).clamp(0, 4) as usize;
                p.hub = CONVEYOR_HUBS[idx];
                p.radius = CONVEYOR_RADII[idx];
                p.frame = (idx as i32) * 5;
                p.saved_frame = p.frame;
            }
        }
        6 => {
            // Mouse Motor / Hamster Cage (`src/behavior/type6.c:reset_6`).
            if let Some(p) = world.part_mut(id) {
                p.hub = (if (p.flags2 & 0x10) != 0 { 11 } else { 37 }, 11);
                p.radius = 6;
            }
        }
        13 => {
            // Jack-in-the-box (`src/behavior/type13.c:reset_13`).
            if let Some(p) = world.part_mut(id) {
                p.hub = (if (p.flags2 & 0x10) != 0 { 18 } else { 12 }, 18);
                p.radius = 8;
            }
        }
        14 => {
            if let Some(p) = world.part_mut(id) {
                p.hub = (17, 17);
                p.radius = 5;
            }
        }
        86 => {
            if let Some(p) = world.part_mut(id) {
                p.hub = (8, 8);
                p.radius = 3;
            }
        }
        26 => {
            // Generator (`src/behavior/type26.c:reset_26`).
            let (l4, l5) = match world.part(id) {
                Some(p) => (p.links[4], p.links[5]),
                None => return,
            };
            if let Some(p) = world.part_mut(id) {
                p.hub = (73, 14);
                p.radius = 8;
                p.frame = 0;
                if l4.is_some() { p.frame |= 1; }
                if l5.is_some() { p.frame |= 2; }
            }
        }
        31 => {
            // Mandrill Motor (`src/behavior/type31.c:reset_31`).
            let s4 = world.anim_start(31, 4);
            let s8 = world.anim_start(31, 8);
            if let Some(p) = world.part_mut(id) {
                let flipped = (p.flags2 & 0x10) != 0;
                p.hub = (if flipped { 71 } else { 34 }, 66);
                p.radius = 7;
                if p.frame < s4 || p.frame == s8 {
                    p.anchors[0] = (if flipped { 3 } else { 98 }, 66);
                } else {
                    p.anchors[0] = (if flipped { 9 } else { 92 }, 71);
                }
            }
        }
        40 => {
            // Pinwheel (`src/behavior/type40.c`).
            if let Some(p) = world.part_mut(id) {
                p.hub = (if (p.flags2 & 0x10) != 0 { 12 } else { 22 }, 18);
                p.radius = 6;
            }
        }
        50 => {
            // Electric Motor (`src/behavior/type50.c:reset_50`).
            if let Some(p) = world.part_mut(id) {
                p.hub = (if (p.flags2 & 0x10) != 0 { 56 } else { 9 }, 29);
                p.radius = 8;
            }
        }
        89 => {
            // Trans-Roto-Matic (`src/behavior/type89.c:reset_89`).
            const ANCHOR_X_89: [[i32; 9]; 2] = [
                [80, 80, 84, 88, 92, 96, 92, 88, 84],
                [2, 2, -2, -6, -10, -14, -10, -6, -2],
            ];
            let f_outline = if let Some(p) = world.part_mut(id) {
                let flipped = (p.flags2 & 0x10) != 0;
                let idx = p.frame.clamp(0, 8) as usize;
                let row = usize::from(flipped);
                p.anchors[0] = (ANCHOR_X_89[row][idx], 12);
                p.hub = (if flipped { 37 } else { 45 }, 31);
                p.radius = 7;
                usize::from(p.frame > 3)
            } else {
                return;
            };
            world.set_part_outline(id, f_outline);
        }
        90 => {
            // Roto-Trans Converter (`src/behavior/type90.c:reset_90`).
            const ANCHOR_Y_90: [[i32; 9]; 2] = [
                [3, 3, 6, 10, 11, 10, 6, 3, -1],
                [66, 66, 63, 56, 55, 56, 60, 63, 67],
            ];
            if let Some(p) = world.part_mut(id) {
                let vflip = (p.flags2 & 0x20) != 0;
                let idx = p.frame.clamp(0, 8) as usize;
                let row = usize::from(vflip);
                p.anchors[0] = (11, ANCHOR_Y_90[row][idx]);
                p.hub = (10, if vflip { 12 } else { 57 });
                p.radius = 7;
            }
            world.set_part_outline(id, 0);
        }
        _ => {}
    }
}

/// Rebuild gear meshing across all `14` and `86` gears (`src/gears.c:reset_gear`).
pub fn reset_all_gears(world: &mut SimWorld) {
    let ids: Vec<PartId> = world
        .static_ids
        .iter()
        .chain(world.dynamic_ids.iter())
        .copied()
        .collect();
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
}

/// Ported from `src/behavior/type6.c:activate_6`.
pub fn activate_6(world: &mut SimWorld, cage_id: PartId) {
    if let Some(p) = world.part_mut(cage_id) {
        p.state = if (p.flags2 & 0x10) != 0 { -1 } else { 1 };
        p.span_a[0] = 100;
    }
}

/// Collision callbacks for motor/gear parts.
pub fn on_collide(
    world: &mut SimWorld,
    mover_id: PartId,
    target_id: PartId,
    target_type: u16,
    edge: i32,
    impact_angle: i32,
) -> bool {
    match target_type {
        // Conveyor Belt (`5` — `src/behavior/type5.c:collide_5`): push top in `+state`, bottom in `-state`.
        5 => {
            let state = world.part(target_id).map(|p| p.state).unwrap_or(0);
            let m_flags2 = world.part(mover_id).map(|p| p.flags2).unwrap_or(0);
            let ang_i16 = impact_angle as i16;
            let top_hit = (edge == 0 && (m_flags2 & 0x1000) == 0) || (-2048..=2048).contains(&ang_i16);
            let bot_hit = edge == 2 && (m_flags2 & 0x1000) == 0;
            if state != 0 && (top_hit || bot_hit) {
                let step = state.abs() << 11;
                let dir = if top_hit { state.signum() } else { -state.signum() };
                if let Some(mp) = world.part_mut(mover_id) {
                    if dir > 0 {
                        mp.vel.0 = (mp.vel.0 + step).min(step);
                    } else {
                        mp.vel.0 = (mp.vel.0 - step).max(-step);
                    }
                }
            }
            true
        }
        // Mouse Motor / Hamster Cage (`6`): ANY bump wakes the mouse up! (`src/behavior/type6.c:collide_6`)
        6 => {
            activate_6(world, target_id);
            true
        }
        // Gears (`14`, `86`): tangential push; pop balloons & blimps (`src/gears.c:collide_gear`).
        14 | 86 => {
            let spin = world.part(target_id).map(|p| p.span_b[0].max(p.state)).unwrap_or(0);
            if spin != 0 {
                let mtype = world.part(mover_id).map(|p| p.part_type).unwrap_or(0);
                if matches!(mtype, 4 | 109) {
                    if let Some(mp) = world.part_mut(mover_id) {
                        mp.state = 1;
                    }
                    return true;
                } else if mtype == 79 {
                    if let Some(mp) = world.part_mut(mover_id) {
                        mp.state = 2;
                    }
                    return true;
                }
                let dir = if spin > 0 { edge } else { (edge + 4) & 7 };
                let speed = 0x1000;
                let half = speed >> 1;
                if let Some(mp) = world.part_mut(mover_id) {
                    match dir {
                        0 => mp.vel.0 = (mp.vel.0 + speed).min(speed),
                        1 => { mp.vel.0 = (mp.vel.0 + half).min(half); mp.vel.1 = (mp.vel.1 + half).min(half); }
                        2 => mp.vel.1 = (mp.vel.1 + speed).min(speed),
                        3 => { mp.vel.0 = (mp.vel.0 - half).max(-half); mp.vel.1 = (mp.vel.1 + half).min(half); }
                        4 => mp.vel.0 = (mp.vel.0 - speed).max(-speed),
                        5 => { mp.vel.0 = (mp.vel.0 - half).max(-half); mp.vel.1 = (mp.vel.1 - half).max(-half); }
                        6 => mp.vel.1 = (mp.vel.1 - speed).max(-speed),
                        _ => { mp.vel.0 = (mp.vel.0 + half).min(half); mp.vel.1 = (mp.vel.1 - half).max(-half); }
                    }
                }
            }
            true
        }
        // Mandrill Motor (`31`): hitting the cage wakes/resets it.
        31 => {
            if let Some(p) = world.part_mut(target_id) {
                if p.span_a[0] == 0 {
                    p.span_a[0] = 48;
                    p.state = if (p.flags2 & 0x10) != 0 { 1 } else { -1 };
                }
            }
            true
        }
        _ => true,
    }
}

/// Rope pull callbacks (`pull_31`, `pull_89`, `pull_90`).
pub fn on_pull(world: &mut SimWorld, target_id: PartId, target_type: u16, direction: i32) {
    match target_type {
        31 => {
            // Pulling down on the banana shade starts Pavlov Mandrill pedaling!
            if (direction & 4) != 0 {
                if let Some(p) = world.part_mut(target_id) {
                    if p.state == 0 {
                        p.state = if (p.flags2 & 0x10) != 0 { 1 } else { -1 };
                    }
                }
            }
        }
        89 => {
            // Trans-Roto-Matic: rope pull spins the output wheel.
            if let Some(p) = world.part_mut(target_id) {
                p.state = if (p.flags2 & 0x10) != 0 { -2 } else { 2 };
                p.span_b[0] = 24;
            }
        }
        90 => {
            // Roto-Trans Converter: reacts passively to belt drive.
        }
        _ => {}
    }
}

/// Per-tick updates for motors, conveyors, gears, jack-in-the-box, generator, mandrill, pinwheel.
pub fn update(world: &mut SimWorld, id: PartId, ptype: u16) {
    match ptype {
        // Conveyor belt (`5` — `src/behavior/type5.c:update_5`).
        5 => {
            // Stop conveyor if connected gear stopped rotating.
            if let Some(partner) = belt_partner(world, id) {
                if let Some(pp) = world.part(partner) {
                    if matches!(pp.part_type, 14 | 86) && pp.prev_frame == pp.old_frame && pp.state == 0 {
                        if let Some(p) = world.part_mut(id) {
                            p.state = 0;
                        }
                    }
                }
            }
            let count = world.anim_count(5).max(1) as i32;
            let (state, size_w) = match world.part(id) {
                Some(p) => (p.state, p.size.0),
                None => return,
            };
            if state != 0 {
                let idx = ((size_w - 32) / 16).clamp(0, 4);
                let idle_f = idx * 5;
                let run_start = (idle_f + 1).min(count - 1);
                let run_end = (idle_f + 5).min(count);
                if let Some(p) = world.part_mut(id) {
                    if state > 0 {
                        p.frame += 1;
                        if p.frame < run_start || p.frame >= run_end {
                            p.frame = run_start;
                        }
                    } else if p.frame <= run_start || p.frame >= run_end {
                        p.frame = (run_end - 1).max(idle_f);
                    } else {
                        p.frame -= 1;
                    }
                }
                // Continuously push dynamic parts resting on top of the conveyor.
                let (cx0, cy0, cx1, _cy1) = world.part(id).unwrap().bounds();
                let riders = world.find_in_box(Some(id), 0x1000, cx0, cy0 - 6, cx1, cy0 + 4);
                let push = if state > 0 { 0x600 } else { -0x600 };
                for rid in riders {
                    if let Some(rp) = world.part_mut(rid) {
                        rp.vel.0 = (rp.vel.0 + push / 3).clamp(-0x1200, 0x1200);
                    }
                }
            }
        }
        // Mouse Motor / Hamster Cage (`6` — `src/behavior/type6.c:update_6`).
        6 => {
            let (state, pos) = match world.part(id) {
                Some(p) => (p.state, p.pos),
                None => return,
            };
            // Wake up if Curie Cat (`12`) is nearby!
            if state == 0 {
                let cats = world.find_in_box(Some(id), 0x1000, pos.0 - 16, pos.1 - 16, pos.0 + 48, pos.1 + 48);
                for cid in cats {
                    if world.part(cid).map(|c| c.part_type == 12).unwrap_or(false) {
                        activate_6(world, id);
                        break;
                    }
                }
            }
            let state = world.part(id).map(|p| p.state).unwrap_or(0);
            // Drive belt partner at 2x speed.
            if let Some(partner) = belt_partner(world, id) {
                if let Some(pp) = world.part_mut(partner) {
                    if (pp.flags2 & 0x800) == 0 {
                        pp.state = state * 2;
                    }
                }
            }
            let run_start = world.anim_start(6, 6);
            let run_end = world.anim_count(6) as i32;
            let start = if run_start > 0 && run_start < run_end { run_start } else { 1.min(run_end.saturating_sub(1)) };
            if state != 0 {
                if let Some(p) = world.part_mut(id) {
                    if p.frame < start {
                        p.frame = start;
                    } else {
                        p.frame += 1;
                        if p.frame >= run_end {
                            p.frame = start;
                        }
                    }
                    p.span_a[0] -= 1;
                    if p.span_a[0] <= 0 {
                        p.state = 0;
                        p.frame = 0;
                    }
                }
            }
        }
        // Jack-in-the-box (`13` — `src/behavior/type13.c:update_13`).
        13 => {
            let pop_frame = world.anim_start(13, 5).max(3);
            let max_frame = world.anim_start(13, 13).max(world.anim_count(13) as i32 - 1);
            let (state, frame, pos, size) = match world.part(id) {
                Some(p) => (p.state, p.frame, p.pos, p.size),
                None => return,
            };
            if frame >= pop_frame {
                if frame == pop_frame {
                    // Pop open! Launch objects sitting on top into the air.
                    let targets = world.find_in_box(
                        Some(id),
                        0x1000,
                        pos.0 - 4,
                        pos.1 - 48,
                        pos.0 + size.0.max(32) + 4,
                        pos.1 + 8,
                    );
                    for tid in targets {
                        if let Some(tp) = world.part_mut(tid) {
                            tp.vel.1 = -0x2400;
                        }
                    }
                    super::apply_effects(world, id, -8, size.0 + 8, -59, 0);
                    world.sound_queue.push(SoundEvent::PlaySfx(3021));
                }
                if frame < max_frame {
                    if let Some(p) = world.part_mut(id) {
                        p.frame += 1;
                    }
                }
            } else if state != 0 {
                if let Some(p) = world.part_mut(id) {
                    p.frame += 1;
                    if p.frame >= pop_frame {
                        p.frame = pop_frame;
                    }
                }
            }
        }
        // Gears (`14`, `86` — recursive `propagate_gear` + `animate_gear` with jam detection from `src/gears.c:112-192`).
        14 | 86 => {
            let (state, visited, links) = match world.part(id) {
                Some(p) => (p.state, (p.flags2 & 0x40) != 0, [p.links[0], p.links[1], p.links[2], p.links[3]]),
                None => return,
            };
            if state != 0 && !visited {
                if let Some(p) = world.part_mut(id) {
                    p.flags2 |= 0x40;
                }
                let mut jam = false;
                for l in links.into_iter().flatten() {
                    jam = propagate_gear(world, id, l, false, jam);
                }
                if jam {
                    if let Some(p) = world.part_mut(id) {
                        p.state = 0;
                    }
                }
                animate_gear(world, id, jam);
            }
        }
        // Generator (`26` — `src/behavior/type26.c:update_26`).
        26 => {
            let state = world.part(id).map(|p| p.state).unwrap_or(0);
            let count = world.anim_count(26) as i32;
            if state != 0 {
                if let Some(p) = world.part_mut(id) {
                    let start = 4.min(count.saturating_sub(1));
                    p.frame += 1;
                    if p.frame < start || p.frame >= count {
                        p.frame = start;
                    }
                }
                super::electric_light::propagate_outlet_power(world, id);
            } else {
                // Idle outlet socket indicator frame.
                let (l4, l5) = match world.part(id) {
                    Some(p) => (p.links[4], p.links[5]),
                    None => return,
                };
                if let Some(p) = world.part_mut(id) {
                    p.frame = (if l4.is_some() { 1 } else { 0 }) | (if l5.is_some() { 2 } else { 0 });
                }
            }
        }
        // Mandrill Motor (`31` — `src/behavior/type31.c:update_31`).
        31 => {
            let state = world.part(id).map(|p| p.state).unwrap_or(0);
            if let Some(partner) = belt_partner(world, id) {
                if let Some(pp) = world.part_mut(partner) {
                    if (pp.flags2 & 0x800) == 0 {
                        pp.state = state * 2;
                    }
                }
            }
            let count = world.anim_count(31) as i32;
            if let Some(p) = world.part_mut(id) {
                if p.span_a[0] > 0 {
                    p.span_a[0] -= 1;
                }
                if state != 0 {
                    let start = 4.min(count.saturating_sub(1));
                    p.frame += 1;
                    if p.frame < start || p.frame >= count {
                        p.frame = start;
                    }
                }
            }
        }
        // Pinwheel (`40`).
        40 => {
            let (state, decay) = match world.part(id) {
                Some(p) => (p.state, p.span_b[0]),
                None => return,
            };
            if let Some(partner) = belt_partner(world, id) {
                if let Some(pp) = world.part_mut(partner) {
                    if (pp.flags2 & 0x800) == 0 {
                        pp.state = state;
                    }
                }
            }
            let count = world.anim_count(40).max(1) as i32;
            if let Some(p) = world.part_mut(id) {
                if state != 0 {
                    p.frame = (p.frame + 1) % count;
                    if decay > 0 {
                        p.span_b[0] -= 1;
                        if p.span_b[0] <= 0 {
                            p.state = 0;
                        }
                    }
                }
            }
        }
        // Electric Motor (`50` — `src/behavior/type50.c:update_50`).
        50 => {
            let (state, flipped) = match world.part(id) {
                Some(p) => (p.state, (p.flags2 & 0x10) != 0),
                None => return,
            };
            if let Some(partner) = belt_partner(world, id) {
                if let Some(pp) = world.part_mut(partner) {
                    if (pp.flags2 & 0x800) == 0 {
                        pp.state = if state == 0 { 0 } else if flipped { -2 } else { 2 };
                    }
                }
            }
            let count = world.anim_count(50).max(1) as i32;
            let loop_start = world.anim_start(50, 3).max(1).min(count - 1);
            if let Some(p) = world.part_mut(id) {
                if state != 0 {
                    p.frame += 1;
                    if p.frame >= count {
                        p.frame = loop_start;
                    }
                } else {
                    p.frame = 0;
                }
            }
        }
        // Trans-Roto-Matic (`89`).
        89 => {
            let (state, timer) = match world.part(id) {
                Some(p) => (p.state, p.span_b[0]),
                None => return,
            };
            if let Some(partner) = belt_partner(world, id) {
                if let Some(pp) = world.part_mut(partner) {
                    pp.state = state;
                }
            }
            let count = world.anim_count(89).max(1) as i32;
            if let Some(p) = world.part_mut(id) {
                if state != 0 {
                    p.frame = (p.frame + 1) % count;
                    if timer > 0 {
                        p.span_b[0] -= 1;
                        if p.span_b[0] <= 0 {
                            p.state = 0;
                        }
                    }
                }
            }
        }
        // Roto-Trans Converter (`90`).
        90 => {
            let state = world.part(id).map(|p| p.state).unwrap_or(0);
            let count = world.anim_count(90).max(1) as i32;
            if state != 0 {
                if let Some(p) = world.part_mut(id) {
                    p.frame = (p.frame + 1) % count;
                }
                // Shorten attached rope (`ropes[0]`) to pull attached object upward.
                let rope_owner = world.part(id).and_then(|p| p.ropes[0].as_ref().map(|r| r.owner));
                if let Some(rid) = rope_owner {
                    if let Some(rp) = world.part_mut(rid) {
                        if let Some(r) = &mut rp.ropes[0] {
                            r.length = (r.length - 1).max(16);
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

/// Ported from `src/gears.c:propagate_gear`.
fn propagate_gear(world: &mut SimWorld, from_id: PartId, to_id: PartId, belt_drive: bool, mut jam: bool) -> bool {
    let (p_type, p_state) = match world.part(from_id) {
        Some(p) => (p.part_type, p.state),
        None => return jam,
    };
    let (q_type, q_state, q_flags2, q_links) = match world.part(to_id) {
        Some(q) => (q.part_type, q.state, q.flags2, [q.links[0], q.links[1], q.links[2], q.links[3]]),
        None => return jam,
    };
    let q_is_gear = matches!(q_type, 14 | 86);
    let mut spin = if belt_drive { p_state } else { -p_state };
    if !belt_drive && q_is_gear && q_type != p_type {
        if p_type == 14 && spin.abs() != 4 {
            spin <<= 1;
        } else if p_type == 86 && spin.abs() != 1 {
            spin >>= 1;
        }
    }
    if q_state != 0 {
        if q_is_gear && q_state != spin {
            jam = true;
        }
    } else if let Some(qp) = world.part_mut(to_id) {
        qp.state = spin;
    }
    if q_is_gear && (q_flags2 & 0x40) == 0 {
        if let Some(qp) = world.part_mut(to_id) {
            qp.flags2 |= 0x40;
        }
        for next in q_links.into_iter().flatten() {
            let skip = world
                .part(next)
                .map(|n| (n.flags2 & 0x40) != 0 || (n.flags2 & 0x800) != 0)
                .unwrap_or(true);
            if !skip {
                jam = propagate_gear(world, to_id, next, false, jam);
            }
        }
        if let Some(partner) = belt_partner(world, to_id) {
            let skip = world
                .part(partner)
                .map(|n| (n.flags2 & 0x40) != 0 || (n.flags2 & 0x800) != 0)
                .unwrap_or(true);
            if !skip {
                jam = propagate_gear(world, to_id, partner, true, jam);
            }
        }
    }
    jam
}

/// Ported from `src/gears.c:animate_gear`.
fn animate_gear(world: &mut SimWorld, id: PartId, jam: bool) {
    let (state, links) = match world.part_mut(id) {
        Some(p) => {
            if p.state > 0 {
                p.frame = if p.frame == 0 { 2 } else if p.frame >= 4 { 1 } else { p.frame + 1 };
            } else if p.state < 0 {
                p.frame = if p.frame <= 1 { 4 } else { p.frame - 1 };
            }
            let st = p.state;
            p.span_b[0] = st;
            p.state = 0;
            (st, [p.links[0], p.links[1], p.links[2], p.links[3]])
        }
        None => return,
    };
    let _ = state;
    let mut neighbors: Vec<PartId> = links.into_iter().flatten().collect();
    if let Some(bp) = belt_partner(world, id) {
        neighbors.push(bp);
    }
    for qid in neighbors {
        let info = world.part(qid).map(|q| (q.part_type, q.state, q.flags2));
        if let Some((qtype, qstate, qflags2)) = info {
            if qstate != 0 && (qflags2 & 0x800) == 0 {
                if jam {
                    if let Some(qp) = world.part_mut(qid) {
                        qp.state = 0;
                    }
                }
                if matches!(qtype, 14 | 86) {
                    animate_gear(world, qid, jam);
                }
            }
        }
    }
}
