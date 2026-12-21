use super::super::part::PartId;
use super::super::physics;
use super::super::world::SimWorld;
use crate::gfx::framebuffer::SoundEvent;

const OFFSETS_42: [i32; 8] = [0, 5, 26, 17, -4, 26, 14, -4];
const OFFSETS_54: [i32; 9] = [5, 2, 11, 5, 4, 4, 8, 10, 3];

/// Curie Cat (`12`) sequence frame indices.
#[inline]
fn seqs_12(world: &SimWorld) -> ([i32; 2], [i32; 2], [i32; 2], [i32; 2], [i32; 2], [i32; 2], [i32; 2]) {
    (
        [world.anim_start(12, 1), world.anim_start(12, 9)],
        [world.anim_start(12, 8), world.anim_start(12, 11)],
        [world.anim_start(12, 7), world.anim_start(12, 12)],
        [world.anim_start(12, 6), world.anim_start(12, 13)],
        [world.anim_start(12, 5), world.anim_start(12, 10)],
        [world.anim_start(12, 4), world.anim_start(12, 14)],
        [world.anim_start(12, 9), world.anim_start(12, -1)],
    )
}

/// Fish Tank (`15`) sequence breakpoints `(s_broken, s_final)`.
#[inline]
fn fish_frames(world: &SimWorld) -> (i32, i32) {
    let count = world.anim_count(15) as i32;
    let mut s_broken = count;
    let mut s_final = count;
    let mut found = 0;
    for f in 1..count {
        if world.frame_end(15, f) != 0 {
            if found == 0 {
                s_broken = f;
                found = 1;
            } else {
                s_final = f;
                break;
            }
        }
    }
    (s_broken, s_final)
}

/// Newton Mouse (`42`) sequence frame indices.
#[inline]
fn seqs_42(world: &SimWorld) -> ([i32; 2], [i32; 2], [i32; 2], [i32; 2], [i32; 2], i32) {
    (
        [world.anim_start(42, 1), world.anim_start(42, 11)],
        [world.anim_start(42, 7), world.anim_start(42, 12)],
        [world.anim_start(42, 8), world.anim_start(42, 13)],
        [world.anim_start(42, 9), world.anim_start(42, 14)],
        [world.anim_start(42, 10), world.anim_start(42, -1)],
        world.anim_start(42, 10),
    )
}

/// Mel Schlemming (`54`) sequence frame indices.
#[inline]
fn seqs_54(world: &SimWorld) -> (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) {
    (
        world.anim_start(54, 20), // idle2
        world.anim_start(54, 25), // walk_pre
        world.anim_start(54, 3),  // walk
        world.anim_start(54, 15), // run_pre
        world.anim_start(54, 16), // run
        world.anim_start(54, 8),  // fall
        world.anim_start(54, 9),  // land
        world.anim_start(54, 11), // splat
        world.anim_start(54, 51), // dead_loop
        world.anim_start(54, -1), // end
    )
}

/// Mel's House (`58`) sequence frame indices.
#[inline]
fn seqs_58(world: &SimWorld) -> ([i32; 2], [i32; 2], [i32; 2], i32, i32) {
    (
        [world.anim_start(58, 5), world.anim_start(58, 4)],
        [world.anim_start(58, 8), world.anim_start(58, 13)],
        [world.anim_start(58, 4), world.anim_start(58, 14)],
        world.anim_start(58, 14),
        world.anim_start(58, -1),
    )
}

/// Alligator (`61`) sequence frame indices.
#[inline]
fn seqs_61(world: &SimWorld) -> ([i32; 2], [i32; 2], [i32; 2], [i32; 2], [i32; 2]) {
    (
        [world.anim_start(61, 1), world.anim_start(61, 6)],
        [world.anim_start(61, 8), world.anim_start(61, 10)],
        [world.anim_start(61, 4), world.anim_start(61, 11)],
        [world.anim_start(61, 12), world.anim_start(61, 13)],
        [world.anim_start(61, 5), world.anim_start(61, -1)],
    )
}

pub fn reset(world: &mut SimWorld, id: PartId, ptype: u16) {
    match ptype {
        // Curie Cat (`12`), Fish Tank (`15`), Cupid (`33`), Newton Mouse (`42`), Alligator (`61`).
        12 | 15 | 33 | 42 | 61 => {
            world.set_part_outline(id, 0);
        }
        // Boris the Bat (`32` — `src/behavior/type32.c:reset_32`).
        32 => {
            let frame = world.part(id).map(|p| p.frame).unwrap_or(0);
            if frame == 0 {
                world.set_part_outline(id, 0);
            } else if let Some(p) = world.part_mut(id) {
                p.vertices.clear();
            }
        }
        // Mel Schlemming (`54` — `src/behavior/type54.c:reset_54`).
        54 => {
            let s_end = world.anim_start(54, -1);
            let frame = if let Some(p) = world.part_mut(id) {
                p.span_a[0] = p.frame;
                p.state = 0;
                p.frame
            } else {
                return;
            };
            world.set_part_outline(id, usize::from(frame == s_end));
        }
        // Mouse Hole (`66` — `src/behavior/type66.c:reset_66`).
        66 => {
            if let Some(p) = world.part_mut(id) {
                p.state = 0;
            }
        }
        _ => {}
    }
}

