use super::super::part::{Part, PartId, Vertex};
use super::super::physics;
use super::super::trig::{intersect_edges, trig_x, trig_y, vector_angle, Edge};
use super::super::world::SimWorld;
use crate::gfx::framebuffer::SoundEvent;

fn speed_for_mass_137(mass: i32) -> i32 {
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

/// Ported from `src/behavior/type116.c:helper_ab56`.
fn flipper_launch_116(world: &mut SimWorld, flipper_id: PartId, victim_id: PartId) {
    let (f_pos, f_size, flipped) = match world.part(flipper_id) {
        Some(f) => (f.pos, f.size, (f.flags2 & 0x10) != 0),
        None => return,
    };
    let (v_pos, v_size) = match world.part(victim_id) {
        Some(v) => (v.pos, v.size),
        None => return,
    };
    let f_cx = f_pos.0 + (f_size.0 >> 1);
    let v_cx = v_pos.0 + (v_size.0 >> 1);
    let diff = if flipped { v_cx - f_cx } else { f_cx - v_cx };
    let si = ((diff >> 1) - 3).clamp(-7, 8);
    let vx_mag = (si + 8) << 9;
    let vy = (vx_mag - 0x1000).abs() - 0x2800;
    let vx = if flipped { vx_mag } else { -vx_mag };
    let wake_54 = world.anim_start(54, 8);
    if let Some(vp) = world.part_mut(victim_id) {
        vp.vel = (vx, vy);
        if vp.part_type == 54 && vp.frame < wake_54 {
            vp.frame = wake_54;
        }
    }
}

/// Ported from `src/behavior/type117.c:helper_aec5`.
fn cue_raycast_117(part: &Part, dir_angle: u16, p1: (i32, i32), p2: (i32, i32)) -> Option<(i32, i32)> {
    let n = part.vertices.len();
    if n == 0 {
        return None;
    }
    let mut cur_p2 = p2;
    let mut hit_any = false;
    for i in 0..n {
        let next = (i + 1) % n;
        let ang = (part.vertices[i].angle as u16)
            .wrapping_add(dir_angle)
            .wrapping_add(0x4000);
        if (ang & 0x8000) != 0 || ang == 0 {
            continue;
        }
        let vx1 = part.pos.0 + part.vertices[i].x;
        let vy1 = part.pos.1 + part.vertices[i].y;
        let vx2 = part.pos.0 + part.vertices[next].x;
        let vy2 = part.pos.1 + part.vertices[next].y;
        let poly_edge = Edge {
            x1: 0,
            y1: 0,
            x2: vx2 - vx1,
            y2: vy2 - vy1,
        };
        let ray = Edge {
            x1: p1.0 - vx1,
            y1: p1.1 - vy1,
            x2: cur_p2.0 - vx1,
            y2: cur_p2.1 - vy1,
        };
        if let Some((hx, hy)) = intersect_edges(&poly_edge, &ray) {
            let wx = vx1 + hx;
            let wy = vy1 + hy;
            if (wx, wy) != cur_p2 && (wx, wy) != p1 {
                cur_p2 = (wx, wy);
                hit_any = true;
            }
        }
    }
    if hit_any { Some(cur_p2) } else { None }
}

fn speed_for_mass_35(mass: i32) -> i32 {
    if mass < 6 {
        0x1A00
    } else if mass < 10 {
        0x1800
    } else if mass < 21 {
        0x1600
    } else if mass < 121 {
        0x1400
    } else if mass < 151 {
        0x1200
    } else if mass < 201 {
        0x1000
    } else if mass < 1801 {
        0x0E00
    } else {
        0x0C00
    }
}

fn max_frame_35(world: &SimWorld) -> i32 {
    let count = world.anim_count(35) as i32;
    let mut f = 3;
    while f < count && world.frame_end(35, f) == 0 {
        f += 1;
    }
    if f < count {
        f
    } else {
        (count - 1).max(0)
    }
}

fn orientation_53(world: &SimWorld, frame: i32) -> usize {
    let s1 = world.anim_start(53, 8);
    let s2 = world.anim_start(53, 11);
    let s3 = world.anim_start(53, 13);
    if frame < s1 {
        0
    } else if frame < s2 {
        1
    } else if frame < s3 {
        2
    } else {
        3
    }
}

pub fn reset(world: &mut SimWorld, id: PartId, ptype: u16) {
    match ptype {
        // Boxing Glove (`35` — `src/behavior/type35.c:reset_35`).
        35 => {
            let max_f = max_frame_35(world);
            let extended = world.part(id).map(|p| p.frame == max_f).unwrap_or(false);
            world.set_part_outline(id, usize::from(extended));
        }
        // Springboard (`39` — `src/behavior/type39.c:reset_39`).
        39 => {
            world.set_part_outline(id, 0);
        }
        // Thumb Tack (`53` — `src/behavior/type53.c:reset_53`).
        53 => {
            let frame = world.part(id).map(|p| p.frame).unwrap_or(0);
            let orient = orientation_53(world, frame);
            world.set_part_outline(id, orient);
        }
        // Trap Door (`73` — `src/behavior/type73.c:reset_73`).
        73 => {
            let open = world.part(id).map(|p| p.frame != 0).unwrap_or(false);
            world.set_part_outline(id, usize::from(open));
        }
        // Large Curved Pipe (`57` — `src/behavior/type57.c:reset_57`).
        57 => {
            let f = world.part(id).map(|p| p.frame.clamp(0, 3) as usize).unwrap_or(0);
            world.set_part_outline(id, f);
        }
        // Accelerator Tube (`88` — `src/behavior/type88.c:reset_88`).
        88 => {
            let split = world.anim_start(88, 21).max(1);
            let is_horiz = if let Some(p) = world.part_mut(id) {
                let h = p.frame >= split;
                if (h && p.size.0 > p.size.1) || (!h && p.size.1 > p.size.0) {
                    p.size = (p.size.1, p.size.0);
                    p.default_size = p.size;
                }
                h
            } else {
                return;
            };
            world.set_part_outline(id, usize::from(is_horiz));
        }
        // Large Straight Pipe (`97` — `src/behavior/type97.c:reset_97`).
        97 => {
            if let Some(p) = world.part_mut(id) {
                let w = p.size.0.max(1);
                let h = p.size.1.max(1);
                p.vertices = if w > h {
                    vec![
                        Vertex { x: 32, y: 37, angle: 0 },
                        Vertex { x: 32, y: 0, angle: 0 },
                        Vertex { x: 0, y: 0, angle: 0 },
                        Vertex { x: w - 1, y: 0, angle: 0 },
                        Vertex { x: w - 33, y: 0, angle: 0 },
                        Vertex { x: w - 33, y: 37, angle: 0 },
                        Vertex { x: w - 1, y: 37, angle: 0 },
                        Vertex { x: 0, y: 37, angle: 0 },
                    ]
                } else {
                    vec![
                        Vertex { x: 0, y: 32, angle: 0 },
                        Vertex { x: 37, y: 32, angle: 0 },
                        Vertex { x: 37, y: 0, angle: 0 },
                        Vertex { x: 37, y: h - 1, angle: 0 },
                        Vertex { x: 37, y: h - 33, angle: 0 },
                        Vertex { x: 0, y: h - 33, angle: 0 },
                        Vertex { x: 0, y: h - 1, angle: 0 },
                        Vertex { x: 0, y: 0, angle: 0 },
                    ]
                };
                p.recompute_vertex_angles();
            }
        }
        // Pipe T/Cross Connector (`98` — `src/behavior/type98.c:reset_98`).
        98 => {
            world.set_part_outline(id, 0);
        }
        // Pinball Flipper (`116` — `src/behavior/type116.c:reset_116`).
        116 => {
            world.set_part_outline(id, 0);
        }
        // Pool Cue (`117` — `src/behavior/type117.c:reset_117`).
        117 => {
            let orient = world.part(id).map(|p| (p.frame / 7).clamp(0, 7) as usize).unwrap_or(0);
            world.set_part_outline(id, orient);
        }
        // Pool Pocket (`119` — `src/behavior/type119.c:reset_119`).
        119 => {
            let orient = world.part(id).map(|p| p.frame.rem_euclid(8) as usize).unwrap_or(0);
            world.set_part_outline(id, orient);
        }
        // Message Computer (`136` — `src/behavior/type136.c:create_136`, `reset_136`).
        136 => {
            if let Some(p) = world.part_mut(id) {
                if p.span_a[0] == 0 {
                    p.span_a[0] = b'A' as i32;
                }
            }
            world.set_part_outline(id, 0);
        }
        // Egg Timer (`137` — `src/behavior/type137.c:reset_137`).
        137 => {
            let active = world.part(id).map(|p| p.state != 0).unwrap_or(false);
            world.set_part_outline(id, usize::from(active));
        }
        _ => {}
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
        // Boxing Glove (`35` — `src/behavior/type35.c:collide_35`): hitting back button ONLY triggers punch!
        35 => {
            let flipped = world.part(target_id).map(|p| (p.flags2 & 0x10) != 0).unwrap_or(false);
            let trigger_angle = if flipped { 0x4000u16 } else { 0xC000u16 };
            if (impact_angle as u16) == trigger_angle {
                if let Some(tp) = world.part_mut(target_id) {
                    tp.state = 1;
                }
            }
            true
        }
        // Springboard (`39` — `src/behavior/type39.c:collide_39`): big upward launch on top hit!
        39 => {
            let (mtype, mflags2) = match world.part(mover_id) {
                Some(m) => (m.part_type, m.flags2),
                None => return true,
            };
            if edge == 0 && (mflags2 & 0x1000) == 0 {
                if let Some(tp) = world.part_mut(target_id) {
                    tp.state = 1;
                    tp.frame = 0;
                }
                let tv = physics::part_term_vel(world, mtype);
                if let Some(mp) = world.part_mut(mover_id) {
                    mp.contact_part = None;
                    mp.flags &= !1;
                    mp.fixed_y = mp.pos.1 << 9;
                    mp.vel.1 = -mp.vel.1.abs() - 0x800;
                    physics::limit_velocity(tv, mp);
                }
                world.sound_queue.push(SoundEvent::PlaySfx(3021));
                return false;
            }
            true
        }
        // Thumb Tack (`53` — `src/behavior/type53.c:collide_53`): sharp point ONLY pops Balloons/Blimps/HAB.
        53 => {
            const ANGLES_53: [u16; 4] = [0x4000, 0xC000, 0x0000, 0x8000];
            let (mtype, mflags2) = match world.part(mover_id) {
                Some(m) => (m.part_type, m.flags2),
                None => return true,
            };
            if !matches!(mtype, 4 | 79 | 109) {
                return true;
            }
            let tframe = world.part(target_id).map(|t| t.frame).unwrap_or(0);
            let orient = orientation_53(world, tframe);
            let sum = (impact_angle as u16).wrapping_add(ANGLES_53[orient]);
            if (sum & 0x8000) == 0 && edge == 2 && (mflags2 & 0x1000) != 0 {
                if let Some(mp) = world.part_mut(mover_id) {
                    mp.state = if mtype == 79 { 2 } else { 1 };
                }
            }
            true
        }
        // Pinball Bumper (`64` — `src/behavior/type64.c:collide_64`): radial launch at `0x1C00`.
        64 => {
            let ang = match (world.part(target_id), world.part(mover_id)) {
                (Some(t), Some(m)) => physics::part_angle(t, m),
                _ => return true,
            };
            let vx = ((0x1C00i64 * trig_x(ang as i32) as i64) >> 14) as i32;
            let vy = ((0x1C00i64 * trig_y(ang as i32) as i64) >> 14) as i32;
            let wake_54 = world.anim_start(54, 8);
            if let Some(mp) = world.part_mut(mover_id) {
                mp.vel = (vx, vy);
                if mp.part_type == 54 && mp.frame < wake_54 {
                    mp.frame = wake_54;
                }
            }
            if let Some(tp) = world.part_mut(target_id) {
                tp.state = 1;
            }
            world.sound_queue.push(SoundEvent::PlaySfx(3021));
            false
        }
        // Pinball Flipper (`116` — `src/behavior/type116.c:collide_116`): mirrors edge on H-flip & sweeps wedge.
        116 => {
            let (tpos, flipped, vc) = match world.part(target_id) {
                Some(t) => (t.pos, (t.flags2 & 0x10) != 0, t.vertices.len().max(4) as i32),
                None => return true,
            };
            let eff_edge = if flipped {
                ((vc - edge - 2) % vc + vc) % vc
            } else {
                edge
            };
            if eff_edge != 0 {
                return true;
            }
            if let Some(tp) = world.part_mut(target_id) {
                tp.state = 1;
            }
            flipper_launch_116(world, target_id, mover_id);
            let (x0, x1) = if flipped {
                (tpos.0 + 11, tpos.0 + 44)
            } else {
                (tpos.0, tpos.0 + 33)
            };
            let targets = world.find_in_box(Some(target_id), 0x3000, x0, tpos.1, x1, tpos.1 + 33);
            for qid in targets {
                let (qpos, qflags, qtype) = match world.part(qid) {
                    Some(q) => (q.pos, q.flags, q.part_type),
                    None => continue,
                };
                let x_arm = if flipped {
                    qpos.0 - tpos.0 - 11
                } else {
                    tpos.0 - qpos.0 + 33
                };
                let y_rel = qpos.1 - tpos.1;
                if y_rel > 0 && (x_arm < 0 || x_arm <= y_rel) {
                    continue;
                }
                if (qflags & 0x4000) == 0 {
                    if qid != mover_id {
                        flipper_launch_116(world, target_id, qid);
                    }
                } else {
                    match qtype {
                        6 => super::motors::activate_6(world, qid),
                        15 => super::creatures::activate_15(world, qid),
                        16 | 22 | 25 | 37 | 77 | 78 | 137 => {
                            if let Some(q) = world.part_mut(qid) {
                                if q.state == 0 {
                                    q.state = 1;
                                }
                            }
                        }
                        21 => super::electric_light::toggle_switch_21(world, qid),
                        _ => {}
                    }
                }
            }
            world.sound_queue.push(SoundEvent::PlaySfx(3021));
            false
        }
        // Pool Cue (`117` — `src/behavior/type117.c:collide_117`): hitting back butt triggers shot.
        117 => {
            const ANGLES_117: [u16; 8] = [0, 0x2000, 0x4000, 0x6000, 0x8000, 0xA000, 0xC000, 0xE000];
            if let Some(tp) = world.part_mut(target_id) {
                let rem = tp.frame.rem_euclid(7);
                if rem == 0 || rem == 6 {
                    let orient = (tp.frame / 7).clamp(0, 7) as usize;
                    let sum = (impact_angle as u16).wrapping_add(ANGLES_117[orient]);
                    if (sum & 0x8000) == 0 {
                        tp.state = 1;
                        tp.frame = tp.saved_frame + 1;
                    }
                }
            }
            true
        }
        // Pool Table Pocket (`119` — `src/behavior/type119.c:collide_119`): edge 0 swallows ball & fills pocket.
        119 => {
            if edge == 0 {
                if let Some(mp) = world.part_mut(mover_id) {
                    mp.flags2 |= 0x2000;
                }
                if let Some(tp) = world.part_mut(target_id) {
                    if tp.frame < 8 {
                        tp.frame += 8;
                    }
                }
                world.sound_queue.push(SoundEvent::PlaySfx(3063));
            }
            true
        }
        // Trap Door (`73` — `src/behavior/type73.c:collide_73`): heavy object (> 100) landing on top drops door.
        73 => {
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
                let mass = world.part(mover_id).map(|p| p.mass).unwrap_or(0);
                if eff_edge == 0 && mass > 100 {
                    if let Some(tp) = world.part_mut(target_id) {
                        tp.state = 1;
                    }
                    world.sound_queue.push(SoundEvent::PlaySfx(3063));
                }
            }
            true
        }
        // Message Computer (`136` — `src/behavior/type136.c:collide_136`): edge 0 triggers display.
        136 => {
            if edge == 0 {
                let started = if let Some(tp) = world.part_mut(target_id) {
                    if tp.state == 0 {
                        tp.state = 1;
                        tp.frame = 1;
                        true
                    } else {
                        false
                    }
                } else {
                    false
                };
                if started {
                    world.sound_queue.push(SoundEvent::PlaySfx(0xC40));
                }
            }
            true
        }
        // Egg Timer (`137` — `src/behavior/type137.c:collide_137`): top edge starts countdown.
        137 => {
            let (state, flipped, vc) = match world.part(target_id) {
                Some(t) => (t.state, (t.flags2 & 0x10) != 0, t.vertices.len().max(9) as i32),
                None => return true,
            };
            if state == 0 {
                let eff_edge = if flipped {
                    ((vc - edge - 2) % vc + vc) % vc
                } else {
                    edge
                };
                if eff_edge == 0 || (impact_angle == 0 && eff_edge == 8) {
                    if let Some(tp) = world.part_mut(target_id) {
                        tp.state = 1;
                    }
                    reset(world, target_id, 137);
                    world.sound_queue.push(SoundEvent::PlaySfx(0xCA5));
                }
            }
            true
        }
        // Large Curved Pipe (`57` — `src/behavior/type57.c:collide_57`).
        57 => {
            const TURNS_57: [[i32; 4]; 2] = [[0, 3, 2, 1], [3, 1, 0, 2]];
            let mflags2 = world.part(mover_id).map(|m| m.flags2).unwrap_or(0);
            if (edge == 0 || edge == 7) && (mflags2 & 0x1000) == 0 {
                let tframe = world.part(target_id).map(|t| t.frame.clamp(0, 3) as usize).unwrap_or(0);
                let incoming = TURNS_57[usize::from(edge == 7)][tframe];
                return enter_pipe(world, mover_id, target_id, incoming);
            }
            true
        }
        // Accelerator Tube (`88` — `src/behavior/type88.c:collide_88`).
        88 => {
            if edge == 0 || edge == 4 {
                let incoming = world
                    .part(target_id)
                    .map(|t| pipe_direction(world, t))
                    .unwrap_or(0);
                return enter_pipe(world, mover_id, target_id, incoming);
            }
            true
        }
        // Large Straight Pipe (`97` — `src/behavior/type97.c:collide_97`).
        97 => {
            if edge == 0 || edge == 4 {
                let tsize = world.part(target_id).map(|t| t.size).unwrap_or((48, 38));
                let incoming = if tsize.0 > tsize.1 {
                    if edge == 0 { 0 } else { 1 }
                } else if edge == 0 {
                    2
                } else {
                    3
                };
                return enter_pipe(world, mover_id, target_id, incoming);
            }
            true
        }
        // Pipe T/Cross Connector (`98` — `src/behavior/type98.c:collide_98`).
        98 => {
            let incoming = match edge {
                0 => 2,
                5 => 1,
                10 => 3,
                14 => 0,
                _ => return true,
            };
            enter_pipe(world, mover_id, target_id, incoming)
        }
        _ => true,
    }
}

