pub mod air_fire;
pub mod creatures;
pub mod electric_light;
pub mod mechanical;
pub mod motors;
pub mod ropes_levers;

use super::part::PartId;
use super::world::SimWorld;

/// Reset a single part's behavior-specific metadata (hubs, anchors, fuse contacts, outlet frame bits).
/// Matches the `reset_*` callbacks in `src/partdefs.c`.
pub fn reset_part_behavior(world: &mut SimWorld, id: PartId) {
    let ptype = match world.part(id) {
        Some(p) => p.part_type,
        None => return,
    };
    match ptype {
        5 | 6 | 13 | 14 | 26 | 31 | 40 | 50 | 86 | 89 | 90 => motors::reset(world, id, ptype),
        3 | 11 | 17 | 23 | 37 | 72 | 77 | 108 | 139 => ropes_levers::reset(world, id, ptype),
        4 | 16 | 18 | 19 | 22 | 24 | 36 | 45 | 51 | 55 | 62 | 70 | 74 | 75 | 78 | 79 | 80 | 109 | 138 => {
            air_fire::reset(world, id, ptype);
        }
        20 | 21 | 25 | 27 | 29 | 30 | 34 | 38 | 67 | 81 | 91 | 92 | 93 | 94 | 95 | 96 | 120 | 148 => {
            electric_light::reset(world, id, ptype);
        }
        12 | 15 | 32 | 33 | 42 | 54 | 58 | 61 | 65 | 66 => creatures::reset(world, id, ptype),
        35 | 39 | 53 | 57 | 64 | 73 | 88 | 97 | 98 | 116 | 117 | 119 | 136 | 137 => {
            mechanical::reset(world, id, ptype);
        }
        _ => {}
    }
}

/// Rebuild gear meshing and laser beams (called on load, edit, and run start).
pub fn reset_all_links(world: &mut SimWorld) {
    motors::reset_all_gears(world);
    electric_light::trace_all_lasers(world);
}

/// Compute the 4 idle start frames for Laser Mixer (`95`) matching `src/lasers.c:152-174`.
pub fn mixer_idle_frames(world: &SimWorld) -> [i32; 4] {
    let mut out = [0i32; 4];
    let mut f = 0i32;
    let count = world.anim_count(95) as i32;
    for side in 0..4 {
        for seq in 0..8 {
            if seq == 0 {
                out[side] = f;
            }
            loop {
                f += 1;
                if f >= count || world.frame_end(95, f) != 0 {
                    break;
                }
            }
        }
    }
    out
}