/// Break Fish Tank (`15` — `src/behavior/type15.c:activate_15`).
pub fn activate_15(world: &mut SimWorld, tank_id: PartId) {
    let (s_broken, _) = fish_frames(world);
    if let Some(p) = world.part_mut(tank_id) {
        if p.frame < s_broken {
            p.frame = s_broken;
            p.vertices.clear();
            world.sound_queue.push(SoundEvent::PlaySfx(3063));
        }
    }
}

fn cupid_pop_check(world: &mut SimWorld, cupid_id: PartId, other_id: PartId, eff_angle: u16) {
    let flipped = match world.part(cupid_id) {
        Some(c) => (c.flags2 & 0x10) != 0,
        None => return,
    };
    let otype = match world.part(other_id) {
        Some(o) => o.part_type,
        None => return,
    };
    if !matches!(otype, 4 | 79 | 109) {
        return;
    }
    let hit = if !flipped {
        (eff_angle & 0x8000) != 0
    } else {
        (eff_angle & 0x8000) == 0
    };
    if hit {
        if let Some(op) = world.part_mut(other_id) {
            op.state = if otype == 79 { 2 } else { 1 };
        }
    }
}

/// Mover self-collision hook for Cupid (`33` — `src/behavior/type33.c:collide_33`).
pub fn on_cupid_mover_collide(world: &mut SimWorld, cupid_id: PartId, other_id: PartId, impact_angle: i32) {
    if let Some(c) = world.part_mut(cupid_id) {
        c.flags2 ^= 0x10;
    }
    reset(world, cupid_id, 33);
    cupid_pop_check(world, cupid_id, other_id, (impact_angle.wrapping_add(0x8000)) as u16);
}

fn mel_handle_contact(world: &mut SimWorld, mel_id: PartId, other_id: PartId, impact_angle: i32) {
    let (_, _, _, _, _, s_fall, s_land, _, _, s_end) = seqs_54(world);
    let (frame, saved_frame, vel, flipped) = match world.part(mel_id) {
        Some(m) => (m.frame, m.saved_frame, m.vel, (m.flags2 & 0x10) != 0),
        None => return,
    };
    let si = (impact_angle as u16) & 0xFFFF;
    if frame >= s_fall && frame < s_land {
        let (otype, ostate) = match world.part(other_id) {
            Some(o) => (o.part_type, o.state),
            None => return,
        };
        if otype == 39 {
            return;
        }
        if (si.wrapping_sub(0x4000) & 0x8000) == 0 {
            return;
        }
        if let Some(m) = world.part_mut(mel_id) {
            if vel.1 < 0x1000 && vel.0.abs() < 0xC00 {
                m.frame = if saved_frame != 0 { saved_frame + 1 } else { 0 };
            } else {
                m.frame = s_land;
                m.span_b[0] = i32::from(vel.1 > 0x1C00);
            }
            if si == 0 {
                m.vel.1 = 0;
                if !(otype == 5 && ostate != 0) {
                    m.vel.0 = 0;
                }
            }
        }
    } else if frame != s_end {
        let should_flip = if flipped {
            (si as i16) < -0x2000i16
        } else {
            (si as i16) > 0x2000i16
        };
        if should_flip {
            if let Some(m) = world.part_mut(mel_id) {
                m.flags2 ^= 0x10;
            }
        }
    }
}

/// Mover self-collision hook for Mel Schlemming (`54` — `src/behavior/type54.c:collide_54`).
pub fn on_mel_mover_collide(world: &mut SimWorld, mel_id: PartId, other_id: PartId, impact_angle: i32) {
    mel_handle_contact(world, mel_id, other_id, impact_angle);
}

/// Post-pipe orientation helper for Mel (`54` — `src/behavior/type54.c:turn_type_54`).
pub fn turn_type_54(world: &mut SimWorld, id: PartId, direction: i32) {
    let (_, _, s_walk, s_run_pre, s_run, s_fall, _, _, _, s_end) = seqs_54(world);
    if let Some(p) = world.part_mut(id) {
        if p.frame == s_end {
            p.frame = p.prev_frame;
        }
        match direction {
            2 | 3 => {
                if p.frame < s_fall {
                    p.frame = s_fall + 1;
                }
            }
            0 | 1 => {
                if p.frame >= s_walk && p.frame < s_fall {
                    p.frame = if p.frame < s_run_pre { s_walk } else { s_run };
                    if direction == 0 {
                        p.flags2 &= !0x10;
                    } else {
                        p.flags2 |= 0x10;
                    }
                }
            }
            _ => {}
        }
    }
}