/// Complete pipe network traversal ported from `src/pipes.c:enter_pipe` / `pipe_ends` / `next_pipe` / `leave_pipe`.
/// Directions: `0` = right, `1` = left, `2` = down, `3` = up.
fn enter_pipe(world: &mut SimWorld, mover_id: PartId, start_id: PartId, incoming: i32) -> bool {
    let (m_ropes, m_default_sz) = match world.part(mover_id) {
        Some(m) => ((m.flags2 & 4) != 0 && m.ropes[0].is_some(), m.default_size),
        None => return true,
    };
    if m_ropes {
        return true;
    }

    let mut direction = incoming;
    let mut section_opt = Some(start_id);
    let mut last_id = start_id;
    let mut exit_pt = (0, 0);
    let mut powered = false;
    let mut bend = false;
    let mut distance = 0;
    let mut reversals = 0;
    let mut hops = 0;
    let mut out = direction;

    if let Some(start_sec) = world.part(start_id) {
        if start_sec.part_type == 88 {
            powered = true;
            let flow = pipe_direction(world, start_sec);
            if flow != direction {
                direction = flow;
                reversals = 1;
            }
        }
    }

    while let Some(sec_id) = section_opt {
        let Some(sec) = world.part(sec_id).cloned() else { break };
        last_id = sec_id;
        if sec.part_type == 57 {
            bend = true;
        }
        distance += (sec.size.0 + sec.size.1) / 16;
        let (out_dir, _entry, ex) = pipe_ends(world, &sec, direction);
        exit_pt = ex;
        direction = out_dir;
        out = out_dir;
        let mut probe_dir = out_dir;
        section_opt = next_pipe(world, sec_id, &mut probe_dir, exit_pt);
        if let Some(next_id) = section_opt {
            if let Some(next_sec) = world.part(next_id) {
                if next_sec.part_type == 88 {
                    powered = true;
                    let flow = pipe_direction(world, next_sec);
                    if flow != direction {
                        direction = flow;
                        reversals += 1;
                        if reversals > 1 {
                            section_opt = None;
                        }
                    }
                }
            }
        }
        hops += 1;
        if hops > 400 {
            if let Some(m) = world.part_mut(mover_id) {
                m.flags2 |= 0x2000;
            }
            return false;
        }
    }

    if bend && (m_default_sz.0 > 37 || m_default_sz.1 > 37) {
        if let Some(m) = world.part_mut(mover_id) {
            m.flags2 |= 0x2000;
        }
        return false;
    }
    if reversals > 1 {
        if let Some(m) = world.part_mut(mover_id) {
            m.flags2 |= 0x2000;
        }
        return false;
    }

    let (mtype, mvel) = match world.part(mover_id) {
        Some(m) => (m.part_type, m.vel),
        None => return false,
    };
    let speed = if mtype == 20 {
        0x3000
    } else if powered {
        0x2000
    } else {
        (mvel.0.abs() + mvel.1.abs()) >> 2
    };
    let last_type = world.part(last_id).map(|p| p.part_type).unwrap_or(97);
    let inset = if last_type == 57 {
        30
    } else if last_type == 98 {
        16
    } else {
        32
    };
    if let Some(m) = world.part_mut(mover_id) {
        m.span_b[0] = distance.max(1);
        m.flags3 |= 0x4000;
        let set_vel = powered || bend || mtype == 20;
        match out {
            2 => {
                if set_vel {
                    m.vel.0 = 0;
                    m.vel.1 = speed;
                    if bend { m.pos.0 = exit_pt.0 + 1; }
                }
                let ins = m.default_size.1.min(inset);
                m.pos.1 = exit_pt.1 - ins;
            }
            3 => {
                if set_vel {
                    m.vel.0 = 0;
                    m.vel.1 = -speed;
                    if bend { m.pos.0 = exit_pt.0 + 1; }
                }
                let ins = m.default_size.1.min(inset);
                m.pos.1 = exit_pt.1 - m.default_size.1 + ins;
            }
            0 => {
                if set_vel {
                    m.vel.0 = speed;
                    m.vel.1 = 0;
                    if bend { m.pos.1 = exit_pt.1 - m.default_size.1 + 37; }
                }
                let ins = m.default_size.0.min(inset);
                m.pos.0 = exit_pt.0 - ins;
            }
            _ => {
                if set_vel {
                    m.vel.0 = -speed;
                    m.vel.1 = 0;
                    if bend { m.pos.1 = exit_pt.1 - m.default_size.1 + 37; }
                }
                let ins = m.default_size.0.min(inset);
                m.pos.0 = exit_pt.0 - m.default_size.0 + ins;
            }
        }
        m.prev_pos = m.pos;
        m.old_pos = m.pos;
        m.sync_fixed_from_pos();
        if m.part_type == 70 {
            if m.state != 0 {
                m.state = 4;
            }
            m.contact_part = None;
        }
    }
    if mtype == 54 {
        super::creatures::turn_type_54(world, mover_id, out);
    } else if mtype == 109 {
        let s_turn_l = world.anim_start(109, 3);
        let s_turn_r = world.anim_start(109, 4);
        if let Some(m) = world.part_mut(mover_id) {
            if m.frame == s_turn_r || m.frame == s_turn_l {
                m.frame = m.prev_frame;
            }
            if out == 0 {
                m.flags2 |= 0x10;
            } else if out == 1 {
                m.flags2 &= !0x10;
            }
        }
        super::air_fire::reset(world, mover_id, 109);
    }
    false
}

