use super::super::part::PartId;
use super::super::world::SimWorld;
use crate::gfx::framebuffer::SoundEvent;

const LASER_PORT: [(i32, i32); 4] = [(51, 26), (26, 51), (-1, 26), (26, -1)];
const DIRS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
const REFLECTION: [[usize; 4]; 4] = [
    [4, 4, 1, 3],
    [0, 4, 4, 2],
    [3, 1, 4, 4],
    [4, 0, 2, 4],
];
const RECEIVER_COLOR: [i32; 8] = [7, 3, 2, 6, 1, 4, 5, 0];

fn toaster_sequences(world: &SimWorld) -> ([i32; 3], [i32; 3]) {
    let s0 = world.anim_start(81, 1);
    let s1 = world.anim_start(81, 6);
    let s2 = world.anim_start(81, 7);
    let cnt = world.anim_count(81) as i32;
    if s1 > s0 && s2 > s1 && cnt > s2 {
        ([s0, s1, s2], [s1 - 1, s2 - 1, cnt - 1])
    } else {
        ([0, 16, 32], [15, 31, 47])
    }
}

fn speed_for_mass_81(mass: i32) -> i32 {
    if mass < 2 {
        0x1400
    } else if mass < 6 {
        0x1200
    } else if mass < 10 {
        0x1000
    } else if mass < 21 {
        0x0E00
    } else if mass < 121 {
        0x0C00
    } else if mass < 151 {
        0x0A00
    } else if mass < 201 {
        0x0800
    } else {
        0x0600
    }
}

pub fn reset(world: &mut SimWorld, id: PartId, ptype: u16) {
    match ptype {
        // Electric Switch & Outlet (`21` — `src/behavior/type21.c:reset_21`).
        21 => {
            let (l4, l5, cur_frame) = match world.part(id) {
                Some(p) => (p.links[4], p.links[5], p.frame),
                None => return,
            };
            let new_frame = (cur_frame & 4)
                | if l4.is_some() { 1 } else { 0 }
                | if l5.is_some() { 2 } else { 0 };
            if let Some(p) = world.part_mut(id) {
                p.frame = new_frame;
            }
            world.set_part_outline(id, usize::from(new_frame >= 4));
        }
        // Electrical Outlet (`120` — `src/behavior/type120.c:reset_120`).
        120 => {
            let (l4, l5) = match world.part(id) {
                Some(p) => (p.links[4], p.links[5]),
                None => return,
            };
            if let Some(p) = world.part_mut(id) {
                p.frame &= 4;
                if l4.is_some() { p.frame |= 1; }
                if l5.is_some() { p.frame |= 2; }
            }
        }
        // Solar Panel (`38`) / Laser-Activated Plug (`96`).
        38 | 96 => {
            let (l4, l5) = match world.part(id) {
                Some(p) => (p.links[4], p.links[5]),
                None => return,
            };
            if let Some(p) = world.part_mut(id) {
                p.frame &= !3;
                if l4.is_some() { p.frame |= 1; }
                if l5.is_some() { p.frame |= 2; }
            }
        }
        // Captain Z Super Phazer (`27` — `src/behavior/type27.c:reset_27`).
        27 => {
            const ANCHORS_27: [(i32, i32); 4] = [(27, 32), (24, 32), (40, 32), (43, 32)];
            if let Some(p) = world.part_mut(id) {
                if p.span_a[0] == 0 {
                    p.span_a[0] = 1;
                }
                p.span_b[0] = p.span_a[0];
                let fi = usize::from(p.frame == 1);
                let off = if (p.flags2 & 0x10) != 0 { 2 } else { 0 };
                p.anchors[0] = ANCHORS_27[fi + off];
            }
        }
        // Lava Lamp (`29` — `src/behavior/type29.c:reset_29`).
        29 => {
            let s3 = world.anim_start(29, 3);
            if let Some(p) = world.part_mut(id) {
                p.anchors[0] = if p.frame > 0 && p.frame < s3 {
                    (20, 77)
                } else {
                    (21, 63)
                };
            }
        }
        _ => {}
    }
}