pub fn on_collide(
    world: &mut SimWorld,
    mover_id: PartId,
    target_id: PartId,
    target_type: u16,
    edge: i32,
    impact_angle: i32,
) -> bool {
    let mtype = world.part(mover_id).map(|p| p.part_type).unwrap_or(0);
    match target_type {
        // Curie Cat (`12` — `src/behavior/type12.c:collide_12`).
        12 => {
            if mtype != 11 {
                let (_, _, _, _, _, s_scared, s_end) = seqs_12(world);
                let side = usize::from(world.part(target_id).map(|t| t.frame >= s_end[0]).unwrap_or(false));
                if let Some(tp) = world.part_mut(target_id) {
                    if tp.frame < s_scared[side] {
                        tp.frame = s_scared[side];
                        tp.span_a[0] = 0;
                    }
                }
            }
            true
        }
        // Fish Tank (`15` — `src/behavior/type15.c:collide_15`).
        15 => {
            let (s_broken, _) = fish_frames(world);
            if world.part(target_id).map(|t| t.frame >= s_broken).unwrap_or(false) {
                true
            } else {
                activate_15(world, target_id);
                false
            }
        }
        // Boris the Bat (`32` — `src/behavior/type32.c:collide_32`).
        32 => {
            if let Some(tp) = world.part_mut(target_id) {
                tp.state = 1;
            }
            true
        }
        // Cupid (`33` — `src/behavior/type33.c:collide_33`).
        33 => {
            cupid_pop_check(world, target_id, mover_id, impact_angle as u16);
            true
        }
        // Newton Mouse (`42` — `src/behavior/type42.c:collide_42`).
        42 => true,
        // Mel Schlemming (`54` — `src/behavior/type54.c:collide_54`).
        54 => {
            if let Some(tp) = world.part_mut(target_id) {
                tp.span_a[0] = 1;
            }
            mel_handle_contact(world, target_id, mover_id, impact_angle);
            true
        }
        // Alligator (`61` — `src/behavior/type61.c:collide_61`).
        61 => {
            let (s_idle, _, s_eat, s_chomp, s_end) = seqs_61(world);
            let (flipped, vc, g_frame) = match world.part(target_id) {
                Some(t) => ((t.flags2 & 0x10) != 0, t.vertices.len().max(1) as i32, t.frame),
                None => return true,
            };
            let eff_edge = if flipped { (vc - edge - 2).rem_euclid(vc) } else { edge };
            let di = usize::from(g_frame >= s_end[0]);
            if eff_edge == 0 || eff_edge == 4 {
                if matches!(mtype, 42 | 54) {
                    if let Some(mp) = world.part_mut(mover_id) {
                        mp.flags2 |= 0x2000;
                    }
                    if let Some(tp) = world.part_mut(target_id) {
                        tp.frame = s_eat[di];
                    }
                    world.sound_queue.push(SoundEvent::PlaySfx(3063));
                    return false;
                } else if eff_edge == 0 {
                    let m_f2 = world.part(mover_id).map(|m| m.flags2).unwrap_or(0);
                    if (m_f2 & 0x1000) == 0 {
                        if let Some(tp) = world.part_mut(target_id) {
                            tp.frame = s_chomp[di];
                        }
                        let tv = physics::part_term_vel(world, mtype);
                        if let Some(mp) = world.part_mut(mover_id) {
                            mp.vel.0 = mp.vel.0.saturating_add(if flipped { -0x600 } else { 0x600 });
                            mp.vel.1 = -0x1600;
                            physics::limit_velocity(tv, mp);
                        }
                        return false;
                    }
                }
            } else if eff_edge == 3 && g_frame >= s_idle[di] && g_frame < s_eat[di] {
                if world.part(mover_id).map(|m| m.vel.1 < -0x400).unwrap_or(false) {
                    if let Some(tp) = world.part_mut(target_id) {
                        tp.frame = s_chomp[di];
                    }
                }
            }
            true
        }
        // Leprechaun (`65` — `src/behavior/type65.c:collide_65`).
        65 => {
            if let Some(tp) = world.part_mut(target_id) {
                tp.state = 1;
                tp.span_b[0] = 4;
            }
            true
        }
        _ => true,
    }
}