fn pipe_direction(world: &SimWorld, p: &Part) -> i32 {
    let split = world.anim_start(88, 21).max(1);
    if p.frame < split {
        if (p.flags2 & 32) != 0 { 3 } else { 2 }
    } else if (p.flags2 & 16) != 0 {
        1
    } else {
        0
    }
}

fn pipe_ends(world: &SimWorld, p: &Part, direction: i32) -> (i32, (i32, i32), (i32, i32)) {
    let mut out = direction;
    let (mut ax, mut ay, mut bx, mut by) = (-100, 0, 0, 0);
    if p.part_type == 57 {
        match p.frame.clamp(0, 3) {
            0 => {
                if direction == 0 { out = 2; ax = 0; ay = 0; bx = 32; by = 64; }
                else if direction == 3 { out = 1; ax = 32; ay = 64; bx = 0; by = 0; }
            }
            1 => {
                if direction == 1 { out = 2; ax = 64; ay = 0; bx = 0; by = 64; }
                else if direction == 3 { out = 0; ax = 0; ay = 64; bx = 64; by = 0; }
            }
            2 => {
                if direction == 0 { out = 3; ax = 0; ay = 32; bx = 32; by = 0; }
                else if direction == 2 { out = 1; ax = 32; ay = 0; bx = 0; by = 32; }
            }
            _ => {
                if direction == 1 { out = 3; ax = 64; ay = 32; bx = 0; by = 0; }
                else if direction == 2 { out = 0; ax = 0; ay = 0; bx = 64; by = 32; }
            }
        }
    } else if p.part_type == 97 || p.part_type == 88 {
        let is_horiz = if p.part_type == 88 {
            p.frame >= world.anim_start(88, 21).max(1)
        } else {
            (p.size.0 % 16) == 0
        };
        if is_horiz {
            ay = 0; by = 0;
            if direction == 0 { ax = 0; bx = p.size.0; }
            else if direction == 1 { ax = p.size.0; bx = 0; }
        } else {
            ax = 0; bx = 0;
            if direction == 2 { ay = 0; by = p.size.1; }
            else if direction == 3 { ay = p.size.1; by = 0; }
        }
    } else {
        match direction {
            2 => { ax = 16; bx = 16; ay = 0; by = 80; }
            3 => { ax = 16; bx = 16; ay = 80; by = 0; }
            1 => { ax = 80; bx = 0; ay = 16; by = 16; }
            _ => { ax = 0; bx = 80; ay = 16; by = 16; }
        }
    }
    (out, (p.pos.0 + ax, p.pos.1 + ay), (p.pos.0 + bx, p.pos.1 + by))
}

