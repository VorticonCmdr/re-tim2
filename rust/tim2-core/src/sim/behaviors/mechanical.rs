use super::super::part::PartId;
use super::super::physics;
use super::super::trig::{trig_x, trig_y};
use super::super::world::SimWorld;
use crate::gfx::framebuffer::SoundEvent;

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
        // Large Curved Pipe (`57`), Accelerator Tube (`88`), Large Pipes (`97`), T-Connector (`98`).
        57 | 88 | 97 | 98 => {}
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
        // Pinball Flipper (`116`): flicks objects landing on top upward and across!
        116 => {
            if edge == 0 {
                let flipped = world.part(target_id).map(|p| (p.flags2 & 0x10) != 0).unwrap_or(false);
                if let Some(mp) = world.part_mut(mover_id) {
                    mp.vel.1 = -0x1E00;
                    mp.vel.0 = if flipped { -0x1400 } else { 0x1400 };
                }
                if let Some(tp) = world.part_mut(target_id) {
                    tp.state = 1;
                }
                world.sound_queue.push(SoundEvent::PlaySfx(3021));
                return false;
            }
            true
        }
        // Pool Cue (`117`): hitting back end triggers spring-loaded shot along its angle.
        117 => {
            if let Some(tp) = world.part_mut(target_id) {
                if tp.state == 0 {
                    tp.state = 1;
                }
            }
            true
        }
        // Pool Table Pocket (`119`): swallows balls & small objects!
        119 => {
            if let Some(mp) = world.part_mut(mover_id) {
                mp.flags2 |= 0x2000;
            }
            world.sound_queue.push(SoundEvent::PlaySfx(3063));
            false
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
        // Message Computer (`136`): bumping keyboard displays programmed letter.
        136 => {
            if let Some(tp) = world.part_mut(target_id) {
                tp.state = 1;
                tp.frame = tp.saved_frame.max(1);
            }
            world.sound_queue.push(SoundEvent::PlaySfx(3063));
            true
        }
        // Egg Timer (`137`): bumping top knob starts countdown.
        137 => {
            if edge == 0 {
                if let Some(tp) = world.part_mut(target_id) {
                    if tp.state == 0 {
                        tp.state = 1;
                        tp.timer = if tp.span_a[0] > 0 { tp.span_a[0] } else { 48 };
                    }
                }
            }
            true
        }
        // Pipe Network (`57`, `88`, `97`, `98` — `src/pipes.c`).
        57 | 88 | 97 | 98 => enter_pipe(world, mover_id, target_id, edge),
        _ => true,
    }
}