pub fn update(world: &mut SimWorld, id: PartId, ptype: u16) {
    match ptype {
        // Curie Cat (`12` — `src/behavior/type12.c:update_12`).
        12 => {
            let (s_idle, s_b1, s_b2, s_b3, s_run, s_scared, s_end) = seqs_12(world);
            let (pos, old_pos, flags, flags2, mut frame, prev_frame, mut span_a, timer) = match world.part(id) {
                Some(p) => (p.pos, p.old_pos, p.flags, p.flags2, p.frame, p.prev_frame, p.span_a[0], p.timer),
                None => return,
            };
            let finish_12 = |world: &mut SimWorld| {
                if world.part(id).map(|p| p.frame).unwrap_or(prev_frame) != prev_frame {
                    world.refresh_part_size(id);
                }
            };
            let falling = (pos.1 - old_pos.1).abs() > 1;
            let mut di = usize::from(frame >= s_end[0]);

            // Upside-down falling recovery.
            if (flags2 & 0x20) != 0 {
                if (flags & 2) != 0 {
                    if let Some(p) = world.part_mut(id) {
                        p.flags2 &= !0x20;
                        p.frame = 0;
                    }
                } else if frame == s_scared[di] {
                    if let Some(p) = world.part_mut(id) {
                        p.frame += 1;
                    }
                }
                finish_12(world);
                return;
            }

            // Idle random blink animations.
            if frame == s_idle[di] {
                let mut t = if timer <= 0 { 120 } else { timer };
                t -= 1;
                if t <= 0 {
                    t = 80 + (world.rand_u16() as i32 % 140);
                    frame = match world.rand_u16() % 3 {
                        0 => s_b1[di],
                        1 => s_b2[di],
                        _ => s_b3[di],
                    };
                }
                if let Some(p) = world.part_mut(id) {
                    p.frame = frame;
                    p.timer = t;
                }
            } else if frame != 0 && frame < s_scared[di] {
                frame += 1;
                if world.frame_end(12, frame) != 0 {
                    frame = s_idle[di];
                }
                if let Some(p) = world.part_mut(id) {
                    p.frame = frame;
                }
            }

            // Air flip check when falling off a ledge.
            if falling && frame < s_run[di] {
                if span_a > 4 {
                    if let Some(p) = world.part_mut(id) {
                        p.flags2 |= 0x20;
                        p.frame = s_scared[di];
                        p.span_a[0] = 0;
                    }
                    finish_12(world);
                    return;
                }
                if let Some(p) = world.part_mut(id) {
                    p.span_a[0] += 1;
                }
                finish_12(world);
                return;
            }

            // Scared leap animation (`s_scared[di] .. s_run[di]`).
            if frame >= s_scared[di] && frame < s_run[di] {
                frame += 1;
                if frame == s_run[di] {
                    frame = s_scared[di] + 1;
                }
                span_a += 1;
                if let Some(p) = world.part_mut(id) {
                    p.frame = frame;
                    p.span_a[0] = span_a;
                }
                if span_a > 12 {
                    let step = if (flags2 & 0x10) != 0 { -44 } else { 44 };
                    let orig_x = world.part(id).map(|p| p.pos.0).unwrap_or(pos.0);
                    if let Some(p) = world.part_mut(id) {
                        p.span_a[0] = 0;
                        p.pos.0 = orig_x + step;
                        p.fixed_x = p.pos.0 << 9;
                    }
                    world.refresh_part_size(id);
                    if world.check_overlap(id) {
                        if let Some(p) = world.part_mut(id) {
                            p.pos.0 = orig_x - step;
                            p.fixed_x = p.pos.0 << 9;
                        }
                        world.refresh_part_size(id);
                        if world.check_overlap(id) {
                            if let Some(p) = world.part_mut(id) {
                                p.pos.0 = orig_x;
                                p.frame = 0;
                                p.fixed_x = p.pos.0 << 9;
                            }
                            world.refresh_part_size(id);
                        } else if let Some(p) = world.part_mut(id) {
                            p.frame = s_run[di];
                            p.flags2 ^= 0x10;
                        }
                    } else if let Some(p) = world.part_mut(id) {
                        p.frame = s_run[di];
                    }
                }
                finish_12(world);
                return;
            }

            // Running animation wrap.
            let running = frame >= s_run[di];
            if running {
                frame += 1;
                if frame == s_end[di] {
                    frame = s_idle[di];
                }
                if let Some(p) = world.part_mut(id) {
                    p.frame = frame;
                }
            }

            // Ground vision: look ahead 400px using exact DOS `find_neighbors` (`src/behavior/type12.c:442-645`).
            if (flags & 1) == 0 || (frame >= s_scared[di] && frame < s_run[di]) {
                finish_12(world);
                return;
            }
            let flipped = (flags2 & 0x10) != 0;
            let (left, right) = if flipped { (-400, 0) } else { (0, 400) };
            let c_pos = world.part(id).map(|p| p.pos).unwrap_or(pos);
            let nearby = world.find_neighbors(id, 0x3000, left, right, 0, 0);
            let (s_broken_15, _) = fish_frames(world);
            let open_can_67 = world.anim_count(67).saturating_sub(1) as i32;
            for (vid, sep_x, _sep_y) in nearby {
                let (vtype, vpos, vframe) = match world.part(vid) {
                    Some(v) => (v.part_type, v.pos, v.frame),
                    None => continue,
                };
                let mut threshold: i32 = -1;
                match vtype {
                    42 => {
                        let dx = (vpos.0 - c_pos.0) + 16;
                        let dy = vpos.1 - c_pos.1;
                        let (lo, hi) = if flipped {
                            (if frame >= s_end[di] - 1 { -30 } else { -4 }, 54)
                        } else {
                            (34, if frame >= s_end[di] - 1 { 86 } else { 54 })
                        };
                        if dx > lo && dx < hi && dy > 10 && dy < 40 {
                            if let Some(m) = world.part_mut(vid) {
                                m.flags2 |= 0x2000;
                            }
                            if di == 0 {
                                di = 1;
                                let nf = (frame + s_idle[1] - s_idle[0]).min(s_end[1] - 1);
                                if let Some(p) = world.part_mut(id) {
                                    p.frame = if nf >= s_end[1] { s_idle[1] } else { nf };
                                }
                            }
                            continue;
                        } else if dy > 10 {
                            threshold = if running { 400 } else { 340 };
                        }
                    }
                    15 => {
                        threshold = if vframe >= s_broken_15 { 292 } else { 96 };
                    }
                    67 => {
                        if vframe == open_can_67 {
                            threshold = 224;
                        }
                    }
                    _ => {}
                }
                if threshold >= 0 && sep_x.abs() < threshold && frame < s_scared[di] {
                    let step = if flipped { -44 } else { 44 };
                    if let Some(p) = world.part_mut(id) {
                        p.span_a[0] = 0;
                        p.pos.0 = c_pos.0 + step;
                        p.fixed_x = p.pos.0 << 9;
                    }
                    world.refresh_part_size(id);
                    if world.check_overlap(id) {
                        if let Some(p) = world.part_mut(id) {
                            p.pos.0 = c_pos.0;
                            p.frame = 0;
                            p.fixed_x = p.pos.0 << 9;
                        }
                        world.refresh_part_size(id);
                    } else if let Some(p) = world.part_mut(id) {
                        p.frame = s_run[di];
                    }
                    break;
                }
            }
            finish_12(world);
        }
        // Fish Tank (`15` — `src/behavior/type15.c:update_15`).
        15 => {
            let (s_broken, s_final) = fish_frames(world);
            if let Some(p) = world.part_mut(id) {
                if p.frame < s_broken {
                    p.frame += 1;
                    if p.frame >= s_broken {
                        p.frame = 0;
                    }
                } else if p.frame != s_final {
                    if p.span_b[0] != 0 {
                        p.frame += 1;
                    }
                    p.span_b[0] = 1;
                }
            }
        }
        // Boris the Bat (`32` — `src/behavior/type32.c:update_32`).
        32 => {
            let (state, mut frame, mut span_a) = match world.part(id) {
                Some(p) => (p.state, p.frame, p.span_a[0]),
                None => return,
            };
            if state != 0 {
                frame += 1;
                if world.frame_end(32, frame) == -1 {
                    frame = 1;
                }
                span_a -= 1;
                let mut new_vel = None;
                if span_a <= 0 {
                    span_a = (world.rand_u16() as i32 % 200) + 20;
                    let vx = (world.rand_u16() as i32 & 1023) - 512;
                    let vy = (world.rand_u16() as i32 & 1023) - 512;
                    new_vel = Some((vx, vy));
                }
                if let Some(p) = world.part_mut(id) {
                    p.frame = frame;
                    p.span_a[0] = span_a;
                    if let Some(v) = new_vel {
                        p.vel = v;
                    }
                }
                reset(world, id, 32);
            }
        }
        // Cupid (`33` — `src/behavior/type33.c:update_33`).
        33 => {
            if let Some(p) = world.part_mut(id) {
                p.vel.0 = if (p.flags2 & 0x10) != 0 { 0x200 } else { -0x200 };
                p.frame += 1;
            }
            let nf = world.part(id).map(|p| p.frame).unwrap_or(0);
            if world.frame_end(33, nf) == -1 {
                if let Some(p) = world.part_mut(id) {
                    p.frame = 0;
                }
            }
        }
        // Newton Mouse (`42` — `src/behavior/type42.c:update_42`).
        42 => {
            let (s_idle, s_run1, s_run2, s_blink, s_end, s_eat) = seqs_42(world);
            let (pos, flags, flags2, mut frame, prev_frame, timer) = match world.part(id) {
                Some(p) => (p.pos, p.flags, p.flags2, p.frame, p.prev_frame, p.timer),
                None => return,
            };
            let orig_x = pos.0;
            let di = usize::from(frame >= s_eat);
            let mut active_flag = false;

            let finish_42 = |world: &mut SimWorld| {
                let cur_frame = world.part(id).map(|p| p.frame).unwrap_or(prev_frame);
                if cur_frame != prev_frame {
                    if let Some(p) = world.part_mut(id) {
                        if p.pos.0 != orig_x {
                            p.fixed_x = p.pos.0 << 9;
                        }
                    }
                    world.refresh_part_size(id);
                }
            };

            if frame != s_idle[0] && frame != s_idle[1] {
                if frame >= s_run1[di] && frame < s_end[di] {
                    active_flag = true;
                    frame += 1;
                    let oi = (frame - s_run1[di]).clamp(0, (OFFSETS_42.len() - 1) as i32) as usize;
                    let dx = if (flags2 & 0x10) != 0 { -OFFSETS_42[oi] } else { OFFSETS_42[oi] };
                    if frame == s_end[di] {
                        frame = s_idle[di];
                    }
                    if let Some(p) = world.part_mut(id) {
                        p.pos.0 += dx;
                        p.frame = frame;
                    }
                } else {
                    frame += 1;
                    if world.frame_end(42, frame) != 0 {
                        frame = s_idle[di];
                        let fb = world.anim_frame_bounds(42, frame);
                        if let Some(p) = world.part_mut(id) {
                            p.frame = frame;
                            if let Some((_, _, w, h)) = fb {
                                p.size = (w, h);
                            }
                        }
                    } else if let Some(p) = world.part_mut(id) {
                        p.frame = frame;
                    }
                }
            }

            if (frame >= s_run1[di] && frame < s_end[di]) || (flags & 1) == 0 {
                finish_42(world);
                return;
            }
            let cur_pos = world.part(id).map(|p| p.pos).unwrap_or(pos);
            let cat_range = if active_flag { 160 } else { 64 };
            let nearby = world.find_neighbors(id, 0x1000, -256, 256, -8, 8);
            let mut best_cat: Option<i32> = None;
            let mut best_cheese: Option<i32> = None;
            let mut eat_dir: i32 = 0;

            for (vid, sep_x, _) in nearby {
                let (vtype, vpos, vw) = match world.part(vid) {
                    Some(v) => (v.part_type, v.pos, v.size.0),
                    None => continue,
                };
                if vtype == 12 {
                    if sep_x.abs() <= cat_range && best_cat.map(|c| sep_x.abs() < c.abs()).unwrap_or(true) {
                        best_cat = Some(sep_x);
                    }
                } else if vtype == 52 && (frame < s_eat || frame >= s_idle[1]) {
                    if best_cheese.map(|c| sep_x.abs() < c.abs()).unwrap_or(true) {
                        if cur_pos.0 + 16 < vpos.0 || vpos.0 + vw + 2 < cur_pos.0 {
                            best_cheese = Some(sep_x);
                        } else {
                            eat_dir = if cur_pos.0 > vpos.0 + 8 { 2 } else { 1 };
                            best_cheese = Some(0);
                        }
                    }
                }
            }

            let mut target_sep: Option<i32> = best_cat;
            if target_sep.is_none() && best_cheese.is_some() {
                if (frame < s_eat || frame >= s_idle[1]) && eat_dir != 0 {
                    let orig_f2 = world.part(id).map(|p| p.flags2).unwrap_or(flags2);
                    if let Some(p) = world.part_mut(id) {
                        p.frame = s_eat;
                        p.flags2 = if eat_dir == 1 { p.flags2 & !0x10 } else { p.flags2 | 0x10 };
                    }
                    if world.part(id).map(|p| p.flags2).unwrap_or(orig_f2) != orig_f2 {
                        reset(world, id, 42);
                        if world.check_overlap(id) {
                            if let Some(p) = world.part_mut(id) {
                                p.flags2 = orig_f2;
                            }
                            reset(world, id, 42);
                        }
                    }
                    finish_42(world);
                    return;
                }
                target_sep = best_cheese.map(|c| -c);
            }

            if let Some(sep) = target_sep {
                let orig_f = world.part(id).map(|p| p.frame).unwrap_or(frame);
                let orig_f2 = world.part(id).map(|p| p.flags2).unwrap_or(flags2);
                let nf = if active_flag { s_run2[di] } else { s_run1[di] };
                let nf2 = if sep < 0 { orig_f2 & !0x10 } else { orig_f2 | 0x10 };
                if let Some(p) = world.part_mut(id) {
                    p.frame = nf;
                    p.flags2 = nf2;
                }
                if nf2 != orig_f2 {
                    reset(world, id, 42);
                    if world.check_overlap(id) {
                        if let Some(p) = world.part_mut(id) {
                            p.flags2 = orig_f2;
                            p.frame = orig_f;
                        }
                        reset(world, id, 42);
                    }
                }
            } else {
                let mut t = if timer <= 0 { 140 } else { timer };
                t -= 1;
                if t <= 0 {
                    if let Some(p) = world.part_mut(id) {
                        p.frame = s_blink[di];
                        p.timer = 120;
                    }
                } else if let Some(p) = world.part_mut(id) {
                    p.timer = t;
                }
            }
            finish_42(world);
        }
        // Mel Schlemming (`54` — `src/behavior/type54.c:update_54`).
        54 => {
            let (s_idle2, s_walk_pre, s_walk, s_run_pre, s_run, s_fall, s_land, s_splat, s_dead_loop, s_end) = seqs_54(world);
            let (pos, mut frame, mut state, span_a, span_b, vel, flags2, flags3, saved_frame, contact_part) = match world.part(id) {
                Some(p) => (p.pos, p.frame, p.state, p.span_a[0], p.span_b[0], p.vel, p.flags2, p.flags3, p.saved_frame, p.contact_part),
                None => return,
            };

            if frame < s_fall {
                // Anti-gravity or fast fall check.
                if (flags3 & 0x0800) != 0 {
                    if state != 0 {
                        if let Some(p) = world.part_mut(id) {
                            p.frame = s_fall;
                            p.vel.0 >>= 2;
                            p.state = 0;
                        }
                        return;
                    } else if let Some(p) = world.part_mut(id) {
                        p.state = 1;
                    }
                } else if vel.1.abs() > 0x600 && contact_part.is_none() {
                    if state > 2 {
                        if let Some(p) = world.part_mut(id) {
                            p.frame = s_fall;
                            p.state = 0;
                        }
                        return;
                    } else {
                        state += 1;
                        if let Some(p) = world.part_mut(id) {
                            p.state = state;
                        }
                    }
                } else if let Some(p) = world.part_mut(id) {
                    p.state = 0;
                }

                // 4px ledge check when starting a walk/run cycle.
                if frame == s_run_pre || frame == s_walk_pre {
                    if let Some(p) = world.part_mut(id) {
                        p.pos.1 += 4;
                    }
                    let grounded = world.check_overlap(id);
                    if let Some(p) = world.part_mut(id) {
                        p.pos.1 -= 4;
                        if !grounded {
                            p.frame = s_fall;
                            p.state = 0;
                        }
                    }
                }

                let cur_f = world.part(id).map(|p| p.frame).unwrap_or(frame);
                if cur_f == s_fall {
                    return;
                }
                if span_a == 0 {
                    let mut nf = cur_f + 1;
                    if nf == s_idle2 && (world.rand_u16() & 1) != 0 {
                        nf = 0;
                    } else if nf == s_walk_pre {
                        nf = if (world.rand_u16() & 1) != 0 { s_idle2 } else { 0 };
                    }
                    if let Some(p) = world.part_mut(id) {
                        p.frame = nf;
                    }
                    return;
                }

                let is_run = cur_f >= s_run_pre;
                let mut nf = cur_f + 1;
                if nf <= s_walk_pre {
                    nf = s_walk_pre + 1;
                }
                let on_active_conv = contact_part
                    .and_then(|cid| world.part(cid))
                    .map(|c| c.part_type == 5 && c.state != 0)
                    .unwrap_or(false);
                if !on_active_conv {
                    let dx_abs = if is_run {
                        let idx = (nf - s_run).clamp(0, (OFFSETS_54.len() - 1) as i32) as usize;
                        OFFSETS_54[idx]
                    } else {
                        2
                    };
                    let flipped = (flags2 & 0x10) != 0;
                    let nx = pos.0 + if flipped { -dx_abs } else { dx_abs };
                    if let Some(p) = world.part_mut(id) {
                        p.pos.0 = nx;
                        if contact_part.is_some() && (flags3 & 0x0800) == 0 {
                            let ia = p.impact_angle as u16;
                            if flipped && ia != 0 && (ia & 0x8000) == 0 {
                                let dy = if is_run { dx_abs } else { 2 };
                                p.pos.1 += dy;
                                p.fixed_y = p.pos.1 << 9;
                            } else if !flipped && (ia & 0x8000) != 0 {
                                p.pos.1 += 2;
                                p.fixed_y = p.pos.1 << 9;
                            }
                        }
                        p.fixed_x = p.pos.0 << 9;
                        p.vel.0 = 0;
                    }
                }
                if is_run && nf == s_fall {
                    nf = s_run;
                } else if !is_run && nf == s_run_pre {
                    nf = s_walk;
                }
                if let Some(p) = world.part_mut(id) {
                    p.frame = nf;
                }
            } else if frame < s_land {
                frame += 1;
                if frame == s_land {
                    frame = s_fall + 1;
                }
                if let Some(p) = world.part_mut(id) {
                    p.span_a[0] = 1;
                    p.frame = frame;
                }
            } else {
                frame += 1;
                if frame == s_splat && span_b == 0 {
                    frame = if saved_frame != 0 {
                        saved_frame + 1
                    } else if span_a != 0 {
                        s_walk_pre
                    } else {
                        0
                    };
                } else if frame == s_end {
                    frame = s_dead_loop;
                }
                if let Some(p) = world.part_mut(id) {
                    p.frame = frame;
                }
                if frame == s_end {
                    reset(world, id, 54);
                }
            }
        }
        // Mel's House (`58` — `src/behavior/type58.c:update_58`).
        58 => {
            let (s_base, s_loop, s_end, s_open2, s_total) = seqs_58(world);
            let mel_fall = world.anim_start(54, 8);
            let (pos, mut frame, saved_frame, mut state) = match world.part(id) {
                Some(p) => (p.pos, p.frame, p.saved_frame, p.state),
                None => return,
            };
            if frame == saved_frame || saved_frame == s_base[1] {
                let visitors = world.find_in_box(Some(id), 0x1000, pos.0 + 18, pos.1 + 40, pos.0 + 20, pos.1 + 50);
                for vid in visitors {
                    if let Some(v) = world.part_mut(vid) {
                        if v.part_type == 54 && v.frame < mel_fall {
                            v.flags2 |= 0x2000;
                            state = 1;
                            if frame > s_base[1] && frame < s_open2 {
                                frame = s_open2;
                            }
                        }
                    }
                }
            }
            if state == 1 {
                state = 2;
                if frame > s_base[1] && frame < s_open2 {
                    frame = s_open2;
                } else {
                    frame += 1;
                }
            } else if state != 0 {
                frame += 1;
                if frame == s_end[0] {
                    frame = s_loop[0];
                } else if frame == s_end[1] || frame == s_total {
                    frame = s_loop[1];
                }
            }
            if let Some(p) = world.part_mut(id) {
                p.frame = frame;
                p.state = state;
            }
        }
        // Alligator (`61` — `src/behavior/type61.c:update_61`).
        61 => {
            let (s_idle, s_idle_end, s_eat, s_chomp, s_end) = seqs_61(world);
            let (mut frame, flipped) = match world.part(id) {
                Some(p) => (p.frame, (p.flags2 & 0x10) != 0),
                None => return,
            };
            let di = usize::from(frame >= s_end[0]);
            frame += 1;
            if frame == s_idle_end[di] || frame == s_end[di] {
                frame = s_idle[di];
            } else if frame == s_chomp[di] {
                frame = s_end[0];
            }
            if let Some(p) = world.part_mut(id) {
                p.frame = frame;
            }
            if frame == s_eat[di] + 1 || frame == s_chomp[di] + 1 {
                let (l, r) = if flipped { (64, 80) } else { (0, 16) };
                super::apply_effects(world, id, 0, l, r, -17, 0);
            }
        }
        // Leprechaun (`65` — `src/behavior/type65.c:update_65`).
        65 => {
            let (state, mut frame, mut span_b) = match world.part(id) {
                Some(p) => (p.state, p.frame, p.span_b[0]),
                None => return,
            };
            if state != 0 {
                frame += 1;
                if world.frame_end(65, frame) == -1 {
                    frame = 0;
                    span_b -= 1;
                    if span_b <= 0 {
                        if let Some(p) = world.part_mut(id) {
                            p.state = 0;
                        }
                    }
                }
                if let Some(p) = world.part_mut(id) {
                    p.frame = frame;
                    p.span_b[0] = span_b;
                }
            }
        }
        // Mouse Hole (`66` — `src/behavior/type66.c:update_66`).
        66 => {
            let (pos, mut frame, mut state) = match world.part(id) {
                Some(p) => (p.pos, p.frame, p.state),
                None => return,
            };
            let mice = world.find_in_box(Some(id), 0x1000, pos.0 + 7, pos.1 + 6, pos.0 + 10, pos.1 + 11);
            for mid in mice {
                if let Some(m) = world.part_mut(mid) {
                    if m.part_type == 42 && (pos.0 - m.pos.0).abs() < 14 {
                        m.flags2 |= 0x2000;
                        state = 1;
                        frame = 0;
                    }
                }
            }
            if state != 0 {
                frame += 1;
                if world.frame_end(66, frame) == -1 {
                    frame = (frame - 1).max(0);
                    state = 0;
                }
            }
            if let Some(p) = world.part_mut(id) {
                p.frame = frame;
                p.state = state;
            }
        }
        _ => {}
    }
}