/// Complete per-type flip/rotate callbacks ported from `src/partdefs.c` (`flip_*`).
pub fn flip_part_behavior(world: &mut SimWorld, id: PartId, dir: u16) {
    let (ptype, frame, saved_frame, flags, flags2) = match world.part(id) {
        Some(p) => (p.part_type, p.frame, p.saved_frame, p.flags, p.flags2),
        None => return,
    };
    match ptype {
        // Diagonal walls / inclines (`src/walls.c:flip_wall`).
        2 | 99 | 100 | 101 | 102 | 126 => {
            if let Some(p) = world.part_mut(id) {
                if dir != 0 {
                    p.flags2 ^= 0x10;
                    p.saved_flags2 = p.flags2;
                }
            }
        }
        // Teeter-totters (`3`, `139` — `src/behavior/type3.c:flip_3`):
        // toggle tilt frame `0 <-> 2` ONLY (never set `flags2 & 0x10`!).
        3 | 139 => {
            if let Some(p) = world.part_mut(id) {
                if dir != 0 {
                    p.frame = if p.frame != 0 { 0 } else { 2 };
                    p.saved_frame = p.frame;
                }
            }
        }
        // Electric Switch (`21` — `src/behavior/type21.c:flip_21`).
        21 => {
            if let Some(p) = world.part_mut(id) {
                p.frame = if p.frame < 4 { 4 } else { 0 };
                p.saved_frame = p.frame;
            }
        }
        // Boat Cleat (`23`) & Roto-Trans Converter (`90`): V-flip only (`flags2 ^= 0x20`).
        23 | 90 => {
            if let Some(p) = world.part_mut(id) {
                if dir != 0 {
                    p.flags2 ^= 0x20;
                    p.saved_flags2 = p.flags2;
                }
            }
        }
        // Cannon (`18` — `src/behavior/type18.c:flip_18`): 6 aim angles, rotate only.
        18 => {
            if dir == 15 {
                let starts: [i32; 6] = [
                    world.anim_start(18, 1),
                    world.anim_start(18, 4),
                    world.anim_start(18, 7),
                    world.anim_start(18, 34),
                    world.anim_start(18, 41),
                    world.anim_start(18, 47),
                ];
                let idx = starts.iter().position(|&s| s == frame).unwrap_or(0);
                // Match DOS rotation cycle: 0->1->4->3->5->2->0
                let next_idx = match idx {
                    0 => 1,
                    1 => 4,
                    4 => 3,
                    3 => 5,
                    5 => 2,
                    _ => 0,
                };
                if let Some(p) = world.part_mut(id) {
                    p.frame = starts[next_idx];
                    p.saved_frame = p.frame;
                }
            }
        }
        // Rocket (`36` — `src/behavior/type36.c:flip_36`): cycle 3 orientation frames.
        36 => {
            if dir == 15 {
                let s0 = world.anim_start(36, 2);
                let s1 = world.anim_start(36, 12);
                let s2 = world.anim_start(36, 25);
                let nf = if frame == s0 {
                    s1
                } else if frame == s1 {
                    s2
                } else {
                    s0
                };
                if let Some(p) = world.part_mut(id) {
                    p.frame = nf;
                    p.saved_frame = nf;
                }
            }
        }
        // Missile (`70` — `src/behavior/type70.c:flip_70`): cycle 3 orientation frames.
        70 => {
            if dir == 15 {
                let s0 = world.anim_start(70, 2);
                let s1 = world.anim_start(70, 13);
                let s2 = world.anim_start(70, 18);
                let orient = usize::from(saved_frame >= s1) + usize::from(saved_frame >= s2);
                let nf = [s0, s1, s2][(orient + 1) % 3];
                if let Some(p) = world.part_mut(id) {
                    p.frame = nf;
                    p.saved_frame = nf;
                }
            }
        }
        // Curved Pipe Wall (`47`) & Large Curved Pipe (`57`): `0->2->3->1->0`.
        47 | 57 => {
            if dir == 15 {
                let nf = match frame {
                    0 => 2,
                    1 => 0,
                    2 => 3,
                    _ => 1,
                };
                if let Some(p) = world.part_mut(id) {
                    p.frame = nf;
                    p.saved_frame = nf;
                }
            }
        }
        // Thumb Tack (`53` — `src/behavior/type53.c:flip_53`): 4 orientations.
        53 => {
            if dir == 15 {
                let s0 = world.anim_start(53, 6);
                let s1 = world.anim_start(53, 8);
                let s2 = world.anim_start(53, 11);
                let s3 = world.anim_start(53, 13);
                let nf = if frame < s1 {
                    s3
                } else if frame < s2 {
                    s2
                } else if frame < s3 {
                    s0
                } else {
                    s1
                };
                if let Some(p) = world.part_mut(id) {
                    p.frame = nf;
                    p.saved_frame = nf;
                }
            }
        }
        // Accelerator Tube (`88` — `src/behavior/type88.c:flip_88`).
        88 => {
            if dir == 15 {
                let s_vert = world.anim_start(88, 21).max(1);
                if let Some(p) = world.part_mut(id) {
                    if p.frame < s_vert {
                        p.frame = s_vert;
                        if (p.flags2 & 0x20) == 0 {
                            p.flags2 |= 0x10;
                        }
                        p.flags2 &= !0x20;
                    } else {
                        p.frame = 0;
                        if (p.flags2 & 0x10) != 0 {
                            p.flags2 |= 0x20;
                        }
                        p.flags2 &= !0x10;
                    }
                    p.saved_frame = p.frame;
                    p.saved_flags2 = p.flags2;
                }
            }
        }
        // Lasers (`91..93`) & Angled Mirror (`94`): 4 orientations `0..3`.
        91 | 92 | 93 | 94 => {
            if dir == 15 {
                let nf = (frame + 1) & 3;
                if let Some(p) = world.part_mut(id) {
                    p.frame = nf;
                    p.saved_frame = nf;
                }
            }
        }
        // Laser Mixer (`95` — `src/lasers.c:flip_mixer`).
        95 => {
            if dir == 15 {
                let mf = mixer_idle_frames(world);
                let nf = if frame == mf[0] {
                    mf[1]
                } else if frame == mf[1] {
                    mf[2]
                } else if frame == mf[2] {
                    mf[3]
                } else {
                    mf[0]
                };
                if let Some(p) = world.part_mut(id) {
                    p.frame = nf;
                    p.saved_frame = nf;
                }
            }
        }
        // Type 117 (`src/behavior/type117.c:flip_117`).
        117 => {
            if dir == 15 {
                if let Some(p) = world.part_mut(id) {
                    let nf = (p.frame + 7) % 56;
                    p.frame = nf;
                    p.saved_frame = nf;
                }
            }
        }
        // Type 119 (`src/behavior/type119.c:flip_119`).
        119 => {
            if dir == 15 {
                if let Some(p) = world.part_mut(id) {
                    let nf = (p.frame + 1) % 8;
                    p.frame = nf;
                    p.saved_frame = nf;
                }
            }
        }
        // Standard H-flip / V-flip parts (`src/defaults.c:default_flip`).
        _ => {
            if let Some(p) = world.part_mut(id) {
                match dir {
                    1 if (flags & 0x400) != 0 => p.flags2 ^= 0x10,
                    2 if (flags & 0x200) != 0 => p.flags2 ^= 0x20,
                    15 => {
                        if (flags & 0x600) == 0x600 {
                            if (flags2 & 0x10) != 0 {
                                if (flags2 & 0x20) != 0 {
                                    p.flags2 ^= 0x10;
                                } else {
                                    p.flags2 ^= 0x20;
                                }
                            } else if (flags2 & 0x20) != 0 {
                                p.flags2 ^= 0x20;
                            } else {
                                p.flags2 ^= 0x10;
                            }
                        } else if (flags & 0x400) != 0 {
                            p.flags2 ^= 0x10;
                        } else if (flags & 0x200) != 0 {
                            p.flags2 ^= 0x20;
                        }
                    }
                    _ => {}
                }
                p.saved_flags2 = p.flags2;
            }
        }
    }
}

