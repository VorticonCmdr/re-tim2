use super::super::part::{Part, PartId};
use super::super::trig::{intersect_edges, Edge};
use super::super::world::SimWorld;
use crate::gfx::framebuffer::SoundEvent;

const LASER_PORT: [(i32, i32); 4] = [(51, 26), (26, 51), (-1, 26), (26, -1)];
const MIXER_PORT: [(i32, i32); 4] = [(39, 20), (19, 39), (1, 20), (19, -1)];
const DIRS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
const REFLECTION: [[usize; 4]; 4] = [
    [4, 4, 1, 3],
    [0, 4, 4, 2],
    [3, 1, 4, 4],
    [4, 0, 2, 4],
];
const RECEIVER_COLOR: [i32; 8] = [7, 3, 2, 6, 1, 4, 5, 0];

fn mixer_sequence_table(world: &SimWorld) -> ([[i32; 4]; 8], i32) {
    let mut table = [[0i32; 4]; 8];
    let mut f = 0i32;
    let count = world.anim_count(95) as i32;
    for side in 0..4 {
        for seq in 0..8 {
            table[seq][side] = f.min(count.max(1) - 1);
            loop {
                f += 1;
                if f >= count || world.frame_end(95, f) != 0 {
                    break;
                }
            }
        }
    }
    (table, f.min(count.max(1)))
}

