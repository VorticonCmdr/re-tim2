use super::super::belts_ropes::{belt_partner, rope_direction, update_all_belts_and_ropes};
use super::super::part::PartId;
use super::super::physics;
use super::super::world::SimWorld;
use crate::gfx::framebuffer::SoundEvent;

const CONVEYOR_HUBS: [(i32, i32); 5] = [(16, 8), (23, 9), (32, 9), (41, 8), (47, 9)];
const CONVEYOR_RADII: [i32; 5] = [7, 6, 6, 7, 6];

fn speed_for_mass_13(mass: i32) -> i32 {
    if mass < 2 {
        0x1800
    } else if mass < 6 {
        0x1600
    } else if mass < 10 {
        0x1400
    } else if mass < 21 {
        0x1200
    } else if mass < 121 {
        0x1000
    } else if mass < 151 {
        0x0E00
    } else if mass < 201 {
        0x0C00
    } else if mass < 1801 {
        0x0A00
    } else {
        0x0800
    }
}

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
            world.set_part_outline(id, 0);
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
            let (_, s4, _, _, _, s8, _) = seqs_31(world);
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
            world.set_part_outline(id, 0);
        }
        40 => {
            // Pinwheel (`src/behavior/type40.c:reset_40`).
            if let Some(p) = world.part_mut(id) {
                p.hub = (26, 26);
                p.radius = 3;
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
                        mp.vel.0 += step;
                        if mp.vel.0 > step {
                            mp.vel.0 = step;
                        }
                    } else {
                        mp.vel.0 -= step;
                        if mp.vel.0 < step {
                            mp.vel.0 = -step;
                        }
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
            let spin = world
                .part(target_id)
                .map(|p| if p.span_b[0] != 0 { p.span_b[0] } else { p.state })
                .unwrap_or(0);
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
                    // Exact DOS push helpers (`src/gears.c:7-26`): negative directions compare against `+speed`.
                    let push_pos = |v: &mut i32, s: i32| {
                        *v += s;
                        if *v > s {
                            *v = s;
                        }
                    };
                    let push_neg = |v: &mut i32, s: i32| {
                        *v -= s;
                        if *v < s {
                            *v = -s;
                        }
                    };
                    match dir {
                        0 => push_pos(&mut mp.vel.0, speed),
                        1 => { push_pos(&mut mp.vel.0, half); push_pos(&mut mp.vel.1, half); }
                        2 => push_pos(&mut mp.vel.1, speed),
                        3 => { push_neg(&mut mp.vel.0, half); push_pos(&mut mp.vel.1, half); }
                        4 => push_neg(&mut mp.vel.0, speed),
                        5 => { push_neg(&mut mp.vel.0, half); push_neg(&mut mp.vel.1, half); }
                        6 => push_neg(&mut mp.vel.1, speed),
                        _ => { push_pos(&mut mp.vel.0, half); push_neg(&mut mp.vel.1, half); }
                    }
                }
            }
            true
        }
        // Mandrill Motor (`31` — `src/behavior/type31.c:collide_31`).
        31 => {
            let (flipped, vc, span_a, frame) = match world.part(target_id) {
                Some(t) => ((t.flags2 & 0x10) != 0, t.vertices.len().max(1) as i32, t.span_a[0], t.frame),
                None => return true,
            };
            let eff_edge = if flipped { (vc - edge - 2).rem_euclid(vc) } else { edge };
            if span_a == 0 {
                let (_, s4, s9, _, s7, s8, _) = seqs_31(world);
                if eff_edge < 5 {
                    if let Some(p) = world.part_mut(target_id) {
                        p.span_a[0] = 48;
                        p.state = 0;
                        p.frame = if frame < s4 { s8 } else { s7 };
                    }
                } else if eff_edge == 5 && frame >= s9 && frame < s7 {
                    let kick = if flipped { 0x800 } else { -0x800 };
                    if let Some(mp) = world.part_mut(mover_id) {
                        mp.vel.0 = mp.vel.0.saturating_add(kick);
                    }
                }
            }
            true
        }
        // Trans-Roto-Matic (`89` — `src/behavior/type89.c:collide_89`).
        89 => {
            let (frame, flipped, vc) = match world.part(target_id) {
                Some(t) => (t.frame, (t.flags2 & 0x10) != 0, t.vertices.len().max(4) as i32),
                None => return true,
            };
            if frame == 0 {
                let eff_edge = if flipped {
                    ((vc - edge - 2) % vc + vc) % vc
                } else {
                    edge
                };
                if eff_edge == 0 {
                    if let Some(t) = world.part_mut(target_id) {
                        t.state = 1;
                    }
                }
            }
            true
        }
        _ => true,
    }
}