fn next_pipe(world: &SimWorld, current_id: PartId, direction: &mut i32, exit_pt: (i32, i32)) -> Option<PartId> {
    let mut approx: Option<(i32, PartId)> = None;
    for &qid in &world.static_ids {
        if qid == current_id {
            continue;
        }
        let Some(q) = world.part(qid) else { continue };
        if !matches!(q.part_type, 57 | 88 | 97 | 98) || (q.flags2 & 0x2000) != 0 {
            continue;
        }
        let (out, entry, _) = pipe_ends(world, q, *direction);
        if entry == exit_pt {
            *direction = out;
            return Some(qid);
        }
        if (entry.0 - exit_pt.0).abs() <= 2 && (entry.1 - exit_pt.1).abs() <= 2 && approx.is_none() {
            approx = Some((out, qid));
        }
    }
    if let Some((out, qid)) = approx {
        *direction = out;
        Some(qid)
    } else {
        None
    }
}

pub fn update(world: &mut SimWorld, id: PartId, ptype: u16) {
    match ptype {
        // Boxing Glove (`35` — `src/behavior/type35.c:update_35`).
        35 => {
            let (state, mut frame, pos, flipped) = match world.part(id) {
                Some(p) => (p.state, p.frame, p.pos, (p.flags2 & 0x10) != 0),
                None => return,
            };
            let max_f = max_frame_35(world);
            if state != 0 && frame != max_f {
                frame += 1;
                if let Some(p) = world.part_mut(id) {
                    p.frame = frame;
                }
                reset(world, id, 35);
            }
            if frame == 4 || frame == 5 {
                let idx = (frame - 4) as usize;
                const OFF_UNFLIPPED: [i32; 2] = [-32, -82];
                const OFF_FLIPPED: [i32; 2] = [80, 130];
                let (x0, x1) = if flipped {
                    (pos.0 + 48, pos.0 + OFF_FLIPPED[idx])
                } else {
                    (pos.0 + OFF_UNFLIPPED[idx], pos.0)
                };
                let targets = world.find_in_box(Some(id), 0x3000, x0, pos.1, x1, pos.1 + 31);
                let punch_dir = if flipped { 1 } else { -1 };
                let wake_54 = world.anim_start(54, 8);
                for tid in targets {
                    let (tflags, ttype, tmass) = match world.part(tid) {
                        Some(t) => (t.flags, t.part_type, t.mass),
                        None => continue,
                    };
                    if (tflags & 0x4000) == 0 {
                        let spd = speed_for_mass_35(tmass);
                        if let Some(tp) = world.part_mut(tid) {
                            tp.vel.0 = punch_dir * spd;
                            if ttype == 54 && tp.frame < wake_54 {
                                tp.frame = wake_54;
                            }
                        }
                    } else if ttype == 6 {
                        super::motors::activate_6(world, tid);
                    } else if ttype == 15 {
                        super::creatures::activate_15(world, tid);
                    } else if ttype == 78 {
                        if let Some(tp) = world.part_mut(tid) {
                            tp.state = 1;
                        }
                    }
                }
                if frame == 4 {
                    world.sound_queue.push(SoundEvent::PlaySfx(3035));
                }
            }
        }
        // Springboard (`39` — `src/behavior/type39.c:update_39`).
        39 => {
            let end_f = world.anim_start(39, 4).max(1);
            if let Some(p) = world.part_mut(id) {
                if p.state != 0 && p.frame != end_f {
                    p.frame += 1;
                    if p.frame == end_f {
                        p.state = 0;
                    }
                }
            }
        }
        // Pinball Bumper (`64` — `src/behavior/type64.c:update_64`).
        64 => {
            if let Some(p) = world.part_mut(id) {
                if p.state != 0 {
                    p.frame = 1;
                    p.state = 0;
                } else if p.frame != 0 {
                    p.frame = 0;
                }
            }
        }
        // Trap Door (`73` — `src/behavior/type73.c:update_73`).
        73 => {
            let end_f = world.anim_start(73, 4).max(3);
            let (state, frame, pos, size) = match world.part_mut(id) {
                Some(p) => {
                    p.flags2 |= 0x40;
                    (p.state, p.frame, p.pos, p.size)
                }
                None => return,
            };
            if state != 0 && frame != end_f {
                let nf = frame + 1;
                if let Some(p) = world.part_mut(id) {
                    p.frame = nf;
                }
                if nf == 2 {
                    let targets = world.find_in_box(
                        Some(id),
                        0x1000,
                        pos.0,
                        pos.1,
                        pos.0 + size.0.max(48),
                        pos.1 + size.1.max(16) + 48,
                    );
                    for qid in targets {
                        let qtype = match world.part(qid) {
                            Some(q) => q.part_type,
                            None => continue,
                        };
                        let tv = physics::part_term_vel(world, qtype);
                        if let Some(q) = world.part_mut(qid) {
                            q.vel.1 += 0x800;
                            physics::limit_velocity(tv, q);
                            if q.part_type == 54 {
                                q.span_a[0] = 1;
                            }
                        }
                    }
                    reset(world, id, 73);
                }
            }
        }
        // Pinball Flipper (`116` — `src/behavior/type116.c:update_116`).
        116 => {
            if let Some(p) = world.part_mut(id) {
                if p.state != 0 {
                    p.frame = 1;
                    p.state = 0;
                } else if p.frame != 0 {
                    p.frame = 0;
                }
            }
        }
        // Pool Cue (`117` — `src/behavior/type117.c:update_117`): stays inside its 7-frame orientation & raycasts.
        117 => {
            const INNER_117: [(i32, i32); 8] = [
                (69, 38), (60, 58), (39, 60), (19, 58),
                (10, 38), (19, 18), (39, 10), (60, 18),
            ];
            const OUTER_117: [(i32, i32); 8] = [
                (97, 38), (81, 79), (39, 96), (-2, 79),
                (-20, 38), (-2, -3), (39, -20), (81, -3),
            ];
            const DIRS_117: [u16; 8] = [
                0xC000, 0xE000, 0x0000, 0x2000,
                0x4000, 0x6000, 0x8000, 0xA000,
            ];
            let (state, mut frame, pos) = match world.part(id) {
                Some(p) => (p.state, p.frame, p.pos),
                None => return,
            };
            if state == 0 {
                return;
            }
            if frame.rem_euclid(7) == 6 {
                if let Some(p) = world.part_mut(id) {
                    p.state = 0;
                }
                return;
            }
            frame += 1;
            if let Some(p) = world.part_mut(id) {
                p.frame = frame;
            }
            if frame.rem_euclid(7) == 3 {
                let o = (frame / 7).clamp(0, 7) as usize;
                let p1 = (pos.0 + INNER_117[o].0, pos.1 + INNER_117[o].1);
                let p2 = (pos.0 + OUTER_117[o].0, pos.1 + OUTER_117[o].1);
                let wake_54 = world.anim_start(54, 8);
                let dyn_ids = world.dynamic_ids.clone();
                for qid in dyn_ids {
                    let hit = match world.part(qid) {
                        Some(q) if (q.flags2 & 0x2000) == 0 && (q.flags3 & 0x4000) == 0 => {
                            cue_raycast_117(q, DIRS_117[o], p1, p2).map(|pt| {
                                let cx = q.pos.0 + (q.size.0 >> 1);
                                let cy = q.pos.1 + (q.size.1 >> 1);
                                (pt, cx, cy)
                            })
                        }
                        _ => None,
                    };
                    if let Some(((hx, hy), cx, cy)) = hit {
                        let ang = vector_angle((hx - cx) as i64, (cy - hy) as i64) as u16;
                        let vx = ((0x1C00i64 * trig_x(ang as i32) as i64) >> 14) as i32;
                        let vy = ((0x1C00i64 * trig_y(ang as i32) as i64) >> 14) as i32;
                        if let Some(q) = world.part_mut(qid) {
                            q.vel = (vx, vy);
                            if q.part_type == 54 && q.frame < wake_54 {
                                q.frame = wake_54;
                            }
                        }
                    }
                }
                world.sound_queue.push(SoundEvent::PlaySfx(3063));
            }
        }
        // Egg Timer (`137` — `src/behavior/type137.c:update_137`).
        137 => {
            let pop_start = world.anim_start(137, 0x23).max(1);
            let punch_base = world.anim_start(137, 0x13) + 1;
            let end_frame = world.anim_start(137, 0x14).max(pop_start);
            let (state, frame, span_a, pos, flipped) = match world.part(id) {
                Some(p) => (p.state, p.frame, p.span_a[0], p.pos, (p.flags2 & 0x10) != 0),
                None => return,
            };
            if state == 0 {
                return;
            }
            if state <= 2 {
                if let Some(p) = world.part_mut(id) {
                    p.frame += 1;
                    p.state += 1;
                    p.span_a[0] = 20;
                }
            } else if frame < pop_start {
                if span_a <= 1 {
                    if let Some(p) = world.part_mut(id) {
                        p.span_a[0] = 20;
                        p.frame += 3;
                    }
                    world.sound_queue.push(SoundEvent::PlaySfx(0xC41));
                } else if let Some(p) = world.part_mut(id) {
                    p.span_a[0] -= 1;
                }
            } else if frame != end_frame {
                let nf = frame + 1;
                if let Some(p) = world.part_mut(id) {
                    p.frame = nf;
                }
                let di = nf - punch_base;
                if (0..3).contains(&di) {
                    const OFFSETS_137: [i32; 3] = [13, 34, 55];
                    let off = OFFSETS_137[di as usize];
                    let (x0, x1) = if flipped {
                        (pos.0 - off, pos.0)
                    } else {
                        (pos.0 + 48, pos.0 + 48 + off)
                    };
                    let dir = if flipped { -1 } else { 1 };
                    let wake_54 = world.anim_start(54, 8);
                    let targets = world.find_in_box(Some(id), 0x3000, x0, pos.1 + 16, x1, pos.1 + 36);
                    for tid in targets {
                        let (tflags, ttype, tmass) = match world.part(tid) {
                            Some(t) => (t.flags, t.part_type, t.mass),
                            None => continue,
                        };
                        if (tflags & 0x4000) == 0 {
                            let spd = speed_for_mass_137(tmass);
                            if let Some(tp) = world.part_mut(tid) {
                                tp.vel.0 = dir * spd;
                                if ttype == 54 && tp.frame < wake_54 {
                                    tp.frame = wake_54;
                                }
                            }
                        } else if ttype == 6 {
                            super::motors::activate_6(world, tid);
                        } else if ttype == 15 {
                            super::creatures::activate_15(world, tid);
                        } else if ttype == 78 {
                            if let Some(tp) = world.part_mut(tid) {
                                tp.state = 1;
                            }
                        }
                    }
                }
            }
        }
        // Accelerator Tube (`88` — `src/behavior/type88.c:update_88`): stays within vertical or horizontal half.
        88 => {
            let split = world.anim_start(88, 21).max(1);
            let total = world.anim_count(88).max(2) as i32;
            if let Some(p) = world.part_mut(id) {
                let nf = p.frame + 1;
                if nf == split {
                    p.frame = 1.min(split - 1);
                } else if nf >= total {
                    p.frame = (split + 1).min(total - 1);
                } else {
                    p.frame = nf;
                }
            }
        }
        _ => {}
    }
}