/// Collision hook for interactive part types (`src/behavior/type*.c`, `src/gears.c`, `src/pipes.c`).
/// Returns `true` to perform default bounce response, or `false` to suppress it (e.g. springboard,
/// switch, pipe entry, pool pocket).
pub fn on_collide(
    world: &mut SimWorld,
    mover_id: PartId,
    target_id: PartId,
    edge: i32,
    impact_angle: i32,
) -> bool {
    let target_type = match world.part(target_id) {
        Some(p) if (p.flags2 & 0x2000) == 0 && (p.flags3 & 0x4000) == 0 => p.part_type,
        _ => return true,
    };
    if let Some(mp) = world.part_mut(mover_id) {
        mp.contact_part = Some(target_id);
        mp.edge = edge;
        mp.impact_angle = impact_angle;
        // Super Ball (`59` — `src/behavior/type59.c:collide_59`): squash on bounce.
        if mp.part_type == 59 {
            let ang = (impact_angle as u16) & 0xFFFF;
            if ang == 0 || ang == 0x8000 {
                mp.frame = 2;
            } else if ang == 0x4000 || ang == 0xC000 {
                mp.frame = 1;
            }
        }
    }

    match target_type {
        59 => {
            if let Some(tp) = world.part_mut(target_id) {
                let ang = (impact_angle.wrapping_add(0x8000) as u16) & 0xFFFF;
                if ang == 0 || ang == 0x8000 {
                    tp.frame = 2;
                } else if ang == 0x4000 || ang == 0xC000 {
                    tp.frame = 1;
                }
            }
            true
        }
        5 | 6 | 14 | 26 | 31 | 40 | 86 | 89 => {
            motors::on_collide(world, mover_id, target_id, target_type, edge, impact_angle)
        }
        3 | 37 | 77 | 139 => {
            ropes_levers::on_collide(world, mover_id, target_id, target_type, edge, impact_angle)
        }
        4 | 16 | 19 | 22 | 51 | 55 | 70 | 74 | 78 | 79 | 109 => {
            air_fire::on_collide(world, mover_id, target_id, target_type, edge, impact_angle)
        }
        20 | 21 | 25 | 81 => {
            electric_light::on_collide(world, mover_id, target_id, target_type, edge, impact_angle)
        }
        12 | 15 | 32 | 33 | 42 | 52 | 54 | 58 | 61 | 65 | 66 => {
            creatures::on_collide(world, mover_id, target_id, target_type, edge, impact_angle)
        }
        35 | 39 | 53 | 57 | 64 | 73 | 88 | 97 | 98 | 116 | 117 | 119 | 136 | 137 => {
            mechanical::on_collide(world, mover_id, target_id, target_type, edge, impact_angle)
        }
        _ => true,
    }
}