/// Mandrill Motor (`31`) sequence tags: `(s3, s4, s9, s5, s7, s8, s_end)`.
#[inline]
fn seqs_31(world: &SimWorld) -> (i32, i32, i32, i32, i32, i32, i32) {
    (
        world.anim_start(31, 3),
        world.anim_start(31, 4),
        world.anim_start(31, 9),
        world.anim_start(31, 5),
        world.anim_start(31, 7),
        world.anim_start(31, 8),
        world.anim_start(31, -1),
    )
}

/// Rope pull callback for Mandrill Motor (`31` — `src/behavior/type31.c:pull_31`).
pub fn on_pull_checked_31(world: &mut SimWorld, target_id: PartId, direction: i32) -> bool {
    if (direction & 7) == 1 {
        return false;
    }
    let raw = direction & 0x8006;
    let dir_bits = raw & 0x7FFF;
    let (_, s4, _, _, s7, s8, _) = seqs_31(world);
    let (state, frame, flipped) = match world.part(target_id) {
        Some(p) => (p.state, p.frame, (p.flags2 & 0x10) != 0),
        None => return false,
    };
    if dir_bits == 2 {
        return true;
    }
    if dir_bits == 4 {
        if frame == s8 {
            if let Some(p) = world.part_mut(target_id) {
                p.frame = s7;
            }
        } else if state != 0 || frame >= s4 {
            return true;
        }
    }
    if raw == 4 && state == 0 {
        if let Some(p) = world.part_mut(target_id) {
            p.state = if flipped { 1 } else { -1 };
        }
    }
    false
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
            // Trans-Roto-Matic (`src/behavior/type89.c:pull_89`): directional horizontal pull triggers cycle.
            if (direction & 7) == 1 {
                return;
            }
            let h = direction & 0x18;
            if let Some(p) = world.part_mut(target_id) {
                let flipped = (p.flags2 & 0x10) != 0;
                if (flipped && h == 0x08) || (!flipped && h == 0x10) {
                    p.state = 1;
                }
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
            }
        }
        // Mouse Motor / Hamster Cage (`6` — `src/behavior/type6.c:update_6`).
        6 => {
            let state = match world.part(id) {
                Some(p) => p.state,
                None => return,
            };
            // Wake up if Curie Cat (`12`) is nearby (`src/behavior/type6.c:42`).
            if state == 0 {
                let cats: Vec<PartId> = world
                    .find_neighbors(id, 0x1000, -16, 16, 0, 0)
                    .into_iter()
                    .map(|(qid, _, _)| qid)
                    .collect();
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
            } else {
                // Idle sniff/blink animation (`src/behavior/type6.c:117-140`).
                let rf = world.run_frames as i32;
                if let Some(p) = world.part_mut(id) {
                    if p.frame > 0 {
                        p.frame += 1;
                        if p.frame >= start {
                            p.frame = 0;
                        }
                    } else {
                        if p.timer <= 0 {
                            p.timer = 120;
                        }
                        p.timer -= 1;
                        if p.timer <= 0 {
                            p.frame = 1.min(start.saturating_sub(1));
                            p.timer = 40 + ((rf * 31 + id as i32 * 17) % 200);
                        }
                    }
                }
            }
        }
        // Jack-in-the-box (`13` — `src/behavior/type13.c:update_13`).
        13 => {
            let s4 = world.anim_start(13, 4).max(1);
            let s5 = world.anim_start(13, 5).max(s4 + 1);
            let s13 = world.anim_start(13, 13).max(world.anim_count(13) as i32 - 1);
            let (mut state, mut frame, mut span_a, pos, flipped) = match world.part(id) {
                Some(p) => (p.state, p.frame, p.span_a[0], p.pos, (p.flags2 & 0x10) != 0),
                None => return,
            };
            if frame >= s5 {
                if frame < s13 {
                    frame += 1;
                    if let Some(p) = world.part_mut(id) {
                        p.frame = frame;
                    }
                }
            } else if state != 0 {
                if let Some(partner) = belt_partner(world, id) {
                    if let Some(pp) = world.part(partner) {
                        if matches!(pp.part_type, 14 | 86) && pp.prev_frame == pp.old_frame {
                            state = 0;
                            if let Some(p) = world.part_mut(id) {
                                p.state = 0;
                            }
                        }
                    }
                }
                if state != 0 {
                    let dec = (flipped && state >= 0) || (!flipped && state < 0);
                    frame = if dec { frame - 1 } else { frame + 1 };
                    if frame == s5 {
                        frame = s4;
                        span_a += 1;
                    } else if frame <= 0 {
                        frame = s5 - 1;
                        span_a += 1;
                    }
                    let req = 8 >> ((state.abs() >> 1).min(3));
                    if span_a >= req {
                        frame = s5;
                    }
                    if let Some(p) = world.part_mut(id) {
                        p.frame = frame;
                        p.span_a[0] = span_a;
                    }
                }
            }
            if frame >= s5 && frame <= s5 + 2 {
                const OFFSETS_13: [i32; 3] = [-21, -34, -59];
                let top_off = OFFSETS_13[(frame - s5) as usize];
                super::apply_effects(world, id, 0, 0, 31, top_off, 0);
                let wake_54 = world.anim_start(54, 8);
                let targets = world.find_in_box(Some(id), 0x3000, pos.0, pos.1 + top_off, pos.0 + 31, pos.1);
                for tid in targets {
                    let (tflags, ttype, tmass) = match world.part(tid) {
                        Some(t) => (t.flags, t.part_type, t.mass),
                        None => continue,
                    };
                    if (tflags & 0x4000) == 0 {
                        let spd = speed_for_mass_13(tmass);
                        if let Some(tp) = world.part_mut(tid) {
                            tp.vel.0 = if flipped { spd } else { -spd };
                            tp.vel.1 = -spd;
                            if ttype == 54 && tp.frame < wake_54 {
                                tp.frame = wake_54;
                            }
                        }
                    }
                }
                if frame == s5 {
                    world.sound_queue.push(SoundEvent::PlaySfx(3021));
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
            let (mut state, l4, l5) = match world.part(id) {
                Some(p) => (p.state, p.links[4], p.links[5]),
                None => return,
            };
            if state != 0 {
                if let Some(partner) = belt_partner(world, id) {
                    if let Some(pp) = world.part(partner) {
                        if matches!(pp.part_type, 14 | 86) && pp.prev_frame == pp.old_frame {
                            state = 0;
                            if let Some(p) = world.part_mut(id) {
                                p.state = 0;
                            }
                        }
                    }
                }
            }
            let count = world.anim_count(26) as i32;
            let mut seq_starts = [4i32; 5];
            let mut scan = 3i32;
            for s in &mut seq_starts {
                scan += 1;
                while scan < count && world.frame_end(26, scan) == 0 {
                    scan += 1;
                }
                *s = scan.min(count.max(1));
            }
            let di = usize::from(l4.is_some()) | (usize::from(l5.is_some()) << 1);
            if let Some(p) = world.part_mut(id) {
                if state != 0 {
                    let s_lo = seq_starts[di];
                    let s_hi = seq_starts[di + 1].max(s_lo + 1);
                    if p.frame < 4 || p.frame < s_lo || p.frame >= s_hi {
                        p.frame = s_lo;
                    } else if state > 0 {
                        p.frame += 1;
                        if p.frame >= s_hi {
                            p.frame = s_lo;
                        }
                    } else if p.frame <= s_lo {
                        p.frame = s_hi - 1;
                    } else {
                        p.frame -= 1;
                    }
                } else {
                    p.frame = di as i32;
                }
            }
            for target in [l4, l5].into_iter().flatten() {
                if let Some(tp) = world.part_mut(target) {
                    tp.state = state;
                }
            }
        }
        // Mandrill Motor (`31` — `src/behavior/type31.c:update_31`).
        31 => {
            let (_, s4, s9, s5, s7, s8, s_end) = seqs_31(world);
            let (state, frame, prev_frame, span_a, flipped, timer) = match world.part(id) {
                Some(p) => (p.state, p.frame, p.prev_frame, p.span_a[0], (p.flags2 & 0x10) != 0, p.timer),
                None => return,
            };
            if let Some(partner) = belt_partner(world, id) {
                if let Some(pp) = world.part_mut(partner) {
                    if (pp.flags2 & 0x800) == 0 {
                        pp.state = if frame >= s9 && frame < s7 { state * 2 } else { 0 };
                    }
                }
            }
            let mut new_frame = frame;
            if span_a > 0 {
                let ns = span_a - 1;
                let mut new_state = state;
                if ns == 0 {
                    if frame >= s8 {
                        new_frame = 0;
                    } else {
                        new_state = if flipped { 1 } else { -1 };
                        new_frame = s5;
                    }
                } else {
                    new_frame = frame + 1;
                    if new_frame == s8 {
                        new_frame = s7;
                    } else if new_frame == s_end {
                        new_frame = s8;
                    }
                }
                if let Some(p) = world.part_mut(id) {
                    p.span_a[0] = ns;
                    p.state = new_state;
                    p.frame = new_frame;
                }
            } else if state != 0 {
                if new_frame < s4 {
                    new_frame = s4 - 1;
                }
                new_frame += 1;
                if new_frame == s7 {
                    new_frame = s5;
                }
                if let Some(p) = world.part_mut(id) {
                    p.frame = new_frame;
                }
            } else {
                let mut t = if timer <= 0 { 120 } else { timer };
                if new_frame == 0 {
                    t -= 1;
                    if t <= 0 {
                        new_frame = 1;
                        t = 40 + (world.rand_u16() as i32 % 200);
                    }
                } else if new_frame < s4 {
                    new_frame += 1;
                    if new_frame == s4 {
                        new_frame = 0;
                    }
                }
                if let Some(p) = world.part_mut(id) {
                    p.frame = new_frame;
                    p.timer = t;
                }
            }
            if new_frame != prev_frame {
                reset(world, id, 31);
            }
        }
        // Pinwheel (`40` — `src/behavior/type40.c:update_40`).
        40 => {
            let (state, flipped) = match world.part_mut(id) {
                Some(p) => {
                    p.state = 0;
                    if p.span_b[0] > 0 {
                        p.span_b[0] -= 1;
                        if p.span_b[0] > 0 {
                            p.state = 1;
                        }
                    }
                    (p.state, (p.flags2 & 0x10) != 0)
                }
                None => return,
            };
            if let Some(partner) = belt_partner(world, id) {
                if let Some(pp) = world.part_mut(partner) {
                    if (pp.flags2 & 0x800) == 0 {
                        pp.state = if state == 0 {
                            0
                        } else if flipped {
                            -2
                        } else {
                            2
                        };
                    }
                }
            }
            if state != 0 {
                let nf = world.part(id).map(|p| p.frame + 1).unwrap_or(1);
                let end = world.frame_end(40, nf) == -1;
                if let Some(p) = world.part_mut(id) {
                    p.frame = if end { 1 } else { nf };
                }
            } else if let Some(p) = world.part_mut(id) {
                p.frame = 0;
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
        // Trans-Roto-Matic (`89` — `src/behavior/type89.c:update_89`).
        89 => {
            let (state, frame, pos, flipped, force, rope_info) = match world.part(id) {
                Some(p) => (
                    p.state,
                    p.frame,
                    p.pos,
                    (p.flags2 & 0x10) != 0,
                    p.force,
                    p.ropes[0].as_ref().map(|r| (r.owner, r.first, r.last, r.first_slot, r.last_slot)),
                ),
                None => return,
            };
            if state == 0 && frame == 0 {
                return;
            }
            let nf = frame + 1;
            if let Some(p) = world.part_mut(id) {
                p.frame = nf;
            }
            if nf > 6 && nf < 9 {
                const OFFSETS_89: [[i32; 3]; 2] = [[8, 4, 0], [75, 79, 83]];
                let idx = (nf - 7) as usize;
                let (x0, x1, push_vx) = if flipped {
                    (pos.0 + 0x40, pos.0 + OFFSETS_89[1][idx], 0x1000)
                } else {
                    (pos.0 + OFFSETS_89[0][idx], pos.0 + 0x14, -0x1000)
                };
                let targets = world.find_in_box(Some(id), 0x3000, x0, pos.1 + 7, x1, pos.1 + 18);
                for tid in targets {
                    let (tflags, ttype) = match world.part(tid) {
                        Some(t) => (t.flags, t.part_type),
                        None => continue,
                    };
                    if (tflags & 0x4000) == 0 {
                        let tv = physics::part_term_vel(world, ttype);
                        if let Some(tp) = world.part_mut(tid) {
                            tp.vel.0 += push_vx;
                            physics::limit_velocity(tv, tp);
                            if ttype == 54 {
                                tp.span_a[0] = 1;
                            }
                        }
                    } else if ttype == 6 {
                        activate_6(world, tid);
                    } else if ttype == 15 {
                        super::creatures::activate_15(world, tid);
                    } else if ttype == 78 {
                        if let Some(tp) = world.part_mut(tid) {
                            tp.state = 1;
                        }
                    }
                }
            }
            if nf < 9 {
                reset(world, id, 89);
                update_all_belts_and_ropes(world);
                if let Some(partner) = belt_partner(world, id) {
                    if let Some(pp) = world.part_mut(partner) {
                        if (pp.flags2 & 0x800) == 0 {
                            pp.state = if (2..=7).contains(&nf) {
                                if flipped { -2 } else { 2 }
                            } else {
                                0
                            };
                        }
                    }
                }
                if let Some((owner, first, last, fslot, lslot)) = rope_info {
                    let (side, partner_opt, pslot) = if first == Some(id) {
                        (0usize, last, lslot as i32)
                    } else {
                        (1usize, first, fslot as i32)
                    };
                    if let Some(pid) = partner_opt {
                        let dir = rope_direction(world, owner, side, true);
                        let _ = super::on_pull_checked(world, id, pid, pslot, dir, 0, force.abs());
                    }
                }
            } else {
                if let Some(p) = world.part_mut(id) {
                    p.span_a[0] = 0;
                    p.state = 0;
                    p.frame = 0;
                }
                reset(world, id, 89);
                update_all_belts_and_ropes(world);
            }
        }
        // Roto-Trans Converter (`90` — `src/behavior/type90.c:update_90`).
        90 => {
            const ANCHOR_Y_90: [[i32; 9]; 2] = [
                [3, 3, 6, 10, 11, 10, 6, 3, -1],
                [66, 66, 63, 56, 55, 56, 60, 63, 67],
            ];
            let (state, old_frame, vflip, rope_info) = match world.part(id) {
                Some(p) => (
                    p.state,
                    p.frame,
                    (p.flags2 & 0x20) != 0,
                    p.ropes[0].as_ref().map(|r| (r.owner, r.first, r.last, r.first_slot, r.last_slot)),
                ),
                None => return,
            };
            if state == 0 {
                return;
            }
            let inc = (vflip && state <= 0) || (!vflip && state > 0);
            let mut nf = if inc { old_frame + 1 } else { old_frame - 1 };
            if nf == 9 || nf == 0 {
                if let Some(p) = world.part_mut(id) {
                    p.state = 0;
                    p.frame = 0;
                }
                reset(world, id, 90);
                update_all_belts_and_ropes(world);
                return;
            }
            if nf < 0 {
                nf += 9;
            }
            if let Some(p) = world.part_mut(id) {
                p.frame = nf;
            }
            let row = usize::from(vflip);
            let reverse = ANCHOR_Y_90[row][nf.clamp(0, 8) as usize]
                > ANCHOR_Y_90[row][old_frame.clamp(0, 8) as usize];
            if let Some((owner, first, last, fslot, lslot)) = rope_info {
                let (side, partner_opt, pslot) = if first == Some(id) {
                    (0usize, last, lslot as i32)
                } else {
                    (1usize, first, fslot as i32)
                };
                if let Some(pid) = partner_opt {
                    let dir = rope_direction(world, owner, side, reverse);
                    let _ = super::on_pull_checked(world, id, pid, pslot, dir, 0, 143_360_000);
                }
            }
            reset(world, id, 90);
            update_all_belts_and_ropes(world);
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