fn clip_beam(part: &Part, a: (i32, i32), b: (i32, i32)) -> Option<((i32, i32), i32)> {
    let left = part.pos.0;
    let top = part.pos.1;
    let right = left + part.default_size.0.max(part.size.0);
    let bottom = top + part.default_size.1.max(part.size.1);
    if (a.0 < left && b.0 < left)
        || (a.0 > right && b.0 > right)
        || (a.1 < top && b.1 < top)
        || (a.1 > bottom && b.1 > bottom)
    {
        return None;
    }
    let mut cur_b = b;
    let mut hit_edge = -1i32;
    let is_receiver = matches!(part.part_type, 95 | 96 | 148);
    let verts: Vec<(i32, i32)> = if !part.vertices.is_empty() {
        part.vertices.iter().map(|v| (v.x, v.y)).collect()
    } else if is_receiver {
        vec![(0, 0), (right - left, 0), (right - left, bottom - top), (0, bottom - top)]
    } else {
        return None;
    };
    let n = verts.len();
    let edge_limit = if part.part_type == 21 { 1.min(n) } else { n };
    for i in 0..edge_limit {
        let next = (i + 1) % n;
        let x1 = left + verts[i].0;
        let y1 = top + verts[i].1;
        let x2 = left + verts[next].0;
        let y2 = top + verts[next].1;
        let side = Edge { x1: 0, y1: 0, x2: x2 - x1, y2: y2 - y1 };
        let ray = Edge { x1: a.0 - x1, y1: a.1 - y1, x2: cur_b.0 - x1, y2: cur_b.1 - y1 };
        if let Some((hx, hy)) = intersect_edges(&side, &ray) {
            let wx = x1 + hx;
            let wy = y1 + hy;
            let not_start = (wx, wy) != a;
            let ok = if is_receiver {
                not_start
            } else {
                not_start && (wx, wy) != cur_b
            };
            if ok {
                cur_b = (wx, wy);
                hit_edge = i as i32;
            }
        }
    }
    if hit_edge >= 0 {
        Some((cur_b, hit_edge))
    } else {
        None
    }
}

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
        // Solar Panel (`38`).
        38 => {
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
        // Phazer Pulse (`20` — `src/behavior/type20.c:reset_20`).
        20 => {
            world.set_part_outline(id, 0);
        }
        // Santa Claus (`34` — `src/behavior/type34.c:reset_34`).
        34 => {
            world.set_part_outline(id, 0);
        }
        // Angled Mirror (`94` — `src/behavior/type94.c:reset_94`).
        94 => {
            let f = world.part(id).map(|p| p.frame.clamp(0, 3) as usize).unwrap_or(0);
            world.set_part_outline(id, f);
        }
        // Laser Mixer (`95` — `src/lasers.c:reset_mixer`).
        95 => {
            let (table, _) = mixer_sequence_table(world);
            let side = if let Some(p) = world.part_mut(id) {
                p.state = 0;
                p.radius = 0;
                table[0].iter().position(|&sf| sf == p.frame).unwrap_or(0)
            } else {
                return;
            };
            world.set_part_outline(id, side);
        }
        // Laser-Activated Plug (`96` — `src/behavior/type96.c:reset_96`).
        96 => {
            let (l4, l5) = match world.part(id) {
                Some(p) => (p.links[4], p.links[5]),
                None => return,
            };
            if let Some(p) = world.part_mut(id) {
                let base = p.frame.rem_euclid(7);
                p.frame = base
                    + if l4.is_some() { 7 } else { 0 }
                    + if l5.is_some() { 14 } else { 0 };
            }
            world.set_part_outline(id, 0);
        }
        // Laser Detector (`148` — `src/behavior/type148.c:reset_148`).
        148 => {
            if let Some(p) = world.part_mut(id) {
                p.state = 0;
            }
            world.set_part_outline(id, 0);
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
            world.set_part_outline(id, 0);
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
        // Phazer Pulse (`20` — `src/behavior/type20.c:collide_20`).
        20 => {
            let mtype = world.part(mover_id).map(|m| m.part_type).unwrap_or(0);
            match mtype {
                4 => {
                    if let Some(mp) = world.part_mut(mover_id) { mp.state = 1; }
                }
                79 | 109 => {
                    if let Some(mp) = world.part_mut(mover_id) { mp.state = 2; }
                }
                19 => super::air_fire::detonate_dynamite(world, mover_id),
                55 => {
                    if let Some(mp) = world.part_mut(mover_id) { mp.state = 1; }
                }
                21 => {
                    if let Some(tp) = world.part_mut(target_id) { tp.vel.0 -= 1; }
                }
                _ => {}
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
        // Captain Z Super Phazer (`27` — `src/behavior/type27.c:pull_27`).
        27 => {
            if direction == 1 {
                return false;
            }
            let h = direction & 0x18;
            let (flipped, state, span_b) = match world.part(target_id) {
                Some(p) => ((p.flags2 & 0x10) != 0, p.state, p.span_b[0]),
                None => return false,
            };
            if flipped {
                if h == 0x08 || (h == 0x10 && state != 0) {
                    return true;
                }
                if !dry_run && h == 0x10 && state == 0 && span_b > 0 {
                    if let Some(p) = world.part_mut(target_id) {
                        p.state = 1;
                    }
                }
            } else {
                if h == 0x10 || (h == 0x08 && state != 0) {
                    return true;
                }
                if !dry_run && h == 0x08 && state == 0 && span_b > 0 {
                    if let Some(p) = world.part_mut(target_id) {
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
        // Phazer Pulse (`20` — `src/behavior/type20.c:update_20`).
        20 => {
            let (frame, vel) = match world.part(id) {
                Some(p) => (p.frame, p.vel),
                None => return,
            };
            if frame > 0 {
                if world.frame_end(20, frame) != 0 {
                    if let Some(p) = world.part_mut(id) {
                        p.frame -= 1;
                        p.flags2 |= 0x2000;
                    }
                } else if let Some(p) = world.part_mut(id) {
                    p.frame += 1;
                }
                return;
            }
            if let Some(p) = world.part_mut(id) {
                if vel.0 == 0x3000 {
                    p.flags2 &= !0x10;
                } else if vel.0 == -0x3000 {
                    p.flags2 |= 0x10;
                } else {
                    p.vertices.clear();
                    p.vel = (0, 0);
                    p.frame = 1;
                }
            }
            super::activate_nearby(world, id, 0, 24, 0, 12);
        }
        // Flashlight (`25` — `src/behavior/type25.c:update_25`): advances 0 -> 1 -> 2.
        25 => {
            let state = world.part(id).map(|p| p.state).unwrap_or(0);
            if state != 0 {
                if let Some(p) = world.part_mut(id) {
                    if p.frame < 2 {
                        p.frame += 1;
                    }
                }
            }
        }
        // Lava Lamp (`29` — `src/behavior/type29.c:update_29`): loops at tag 3 and updates chain anchor.
        29 => {
            let state = world.part(id).map(|p| p.state).unwrap_or(0);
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
            }
        }
        // Magnifying Glass (`30` — `src/behavior/type30.c:update_30`).
        30 => {
            let (pos, size, def_w, flipped, prev_target) = match world.part(id) {
                Some(p) => (p.pos, p.size, p.default_size.0.max(18), (p.flags2 & 0x10) != 0, p.links[4]),
                None => return,
            };
            let w = size.0.max(def_w);
            let h = size.1.max(22);
            let p_cx = pos.0 + w / 2;
            let nearby = world.find_in_box(Some(id), 0x3000, pos.0 - 32, pos.1, pos.0 + w + 32, pos.1 + h);
            let mut lit = false;
            let mut best_target: Option<(i32, PartId)> = None;
            let mut locked_target: Option<PartId> = None;
            let match_lit = world.anim_start(75, 2);
            let flint_lit = world.anim_start(78, 7);
            for qid in nearby {
                let Some(q) = world.part(qid) else { continue };
                let q_cx = q.pos.0 + q.default_size.0.max(q.size.0) / 2;
                if matches!(q.part_type, 25 | 29 | 34 | 45 | 75 | 78 | 79 | 138) && q.frame > 0 {
                    let on_input = if flipped { q_cx > p_cx } else { q_cx < p_cx };
                    if on_input {
                        let valid = match q.part_type {
                            25 => ((q.flags2 & 0x10) != 0) == flipped,
                            75 => match_lit == 0 || q.frame >= match_lit,
                            78 => flint_lit == 0 || q.frame >= flint_lit,
                            79 => q.state == 1,
                            _ => true,
                        };
                        if valid {
                            lit = true;
                        }
                    }
                } else if (q.flags3 & 4) != 0 && q.state == 0 && locked_target.is_none() {
                    let fx = q.pos.0 + q.contact.0;
                    let fy = q.pos.1 + q.contact.1;
                    let dx = if flipped { pos.0 - fx } else { fx - (pos.0 + def_w) };
                    let dy = (pos.1 + 11 - fy).abs();
                    if (0..48).contains(&dx) && dy <= dx {
                        if prev_target == Some(qid) {
                            locked_target = Some(qid);
                        } else if best_target.map(|(bd, _)| dx < bd).unwrap_or(true) {
                            best_target = Some((dx, qid));
                        }
                    }
                }
            }
            let target = if lit {
                locked_target.or_else(|| best_target.map(|(_, qid)| qid))
            } else {
                None
            };
            if let Some(p) = world.part_mut(id) {
                p.links[4] = target;
            }
            if let Some(tid) = target {
                if let Some(tp) = world.part_mut(tid) {
                    tp.span_b[0] += 1;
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
                    reset(world, id, 27);
                    if nf == fire_frame {
                        let (sx, vx, px) = if flipped {
                            (pos.0 - 26, -0x3000, pos.0 - 2)
                        } else {
                            (pos.0 + 66, 0x3000, pos.0 + 42)
                        };
                        let shot = world.spawn_created_part(20, sx, pos.1 + 13, Some(false));
                        if let Some(sp) = world.part_mut(shot) {
                            sp.vel = (vx, 0);
                            sp.prev_pos = (px, pos.1 + 13);
                            sp.old_pos = sp.prev_pos;
                            if flipped {
                                sp.flags2 |= 0x10;
                            }
                            sp.sync_fixed_from_pos();
                        }
                        reset(world, shot, 20);
                        world.sound_queue.push(SoundEvent::PlaySfx(3018));
                    }
                } else if let Some(p) = world.part_mut(id) {
                    p.span_b[0] -= 1;
                    p.frame = 0;
                    p.state = 0;
                }
            }
        }
        // Santa Claus (`34` — `src/behavior/type34.c:update_34`): pure electrical appliance.
        34 => {
            let state = world.part(id).map(|p| p.state).unwrap_or(0);
            if state != 0 {
                let nf = world.part(id).map(|p| p.frame + 1).unwrap_or(1);
                let end = world.frame_end(34, nf) == -1;
                if let Some(p) = world.part_mut(id) {
                    p.frame = if end { 1 } else { nf };
                }
            } else if let Some(p) = world.part_mut(id) {
                p.frame = 0;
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
                let mel_fall = world.anim_start(54, 8);
                super::apply_effects(world, id, 0, 8, 38, top_off, 0);
                let above = world.find_in_box(Some(id), 0x1000, pos.0 + 8, pos.1 + top_off, pos.0 + 38, pos.1);
                for aid in above {
                    if let Some(ap) = world.part_mut(aid) {
                        ap.vel.1 = -speed_for_mass_81(ap.mass);
                        if ap.part_type == 54 && ap.frame < mel_fall {
                            ap.frame = mel_fall;
                        }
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
        // Laser Mixer (`95` — `src/lasers.c:update_mixer`): promote accumulated color bits (`radius`) into `state`.
        95 => {
            let (table, mixer_end) = mixer_sequence_table(world);
            if let Some(p) = world.part_mut(id) {
                p.state = p.radius & 7;
                p.radius = 0;
                if p.state != 0 {
                    let side = table[0].iter().position(|&sf| sf == p.saved_frame).unwrap_or(0);
                    let (start, end) = match p.state - 1 {
                        0 => (table[4][side], table[5][side]),
                        1 => (table[3][side], table[4][side]),
                        2 => (
                            table[7][side],
                            if side == 3 { mixer_end } else { table[0][side + 1] },
                        ),
                        3 => (table[2][side], table[3][side]),
                        4 => (table[5][side], table[6][side]),
                        5 => (table[6][side], table[7][side]),
                        _ => (table[1][side], table[2][side]),
                    };
                    if p.frame >= start && p.frame < end {
                        p.frame += 1;
                        if p.frame >= end {
                            p.frame = start;
                        }
                    } else {
                        p.frame = start;
                    }
                } else {
                    p.frame = p.saved_frame;
                }
            }
        }
        // Laser-Activated Plug (`96` — `src/behavior/type96.c:update_96`).
        96 => {
            let (state, l4, l5) = match world.part_mut(id) {
                Some(p) => {
                    p.flags2 |= 0x40;
                    let s = p.state;
                    p.state = 0;
                    (s, p.links[4], p.links[5])
                }
                None => return,
            };
            for target in [l4, l5].into_iter().flatten() {
                if let Some(tp) = world.part_mut(target) {
                    tp.state = state;
                }
            }
        }
        // Laser Detector (`148` — `src/behavior/type148.c:update_148`).
        148 => {
            let s3 = world.anim_start(148, 3);
            let s4 = world.anim_start(148, 4);
            let s5 = world.anim_start(148, 5);
            let end = world.anim_count(148) as i32;
            if let Some(p) = world.part_mut(id) {
                if p.state != 0 {
                    if p.frame >= s4 && p.frame < s5 {
                        p.frame = s5;
                    } else {
                        p.frame += 1;
                    }
                    if p.frame == s4 {
                        p.frame = s3;
                    } else if p.frame >= end {
                        p.frame = s5;
                    }
                } else if p.frame != 0 {
                    if p.frame < s4 || p.frame >= s5 {
                        p.frame = s4;
                    } else {
                        p.frame += 1;
                    }
                    if p.frame == s5 {
                        p.frame = s4;
                    }
                }
                p.state = 0;
            }
        }
        _ => {}
    }
}

/// Trace all laser beams (`91..93`, `95`) bouncing off Angled Mirrors (`94`).
/// Ported from `src/lasers.c:trace_beam`.
pub fn trace_all_lasers(world: &mut SimWorld) {
    let mixer_idle = super::mixer_idle_frames(world);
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
        let (ltype, pos, saved_frame, state) = match world.part(lid) {
            Some(p) => (p.part_type, p.pos, p.saved_frame, p.state),
            None => continue,
        };
        let mut path = Vec::new();
        if state != 0 {
            let mut dir = if ltype == 95 {
                mixer_idle.iter().position(|&sf| sf == saved_frame).unwrap_or(0)
            } else {
                saved_frame.clamp(0, 3) as usize
            };
            let port = if ltype == 95 { MIXER_PORT[dir] } else { LASER_PORT[dir] };
            let mut cx = pos.0 + port.0;
            let mut cy = pos.1 + port.1;
            path.push((cx, cy));
            for _ in 0..16 {
                let (dx, dy) = DIRS[dir];
                let mut end = (cx + dx * 592, cy + dy * 592);
                let mut hit_info: Option<(PartId, u16, usize, i32)> = None;
                for &oid in &world.static_ids {
                    if oid == lid {
                        continue;
                    }
                    let Some(o) = world.part(oid) else { continue };
                    if (o.flags2 & 0x2000) != 0 || (o.flags3 & 0x4000) != 0 || (o.flags3 & 0x1000) != 0 {
                        continue;
                    }
                    if matches!(
                        o.part_type,
                        1 | 48 | 60 | 83 | 85 | 125 | 3 | 15 | 16 | 37 | 55 | 73 | 77 | 139 | 8 | 10 | 21 | 49 | 76
                    ) {
                        continue;
                    }
                    if let Some((hp, hedge)) = clip_beam(o, (cx, cy), end) {
                        end = hp;
                        hit_info = Some((oid, o.part_type, o.frame.clamp(0, 3) as usize, hedge));
                    }
                }
                cx = end.0;
                cy = end.1;
                path.push((cx, cy));
                if let Some((_oid, 94, mframe, hedge)) = hit_info {
                    let next_dir = REFLECTION[dir][mframe];
                    if next_dir >= 4 || hedge != 0 {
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
/// Ported from `src/lasers.c:beam_contact`, `laser_hit`, and `heat_parts`.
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
        // Find exact final target hit along the static beam path, clipping for rendering.
        let mut clipped_path = Vec::with_capacity(path.len());
        clipped_path.push(path[0]);
        for win in path.windows(2) {
            let a = win[0];
            let mut end = win[1];
            let mut hit_target: Option<(PartId, i32)> = None;
            for &oid in world.static_ids.iter().chain(world.dynamic_ids.iter()) {
                if oid == lid {
                    continue;
                }
                let Some(o) = world.part(oid) else { continue };
                if (o.flags2 & 0x2000) != 0 || (o.flags3 & 0x4000) != 0 || (o.flags3 & 0x1000) != 0 {
                    continue;
                }
                if matches!(o.part_type, 8 | 10 | 21 | 49 | 76) {
                    continue;
                }
                if let Some((hp, hedge)) = clip_beam(o, a, end) {
                    end = hp;
                    hit_target = Some((oid, hedge));
                }
            }
            clipped_path.push(end);
            if let Some((hid, hedge)) = hit_target {
                if let Some(hp) = world.part_mut(hid) {
                    match hp.part_type {
                        148 => hp.state = 1,
                        96 => {
                            if hp.frame.rem_euclid(7) == color {
                                hp.state = 1;
                            }
                        }
                        95 => {
                            if hedge == 0 {
                                hp.radius |= bits;
                            }
                        }
                        4 => hp.state = 1,
                        _ => {}
                    }
                }
            }
            // Heat any flammable/fuse part whose contact lies within +-4 px of this beam segment.
            let left = a.0.min(end.0);
            let right = a.0.max(end.0);
            let top = a.1.min(end.1);
            let bottom = a.1.max(end.1);
            for p in &mut world.parts {
                if (p.flags2 & 0x2000) != 0 || (p.flags3 & 4) == 0 || p.state != 0 {
                    continue;
                }
                let fx = p.pos.0 + p.contact.0;
                let fy = p.pos.1 + p.contact.1;
                if left == right {
                    if fy >= top && fy <= bottom && (fx - left).abs() <= 4 {
                        p.span_b[0] += 1;
                    }
                } else if fx >= left && fx <= right && (fy - top).abs() <= 4 {
                    p.span_b[0] += 1;
                }
            }
            if hit_target.is_some() {
                break;
            }
        }
        if let Some(lp) = world.part_mut(lid) {
            lp.beam_path = clipped_path;
        }
    }
}