/// Rope pull callback dispatch (`src/partdefs.c:pull_*`, `src/tension.c`).
/// Returns `true` if the target blocked the pull.
pub fn on_pull_checked(
    world: &mut SimWorld,
    puller_id: PartId,
    target_id: PartId,
    slot: i32,
    direction: i32,
    mass: i32,
    force: i32,
) -> bool {
    let target_type = match world.part(target_id) {
        Some(p) if (p.flags2 & 0x2000) == 0 => p.part_type,
        _ => return false,
    };
    match target_type {
        3 | 11 | 17 | 72 | 108 | 139 => {
            ropes_levers::on_pull_checked(world, puller_id, target_id, target_type, slot, direction, mass, force)
        }
        4 | 22 | 75 | 79 => {
            air_fire::on_pull_checked(world, puller_id, target_id, target_type, direction, force)
        }
        27 | 29 => electric_light::on_pull_checked(world, target_id, target_type, direction),
        31 => motors::on_pull_checked_31(world, target_id, direction),
        89 | 90 => {
            motors::on_pull(world, target_id, target_type, direction);
            false
        }
        _ => false,
    }
}

pub fn on_pull(
    world: &mut SimWorld,
    puller_id: PartId,
    target_id: PartId,
    slot: i32,
    direction: i32,
    mass: i32,
    force: i32,
) {
    let _ = on_pull_checked(world, puller_id, target_id, slot, direction, mass, force);
}

/// Ported from `src/rolling.c:rolling_frames`.
#[inline]
pub fn is_rolling_ball(p: &crate::sim::part::Part) -> bool {
    match p.part_type {
        0 | 9 | 68 | 28 | 44 => true,
        87 => (5..=20).contains(&p.frame),
        _ => false,
    }
}

/// Dispatch a single part's per-tick behavior update.
pub fn update_part_behavior(world: &mut SimWorld, id: PartId, ptype: u16) {
    match ptype {
        // Rolling balls (`src/rolling.c`).
        0 | 9 | 28 | 43 | 44 | 59 | 63 | 68 | 87 => update_ball(world, id, ptype),
        5 | 6 | 13 | 14 | 26 | 31 | 40 | 50 | 86 | 89 | 90 => {
            motors::update(world, id, ptype);
        }
        3 | 23 | 37 | 72 | 77 | 108 | 139 => {
            ropes_levers::update(world, id, ptype);
        }
        4 | 16 | 18 | 19 | 22 | 24 | 36 | 41 | 45 | 51 | 55 | 62 | 69 | 70 | 74 | 75 | 78
        | 79 | 80 | 109 | 138 => {
            air_fire::update(world, id, ptype);
        }
        20 | 21 | 25 | 27 | 29 | 30 | 34 | 38 | 67 | 81 | 91 | 92 | 93 | 95 | 96 | 107
        | 120 | 148 => {
            electric_light::update(world, id, ptype);
        }
        12 | 15 | 32 | 33 | 42 | 54 | 58 | 61 | 65 | 66 => {
            creatures::update(world, id, ptype);
        }
        35 | 39 | 64 | 73 | 88 | 116 | 117 | 137 => {
            mechanical::update(world, id, ptype);
        }
        _ => {}
    }
}