/// Complete pipe network traversal ported from `src/pipes.c:enter_pipe` / `pipe_ends` / `next_pipe` / `leave_pipe`.
/// Directions: `0` = right, `1` = left, `2` = down, `3` = up.
fn enter_pipe(world: &mut SimWorld, mover_id: PartId, start_id: PartId, edge: i32) -> bool {
    let incoming = match edge {
        0 => 2, // entered top -> going down
        4 => 3, // entered bottom -> going up
        6 => 0, // entered left -> going right
        2 => 1, // entered right -> going left
        _ => {
            let v = world.part(mover_id).map(|p| p.vel).unwrap_or((0, 0));
            if v.0.abs() > v.1.abs() {
                if v.0 >= 0 { 0 } else { 1 }
            } else if v.1 >= 0 { 2 } else { 3 }
        }
    };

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

    while let Some(sec_id) = section_opt {
        let Some(sec) = world.part(sec_id).cloned() else { break };
        last_id = sec_id;
        if sec.part_type == 57 {
            bend = true;
        }
        if sec.part_type == 88 {
            powered = true;
            let flow = pipe_direction(&sec);
            if flow != direction {
                direction = flow;
                reversals += 1;
                if reversals > 1 {
                    break;
                }
            }
        }
        distance += (sec.size.0 + sec.size.1) / 16;
        let (out_dir, _entry, ex) = pipe_ends(&sec, direction);
        exit_pt = ex;
        direction = out_dir;
        section_opt = next_pipe(world, sec_id, &mut direction, exit_pt);
        hops += 1;
        if hops > 64 {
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
        ((mvel.0.abs() + mvel.1.abs()) >> 2).max(0x600)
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
        m.span_b[0] = distance;
        match direction {
            2 => {
                m.vel.0 = 0;
                m.vel.1 = speed;
                let ins = m.default_size.1.min(inset);
                if bend { m.pos.0 = exit_pt.0 + 1; }
                m.pos.1 = exit_pt.1 - ins;
            }
            3 => {
                m.vel.0 = 0;
                m.vel.1 = -speed;
                let ins = m.default_size.1.min(inset);
                if bend { m.pos.0 = exit_pt.0 + 1; }
                m.pos.1 = exit_pt.1 - m.default_size.1 + ins;
            }
            0 => {
                m.vel.0 = speed;
                m.vel.1 = 0;
                let ins = m.default_size.0.min(inset);
                m.pos.0 = exit_pt.0 - ins;
                if bend { m.pos.1 = exit_pt.1 - m.default_size.1 + 37; }
            }
            _ => {
                m.vel.0 = -speed;
                m.vel.1 = 0;
                let ins = m.default_size.0.min(inset);
                m.pos.0 = exit_pt.0 - m.default_size.0 + ins;
                if bend { m.pos.1 = exit_pt.1 - m.default_size.1 + 37; }
            }
        }
        m.prev_pos = m.pos;
        m.old_pos = m.pos;
        m.sync_fixed_from_pos();
    }
    false
}

fn pipe_direction(p: &super::super::part::Part) -> i32 {
    if p.size.1 > p.size.0 {
        if (p.flags2 & 32) != 0 { 3 } else { 2 }
    } else if (p.flags2 & 16) != 0 {
        1
    } else {
        0
    }
}

fn pipe_ends(p: &super::super::part::Part, direction: i32) -> (i32, (i32, i32), (i32, i32)) {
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
        if p.size.0 >= p.size.1 {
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
    for &qid in &world.static_ids {
        if qid == current_id {
            continue;
        }
        let Some(q) = world.part(qid) else { continue };
        if !matches!(q.part_type, 57 | 88 | 97 | 98) || (q.flags2 & 0x2000) != 0 {
            continue;
        }
        let (out, entry, _) = pipe_ends(q, *direction);
        if (entry.0 - exit_pt.0).abs() <= 4 && (entry.1 - exit_pt.1).abs() <= 4 {
            *direction = out;
            return Some(qid);
        }
    }
    None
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
        // Pinball Flipper (`116`).
        116 => {
            let count = world.anim_count(116).max(3) as i32;
            if let Some(p) = world.part_mut(id) {
                if p.state != 0 {
                    p.frame += 1;
                    if p.frame >= count {
                        p.frame = 0;
                        p.state = 0;
                    }
                }
            }
        }
        // Pool Cue (`117`): extends and strikes nearby dynamic balls!
        117 => {
            let (state, frame, pos, size, flipped) = match world.part(id) {
                Some(p) => (p.state, p.frame, p.pos, p.size, (p.flags2 & 0x10) != 0),
                None => return,
            };
            let count = world.anim_count(117).max(4) as i32;
            if state != 0 && frame < count - 1 {
                if let Some(p) = world.part_mut(id) {
                    p.frame += 1;
                }
                if frame == 1 {
                    let dir = if flipped { -1 } else { 1 };
                    let targets = world.find_in_box(
                        Some(id),
                        0x1000,
                        pos.0 - 24,
                        pos.1 - 16,
                        pos.0 + size.0.max(48) + 24,
                        pos.1 + size.1.max(24) + 16,
                    );
                    for tid in targets {
                        if let Some(tp) = world.part_mut(tid) {
                            tp.vel.0 += dir * 0x1C00;
                        }
                    }
                    world.sound_queue.push(SoundEvent::PlaySfx(3063));
                }
            }
        }
        // Egg Timer (`137`): countdown then pop arm bumping neighbors.
        137 => {
            let (state, timer, pos, size) = match world.part(id) {
                Some(p) => (p.state, p.timer, p.pos, p.size),
                None => return,
            };
            if state == 1 {
                if timer > 0 {
                    if let Some(p) = world.part_mut(id) {
                        p.timer -= 1;
                        p.frame = ((p.timer / 8) % 3) + 1;
                    }
                } else {
                    let f = 4.min(world.anim_count(137).saturating_sub(1) as i32);
                    if let Some(p) = world.part_mut(id) {
                        p.state = 2;
                        p.frame = f;
                    }
                    let targets = world.find_in_box(
                        Some(id),
                        0x1000,
                        pos.0 - 24,
                        pos.1 - 16,
                        pos.0 + size.0 + 24,
                        pos.1 + size.1 + 16,
                    );
                    for tid in targets {
                        if let Some(tp) = world.part_mut(tid) {
                            tp.vel.0 += if tp.pos.0 < pos.0 { -0x1200 } else { 0x1200 };
                            tp.vel.1 -= 0x600;
                        }
                    }
                    world.sound_queue.push(SoundEvent::PlaySfx(3021));
                }
            }
        }
        // Accelerator Tube (`88`): animates continuously.
        88 => {
            let count = world.anim_count(88).max(1) as i32;
            if let Some(p) = world.part_mut(id) {
                p.frame = (p.frame + 1) % count;
            }
        }
        _ => {}
    }
}