pub fn toggle_switch_21(world: &mut SimWorld, id: PartId) {
    if let Some(p) = world.part_mut(id) {
        if p.frame < 4 {
            p.frame += 4;
        } else {
            p.frame -= 4;
        }
        p.state = if p.frame != p.saved_frame { 1 } else { 0 };
    }
    reset(world, id, 21);
    world.sound_queue.push(SoundEvent::PlaySfx(3021));
}

pub fn propagate_outlet_power(world: &mut SimWorld, outlet_id: PartId) {
    let (ptype, state, l4, l5) = match world.part(outlet_id) {
        Some(p) => (p.part_type, p.state, p.links[4], p.links[5]),
        None => return,
    };
    let active_power = if ptype == 120 { 1 } else { state };
    for target in [l4, l5].into_iter().flatten() {
        if let Some(tp) = world.part_mut(target) {
            tp.state = active_power;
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
    match target_type {
        // Phazer Pulse (`20`): hits balloons, blimps, fuses, explosives, bumps dynamic parts!
        20 => {
            if let Some(mp) = world.part_mut(mover_id) {
                match mp.part_type {
                    4 | 109 => mp.state = 1,
                    79 => mp.state = 2,
                    19 | 55 | 74 => mp.state = 1,
                    45 | 138 | 18 | 36 | 70 | 80 => mp.state = 1,
                    _ => {}
                }
            }
            if let Some(tp) = world.part_mut(target_id) {
                tp.flags2 |= 0x2000;
            }
            true
        }
        // Electric Switch & Outlet (`21` — `src/behavior/type21.c:collide_21`).
        21 => {
            let (frame, saved_frame) = match world.part(target_id) {
                Some(t) => (t.frame, t.saved_frame),
                None => return false,
            };
            let flipped_angle = (impact_angle as u16).wrapping_add(0x4000) & 0x8000;
            let toggled = if frame < 4 && flipped_angle == 0 {
                if let Some(t) = world.part_mut(target_id) { t.frame += 4; }
                true
            } else if frame >= 4 && flipped_angle != 0 {
                if let Some(t) = world.part_mut(target_id) { t.frame -= 4; }
                true
            } else {
                false
            };
            if toggled {
                reset(world, target_id, 21);
                world.sound_queue.push(SoundEvent::PlaySfx(3021));
            }
            if let Some(t) = world.part_mut(target_id) {
                t.state = if t.frame != saved_frame { 1 } else { 0 };
            }
            if let Some(mp) = world.part_mut(mover_id) {
                if mp.part_type == 20 {
                    mp.vel.0 -= 1;
                }
            }
            false
        }
        // Flashlight (`25` — `src/behavior/type25.c:collide_25`): mirrored top button turns it on!
        25 => {
            let (flipped, vc) = match world.part(target_id) {
                Some(t) => ((t.flags2 & 0x10) != 0, t.vertices.len().max(6) as i32),
                None => return true,
            };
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
            true
        }
        // Toaster (`81` — `src/behavior/type81.c:collide_81`): bread dropped onto slot lowers it.
        81 => {
            let (frame, flipped, vc) = match world.part(target_id) {
                Some(t) => (t.frame, (t.flags2 & 0x10) != 0, t.vertices.len().max(6) as i32),
                None => return true,
            };
            let (starts, ends) = toaster_sequences(world);
            let tier = if frame < ends[0] {
                0
            } else if frame < ends[1] {
                1
            } else {
                2
            };
            let eff_edge = if flipped {
                ((vc - edge - 2) % vc + vc) % vc
            } else {
                edge
            };
            if frame == starts[tier] && eff_edge == 2 {
                if let Some(t) = world.part_mut(target_id) {
                    t.frame += 1;
                }
            }
            true
        }
        _ => true,
    }
}

pub fn on_pull_checked(world: &mut SimWorld, target_id: PartId, target_type: u16, direction: i32) -> bool {
    let dry_run = (direction & 0x8000) != 0;
    match target_type {
        // Captain Z Super Phazer (`27`): pulling trigger fires energy pulse (`type 20`)!
        27 => {
            if !dry_run && ((direction & 0x18) != 0 || (direction & 0x7FFF) != 0) {
                if let Some(p) = world.part_mut(target_id) {
                    if p.state == 0 && p.span_b[0] > 0 {
                        p.state = 1;
                    }
                }
            }
            false
        }
        // Lava Lamp (`29` — `src/behavior/type29.c:pull_29`): blocks up-pull and already-on pull.
        29 => {
            if direction == 1 {
                return false;
            }
            let dir_bits = direction & 6;
            if dir_bits == 2 {
                return true;
            }
            if dir_bits == 4 {
                let state = world.part(target_id).map(|p| p.state).unwrap_or(0);
                if state != 0 {
                    return true;
                }
                if !dry_run {
                    if let Some(p) = world.part_mut(target_id) {
                        p.state = 1;
                    }
                }
            }
            false
        }
        _ => false,
    }
}

pub fn on_pull(world: &mut SimWorld, target_id: PartId, target_type: u16, direction: i32) {
    let _ = on_pull_checked(world, target_id, target_type, direction);
}

pub fn update(world: &mut SimWorld, id: PartId, ptype: u16) {
    match ptype {
        // Phazer Pulse (`20`).
        20 => {
            let (pos, vel) = match world.part(id) {
                Some(p) => (p.pos, p.vel),
                None => return,
            };
            if vel.0 == 0 && vel.1 == 0 {
                if let Some(p) = world.part_mut(id) {
                    p.flags2 |= 0x2000;
                }
            } else {
                super::activate_nearby(world, id, -6, 26, -6, 18);
                if pos.0 < -200 || pos.0 > 900 || pos.1 < -200 || pos.1 > 600 {
                    if let Some(p) = world.part_mut(id) {
                        p.flags2 |= 0x2000;
                    }
                }
            }
        }
        // Flashlight (`25` — `src/behavior/type25.c:update_25`): advances 0 -> 1 -> 2 and lights Magnifying Glass (`30`).
        25 => {
            let (state, pos, size, flipped) = match world.part(id) {
                Some(p) => (p.state, p.pos, p.size, (p.flags2 & 0x10) != 0),
                None => return,
            };
            if state != 0 {
                if let Some(p) = world.part_mut(id) {
                    if p.frame < 2 {
                        p.frame += 1;
                    }
                }
                let (x0, x1) = if flipped {
                    (pos.0 - 200, pos.0)
                } else {
                    (pos.0 + size.0, pos.0 + size.0 + 200)
                };
                let lit = world.find_in_box(Some(id), 0x2000, x0, pos.1 - 40, x1, pos.1 + size.1 + 40);
                for lid in lit {
                    if let Some(lp) = world.part_mut(lid) {
                        if lp.part_type == 30 {
                            lp.state = 1;
                        }
                    }
                }
            }
        }
        // Lava Lamp (`29` — `src/behavior/type29.c:update_29`): loops at tag 3 and updates chain anchor.
        29 => {
            let (state, pos, size) = match world.part(id) {
                Some(p) => (p.state, p.pos, p.size),
                None => return,
            };
            if state != 0 {
                let count = world.anim_count(29).max(2) as i32;
                let loop_start = world.anim_start(29, 3).max(1).min(count - 1);
                if let Some(p) = world.part_mut(id) {
                    p.frame += 1;
                    if p.frame >= count {
                        p.frame = loop_start;
                    }
                }
                reset(world, id, 29);
                let lit = world.find_in_box(Some(id), 0x2000, pos.0 - 160, pos.1 - 40, pos.0 + size.0 + 160, pos.1 + size.1 + 40);
                for lid in lit {
                    if let Some(lp) = world.part_mut(lid) {
                        if lp.part_type == 30 {
                            lp.state = 1;
                        }
                    }
                }
            }
        }
        // Magnifying Glass (`30`): focuses light from `25`/`29` to ignite nearby fuses!
        30 => {
            let (state, pos, size, flipped) = match world.part(id) {
                Some(p) => (p.state, p.pos, p.size, (p.flags2 & 0x10) != 0),
                None => return,
            };
            if state != 0 {
                let (fx0, fx1) = if flipped {
                    (pos.0 - 80, pos.0 + 8)
                } else {
                    (pos.0 + size.0 - 8, pos.0 + size.0 + 80)
                };
                super::activate_nearby(world, id, fx0 - pos.0, fx1 - pos.0, -8, size.1 + 8);
                if let Some(p) = world.part_mut(id) {
                    p.state = 0; // re-evaluated each tick from light source
                }
            }
        }
        // Captain Z Super Phazer (`27` — `src/behavior/type27.c:update_27`).
        27 => {
            let (state, shots_left, frame, pos, flipped) = match world.part(id) {
                Some(p) => (p.state, p.span_b[0], p.frame, p.pos, (p.flags2 & 0x10) != 0),
                None => return,
            };
            if state != 0 && shots_left > 0 {
                let fire_frame = world.anim_start(27, 5).max(1);
                let end_frame = world.anim_start(27, 4).max(fire_frame + 1);
                if frame != end_frame {
                    let nf = frame + 1;
                    if let Some(p) = world.part_mut(id) {
                        p.frame = nf;
                    }
                    if nf == fire_frame {
                        let (sx, vx) = if flipped {
                            (pos.0 - 26, -0x3000)
                        } else {
                            (pos.0 + 66, 0x3000)
                        };
                        let shot = world.spawn_created_part(20, sx, pos.1 + 13, Some(false));
                        if let Some(sp) = world.part_mut(shot) {
                            sp.vel = (vx, 0);
                            if flipped {
                                sp.flags2 |= 0x10;
                            }
                        }
                        world.sound_queue.push(SoundEvent::PlaySfx(3018));
                    }
                } else if let Some(p) = world.part_mut(id) {
                    p.span_b[0] -= 1;
                    p.frame = 0;
                    p.state = 0;
                }
            }
        }
        // Santa Claus (`34`): lights up if next to an active outlet.
        34 => {
            let (pos, size) = match world.part(id) {
                Some(p) => (p.pos, p.size),
                None => return,
            };
            let nearby = world.find_in_box(Some(id), 0x2000, pos.0 - 16, pos.1 - 16, pos.0 + size.0 + 16, pos.1 + size.1 + 16);
            let lit = nearby.iter().any(|&nid| {
                world.part(nid).map(|n| n.part_type == 120 || (matches!(n.part_type, 21 | 26 | 38 | 96) && n.state != 0)).unwrap_or(false)
            });
            if let Some(p) = world.part_mut(id) {
                p.state = if lit { 1 } else { 0 };
                p.frame = if lit { 1 } else { 0 };
            }
        }
        // Solar Panel (`38` — `src/behavior/type38.c:update_38`): detects active light sources within ±26 px.
        38 => {
            let (pos, size) = match world.part(id) {
                Some(p) => (p.pos, p.size),
                None => return,
            };
            let sw = size.0.max(72);
            let sh = size.1.max(32);
            let nearby = world.find_in_box(Some(id), 0x3000, pos.0 - 26, pos.1 - 26, pos.0 + sw + 26, pos.1 + sh + 26);
            let p_mid_x = pos.0 + sw / 2;
            let mut lit = false;
            for nid in nearby {
                let Some(q) = world.part(nid) else { continue };
                if q.state == 0 {
                    continue;
                }
                match q.part_type {
                    25 => {
                        let q_left = (q.pos.0 + q.default_size.0 / 2) < p_mid_x;
                        let q_flipped = (q.flags2 & 0x10) != 0;
                        if (q_left && !q_flipped) || (!q_left && q_flipped) {
                            lit = true;
                        }
                    }
                    29 | 34 | 41 | 45 | 138 => lit = true,
                    79 => {
                        if q.state == 1 {
                            lit = true;
                        }
                    }
                    36 | 70 | 75 | 78 | 80 | 109 => {
                        if q.frame > 0 {
                            lit = true;
                        }
                    }
                    _ => {}
                }
                if lit {
                    break;
                }
            }
            if let Some(p) = world.part_mut(id) {
                p.state = i32::from(lit);
                if lit {
                    p.frame |= 4;
                } else {
                    p.frame &= !4;
                }
            }
            propagate_outlet_power(world, id);
        }
        // Can Opener (`67` — `src/behavior/type67.c:update_67`): commits & stops at final frame.
        67 => {
            let commit_frame = world.anim_start(67, 2).max(1);
            let last_frame = (world.anim_count(67) as i32 - 1).max(0);
            if let Some(p) = world.part_mut(id) {
                if (p.state != 0 || p.frame >= commit_frame) && p.frame < last_frame {
                    p.frame += 1;
                }
            }
        }
        // Electric Mixer (`107` — `src/behavior/type107.c:update_107`).
        107 => {
            let state = world.part(id).map(|p| p.state).unwrap_or(0);
            let count = world.anim_count(107).max(2) as i32;
            if let Some(p) = world.part_mut(id) {
                if state != 0 {
                    p.frame = if p.frame + 1 >= count { 1.min(count - 1) } else { p.frame + 1 };
                } else {
                    p.frame = 0;
                }
            }
        }
        // Toaster (`81` — `src/behavior/type81.c:update_81`): 3-tier delay & mass-scaled launch.
        81 => {
            let (state, frame, pos) = match world.part(id) {
                Some(p) => (p.state, p.frame, p.pos),
                None => return,
            };
            let (starts, ends) = toaster_sequences(world);
            let tier = if frame < ends[0] {
                0
            } else if frame < ends[1] {
                1
            } else {
                2
            };
            let s0 = starts[tier];
            let e0 = ends[tier];
            if frame > s0 + 1 && frame != e0 {
                if let Some(p) = world.part_mut(id) {
                    p.frame += 1;
                }
            } else if state != 0 && frame == s0 + 1 {
                if let Some(p) = world.part_mut(id) {
                    p.span_a[0] += 1;
                    let delay = 20 + 20 * tier as i32;
                    if p.span_a[0] >= delay {
                        p.frame += 1;
                    }
                }
            }
            let cur_frame = world.part(id).map(|p| p.frame).unwrap_or(frame);
            if cur_frame >= s0 + 4 && cur_frame <= s0 + 6 {
                const OFFSETS_81: [i32; 3] = [-32, -50, -74];
                let top_off = OFFSETS_81[(cur_frame - s0 - 4) as usize];
                let above = world.find_in_box(Some(id), 0x1000, pos.0 + 8, pos.1 + top_off, pos.0 + 38, pos.1);
                for aid in above {
                    if let Some(ap) = world.part_mut(aid) {
                        ap.vel.1 = -speed_for_mass_81(ap.mass);
                    }
                }
                if let Some(p) = world.part_mut(id) {
                    p.span_a[0] += 1;
                }
                if cur_frame == s0 + 4 {
                    world.sound_queue.push(SoundEvent::PlaySfx(3021));
                }
            }
        }
        // Lasers (`91..93` — `src/lasers.c:update_laser`): cycle per-orientation firing frames.
        91 | 92 | 93 => {
            let (state, saved) = match world.part(id) {
                Some(p) => (p.state, p.saved_frame),
                None => return,
            };
            if state != 0 {
                let f0 = world.anim_start(ptype, 9);
                let f1 = world.anim_start(ptype, 4);
                let f2 = world.anim_start(ptype, 3);
                let f3 = world.anim_start(ptype, 2);
                let f4 = world.anim_count(ptype) as i32;
                let (seq_start, seq_end) = match saved.clamp(0, 3) {
                    0 => (f0, f1),
                    1 => (f1, f2),
                    2 => (f2, f3),
                    _ => (f3, f4),
                };
                if let Some(p) = world.part_mut(id) {
                    if seq_end > seq_start {
                        if p.frame < seq_start || p.frame >= seq_end - 1 {
                            p.frame = seq_start;
                        } else {
                            p.frame += 1;
                        }
                    } else {
                        p.frame = saved;
                    }
                }
            } else if let Some(p) = world.part_mut(id) {
                p.frame = saved;
            }
        }
        // Laser Mixer (`95`): promote accumulated color bits (`radius`) into `state`.
        95 => {
            if let Some(p) = world.part_mut(id) {
                p.state = p.radius & 7;
                p.radius = 0;
            }
        }
        // Laser Detector (`148`).
        148 => {
            let state = world.part(id).map(|p| p.state).unwrap_or(0);
            if state != 0 {
                let count = world.anim_count(148).max(2) as i32;
                if let Some(p) = world.part_mut(id) {
                    p.frame = 1.min(count - 1);
                }
            }
        }
        _ => {}
    }
}

/// Trace all laser beams (`91..93`, `95`) bouncing off Angled Mirrors (`94`).
/// Ported from `src/lasers.c:trace_beam`.
pub fn trace_all_lasers(world: &mut SimWorld) {
    let laser_ids: Vec<PartId> = world
        .static_ids
        .iter()
        .copied()
        .filter(|&id| {
            world
                .part(id)
                .map(|p| matches!(p.part_type, 91 | 92 | 93 | 95) && (p.flags2 & 0x2000) == 0)
                .unwrap_or(false)
        })
        .collect();

    for lid in laser_ids {
        let (ltype, pos, frame, state) = match world.part(lid) {
            Some(p) => (p.part_type, p.pos, p.saved_frame.clamp(0, 3) as usize, p.state),
            None => continue,
        };
        let mut path = Vec::new();
        if state != 0 {
            let mut dir = frame;
            let port = if ltype == 95 { (20, 20) } else { LASER_PORT[dir] };
            let mut cx = pos.0 + port.0;
            let mut cy = pos.1 + port.1;
            path.push((cx, cy));
            for _ in 0..12 {
                let (dx, dy) = DIRS[dir];
                let mut hit_info: Option<(PartId, u16, usize)> = None;
                let mut best_t = 600i32;
                for &oid in world.static_ids.iter().chain(world.dynamic_ids.iter()) {
                    if oid == lid {
                        continue;
                    }
                    let Some(o) = world.part(oid) else { continue };
                    if (o.flags2 & 0x2000) != 0 || (o.flags3 & 0x4000) != 0 || (o.flags3 & 0x1000) != 0 {
                        continue;
                    }
                    if matches!(o.part_type, 8 | 10 | 21 | 76 | 49) || o.vertices.is_empty() {
                        continue;
                    }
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
                            hit_info = Some((oid, o.part_type, o.frame.clamp(0, 3) as usize));
                        }
                    }
                }
                cx += dx * best_t;
                cy += dy * best_t;
                path.push((cx, cy));
                if let Some((_oid, 94, mframe)) = hit_info {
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

/// Apply laser beam hits (`96` plug, `95` mixer, `148` detector, `4` balloon, `flags3 & 4` fuse heat).
pub fn check_all_lasers(world: &mut SimWorld) {
    let laser_ids: Vec<(PartId, u16, i32, Vec<(i32, i32)>)> = world
        .static_ids
        .iter()
        .filter_map(|&id| {
            let p = world.part(id)?;
            if matches!(p.part_type, 91 | 92 | 93 | 95) && p.state != 0 && p.beam_path.len() >= 2 {
                Some((id, p.part_type, p.state, p.beam_path.clone()))
            } else {
                None
            }
        })
        .collect();

    for (lid, ltype, lstate, path) in laser_ids {
        let (bits, color) = match ltype {
            91 => (4, 1),
            92 => (2, 2),
            93 => (1, 3),
            _ => (lstate & 7, RECEIVER_COLOR[(lstate as usize) & 7]),
        };
        for win in path.windows(2) {
            let x0 = win[0].0.min(win[1].0) - 4;
            let x1 = win[0].0.max(win[1].0) + 4;
            let y0 = win[0].1.min(win[1].1) - 4;
            let y1 = win[0].1.max(win[1].1) + 4;
            let hits = world.find_in_box(Some(lid), 0x3000, x0, y0, x1, y1);
            for hid in hits {
                if let Some(hp) = world.part_mut(hid) {
                    match hp.part_type {
                        148 => hp.state = 1,
                        96 => {
                            if (hp.frame % 7) == color {
                                hp.state = 1;
                            }
                        }
                        95 => hp.radius |= bits,
                        4 => hp.state = 1,
                        _ if (hp.flags3 & 4) != 0 && hp.state == 0 => {
                            hp.span_b[0] += 4;
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}