/// Exact DOS `_step_machine` static passes and dynamic Coffee Pot pre-pass (`src/motion.asm:3030-3163`).
pub fn update_static_and_coffee_behaviors(world: &mut SimWorld) {
    let static_ids = world.static_ids.clone();
    let dyn_ids = world.dynamic_ids.clone();

    // Pass 1 (`L1c9f`): drain `force_queue` (sorted descending by force), then recycle.
    let mut i = 0;
    while i < world.force_queue.len() {
        let id = world.force_queue[i].0;
        i += 1;
        let run = world
            .part(id)
            .filter(|p| (p.flags2 & 0x2040) == 0)
            .map(|p| p.part_type);
        if let Some(ptype) = run {
            update_part_behavior(world, id, ptype);
        }
    }
    world.recycle_forces();

    // Propagate electrical power sources before static drivers so electric motors (`50`) see live power.
    for &id in &static_ids {
        let ptype = match world.part(id) {
            Some(p) if (p.flags2 & 0x2000) == 0 => p.part_type,
            _ => continue,
        };
        if matches!(ptype, 21 | 26 | 38 | 96 | 120) {
            electric_light::propagate_outlet_power(world, id);
        }
    }

    // Pass 3 (`L1ce6`): static drivers with `(flags2 & 0x0800) != 0 && (flags2 & 0x2040) == 0`.
    for &id in &static_ids {
        let run = world
            .part(id)
            .filter(|p| (p.flags2 & 0x0800) != 0 && (p.flags2 & 0x2040) == 0)
            .map(|p| p.part_type);
        if let Some(ptype) = run {
            update_part_behavior(world, id, ptype);
        }
    }

    // Pass 4 (`L1d32`): gears (`14 | 86`) with `(flags2 & 0x2040) == 0`.
    for &id in &static_ids {
        let run = world
            .part(id)
            .filter(|p| matches!(p.part_type, 14 | 86) && (p.flags2 & 0x2040) == 0)
            .map(|p| p.part_type);
        if let Some(ptype) = run {
            update_part_behavior(world, id, ptype);
        }
    }

    // Pass 5 (`L1d83`): remaining static parts with `(flags2 & 0x2840) == 0`.
    for &id in &static_ids {
        let run = world
            .part(id)
            .filter(|p| (p.flags2 & 0x2840) == 0)
            .map(|p| p.part_type);
        if let Some(ptype) = run {
            update_part_behavior(world, id, ptype);
        }
    }

    // Pass 6 (`L1dc9`): dynamic Coffee Pots (`62`) only.
    for &id in &dyn_ids {
        let run = world
            .part(id)
            .filter(|p| p.part_type == 62 && (p.flags2 & 0x2000) == 0)
            .map(|p| p.part_type);
        if let Some(ptype) = run {
            update_part_behavior(world, id, ptype);
        }
    }
}

/// Ported from `src/rolling.c`.
fn update_ball(world: &mut SimWorld, id: PartId, ptype: u16) {
    let gravity = world.gravity;
    let Some(p) = world.part_mut(id) else { return };
    if ptype == 63 {
        // Pool ball (`damp_velocity`): zero gravity, gradual velocity damping when gravity != 0.
        if gravity != 0 {
            if p.vel.0 > 0 {
                p.vel.0 = (p.vel.0 - (p.vel.0 >> 8) - 8).max(0);
            } else if p.vel.0 < 0 {
                p.vel.0 = (p.vel.0 - (p.vel.0 >> 8) + 8).min(0);
            }
            if p.vel.1 > 0 {
                p.vel.1 = (p.vel.1 - (p.vel.1 >> 8) - 8).max(0);
            } else if p.vel.1 < 0 {
                p.vel.1 = (p.vel.1 - (p.vel.1 >> 8) + 8).min(0);
            }
        }
        return;
    }
    if ptype == 43 {
        // Pinball: subtle idle glint animation.
        if p.frame > 0 {
            p.frame += 1;
            if p.frame >= 4 {
                p.frame = 0;
            }
        }
        return;
    }
    if ptype == 59 {
        // Super Ball (`src/behavior/type59.c:update_59`): restore round frame after bounce squash.
        if p.frame != 0 {
            p.frame = 0;
        }
        return;
    }
    let scale = if matches!(ptype, 28 | 44 | 87) { 2 } else { 1 };
    let delta = if (p.flags & 1) != 0 {
        let d = p.pos.0 - p.prev_pos.0;
        p.span_b[0] = d * scale;
        d
    } else if (p.flags & 2) != 0 {
        let d = p.vel.0 >> 9;
        p.span_b[0] = if scale == 2 { d } else { d / 2 };
        d
    } else {
        p.span_b[0]
    };
    p.span_a[0] = p.span_a[0].wrapping_add(delta);
    let mask = if ptype == 9 { 15 } else { 7 };
    if ptype == 87 {
        if p.frame >= 5 && p.frame <= 20 {
            p.frame = p.saved_frame + ((p.span_a[0] / 6) & 7);
        }
    } else {
        p.frame = (p.span_a[0] / 6) & mask;
    }
}

/// Ported from `src/ignite.c:activate_nearby`.
/// Lights fuses, pops balloons/blimps, heats coffee pots, activates nitroglycerine, startles cat.
pub fn activate_nearby(world: &mut SimWorld, source_id: PartId, left: i32, right: i32, top: i32, bottom: i32) {
    let (sx, sy) = match world.part(source_id) {
        Some(p) => p.pos,
        None => return,
    };
    let x0 = sx + left;
    let x1 = sx + right;
    let y0 = sy + top;
    let y1 = sy + bottom;

    // Pass 1 (`find_contacts`): light fuse parts (`flags3 & 4`) whose contact point lies inside `[x0..=x1, y0..=y1]`.
    let fuse_ids: Vec<PartId> = world
        .static_ids
        .iter()
        .chain(world.dynamic_ids.iter())
        .copied()
        .filter(|&qid| {
            if qid == source_id {
                return false;
            }
            let Some(q) = world.part(qid) else { return false };
            if (q.flags2 & 0x2000) != 0 || (q.flags3 & 0x4000) != 0 {
                return false;
            }
            if (q.flags3 & 4) == 0 || q.state != 0 {
                return false;
            }
            let fx = q.pos.0 + q.contact.0;
            let fy = q.pos.1 + q.contact.1;
            fx >= x0 && fx <= x1 && fy >= y0 && fy <= y1
        })
        .collect();
    for qid in fuse_ids {
        if let Some(q) = world.part_mut(qid) {
            if q.state == 0 {
                q.state = 1;
            }
        }
    }

    // Pass 2 (`find_in_box`): pop balloons, heat coffee pots, detonate nitro, ignite blimps, startle cat.
    let nearby = world.find_in_box(Some(source_id), 0x3000, x0, y0, x1, y1);
    for qid in nearby {
        let qtype = match world.part(qid) {
            Some(q) => q.part_type,
            None => continue,
        };
        match qtype {
            4 | 62 => {
                if let Some(q) = world.part_mut(qid) {
                    q.state = 1;
                }
            }
            74 => {
                air_fire::detonate_nitro(world, qid);
            }
            109 => {
                if let Some(q) = world.part_mut(qid) {
                    q.state = 2;
                }
            }
            12 => {
                // Curie Cat (`src/ignite.c:21-29`): jump to scared frame on flame proximity.
                let s_idle1 = world.anim_start(12, 9);
                let frame = world.part(qid).map(|q| q.frame).unwrap_or(0);
                let side_tag = if frame < s_idle1 { 4 } else { 14 };
                let s_scared = world.anim_start(12, side_tag);
                if let Some(q) = world.part_mut(qid) {
                    if q.frame < s_scared {
                        q.frame = s_scared;
                        q.span_a[0] = 0;
                    }
                }
            }
            _ => {}
        }
    }
}

/// Ported from `src/behavior/effects.c:apply_effects` & `apply_effect`.
/// Triggers bump-activated devices inside a source-relative effect box using the DOS push direction (`effect`: 0 = up, 1 = down).
pub fn apply_effects(
    world: &mut SimWorld,
    source_id: PartId,
    effect: i32,
    left: i32,
    right: i32,
    top: i32,
    bottom: i32,
) {
    use super::trig::between;
    let (sx, sy) = match world.part(source_id) {
        Some(p) => p.pos,
        None => return,
    };
    let eff_l = sx + left;
    let eff_r = sx + right;
    let eff_t = sy + top;
    let eff_b = sy + bottom;
    let nearby = world.find_in_box(Some(source_id), 0x3000, eff_l, eff_t, eff_r, eff_b);
    for qid in nearby {
        let (qtype, qpos, qframe, qstate, qflags2) = match world.part(qid) {
            Some(q) => (q.part_type, q.pos, q.frame, q.state, q.flags2),
            None => continue,
        };
        let flipped = (qflags2 & 0x10) != 0;
        let qx = qpos.0;
        let qy = qpos.1;
        match qtype {
            6 => motors::activate_6(world, qid),
            15 => creatures::activate_15(world, qid),
            16 => {
                if qstate == 0 {
                    let (a, b) = if flipped { (25, 45) } else { (0, 20) };
                    if between(qx + a, eff_l, eff_r) || between(qx + b, eff_l, eff_r) {
                        if let Some(q) = world.part_mut(qid) {
                            q.state = 1;
                        }
                    }
                }
            }
            37 | 77 => {
                if qstate == 0 {
                    let (a, b) = if flipped { (32, 54) } else { (0, 22) };
                    if between(qx + a, eff_l, eff_r) || between(qx + b, eff_l, eff_r) {
                        if let Some(q) = world.part_mut(qid) {
                            q.state = 1;
                        }
                    }
                }
            }
            25 => {
                if qstate == 0 && effect == 1 {
                    let (a, b) = if flipped { (25, 35) } else { (10, 20) };
                    if between(qx + a, eff_l, eff_r) || between(qx + b, eff_l, eff_r) {
                        if let Some(q) = world.part_mut(qid) {
                            q.state = 1;
                        }
                    }
                }
            }
            22 => {
                if qstate == 0 && effect == 1
                    && (between(qx + 11, eff_l, eff_r) || between(qx + 27, eff_l, eff_r))
                {
                    if let Some(q) = world.part_mut(qid) {
                        q.state = 1;
                    }
                }
            }
            21 => {
                if between(qx + 4, eff_l, eff_r) || between(qx + 12, eff_l, eff_r) {
                    let do_toggle = (qframe < 4 && effect == 1 && between(qy + 7, eff_t, eff_b))
                        || (qframe >= 4 && effect == 0 && between(qy + 25, eff_t, eff_b));
                    if do_toggle {
                        electric_light::toggle_switch_21(world, qid);
                    }
                }
            }
            78 => {
                if qstate == 0
                    && (between(qy + 8, eff_t, eff_b) || between(qy + 24, eff_t, eff_b))
                    && (between(qx, eff_l, eff_r)
                        || between(qx + 10, eff_l, eff_r)
                        || between(qx + 32, eff_l, eff_r)
                        || between(qx + 46, eff_l, eff_r))
                {
                    if let Some(q) = world.part_mut(qid) {
                        q.state = 1;
                    }
                }
            }
            137 => {
                if qstate == 0
                    && (between(qy, eff_t, eff_b) || between(qy + 10, eff_t, eff_b))
                {
                    let (a, b) = if flipped { (26, 37) } else { (11, 22) };
                    if between(qx + a, eff_l, eff_r) || between(qx + b, eff_l, eff_r) {
                        if let Some(q) = world.part_mut(qid) {
                            q.state = 1;
                        }
                    }
                }
            }
            3 | 139 => {
                let mut new_state = None;
                if effect == 1 {
                    match qframe {
                        0 => {
                            if (between(qx + 52, eff_l, eff_r) || between(qx + 79, eff_l, eff_r))
                                && (between(qy, eff_t, eff_b) || between(qy + 14, eff_t, eff_b))
                            {
                                new_state = Some(1);
                            }
                        }
                        1 => {
                            if between(qy + 16, eff_t, eff_b) || between(qy + 23, eff_t, eff_b) {
                                if between(qx + 52, eff_l, eff_r) || between(qx + 79, eff_l, eff_r) {
                                    new_state = Some(1);
                                }
                                if between(qx, eff_l, eff_r) || between(qx + 22, eff_l, eff_r) {
                                    new_state = Some(-1);
                                }
                            }
                        }
                        2 => {
                            if (between(qx, eff_l, eff_r) || between(qx + 22, eff_l, eff_r))
                                && (between(qy, eff_t, eff_b) || between(qy + 14, eff_t, eff_b))
                            {
                                new_state = Some(-1);
                            }
                        }
                        _ => {}
                    }
                } else {
                    match qframe {
                        0 => {
                            if (between(qx, eff_l, eff_r) || between(qx + 22, eff_l, eff_r))
                                && (between(qy + 27, eff_t, eff_b) || between(qy + 38, eff_t, eff_b))
                            {
                                new_state = Some(1);
                            }
                        }
                        1 => {
                            if between(qy + 16, eff_t, eff_b) || between(qy + 23, eff_t, eff_b) {
                                if between(qx + 52, eff_l, eff_r) || between(qx + 79, eff_l, eff_r) {
                                    new_state = Some(-1);
                                }
                                if between(qx, eff_l, eff_r) || between(qx + 22, eff_l, eff_r) {
                                    new_state = Some(1);
                                }
                            }
                        }
                        2 => {
                            if (between(qx + 52, eff_l, eff_r) || between(qx + 79, eff_l, eff_r))
                                && (between(qy + 27, eff_t, eff_b) || between(qy + 38, eff_t, eff_b))
                            {
                                new_state = Some(-1);
                            }
                        }
                        _ => {}
                    }
                }
                if let Some(st) = new_state {
                    if let Some(q) = world.part_mut(qid) {
                        q.state = st;
                    }
                }
            }
            _ => {}
        }
    }
}
