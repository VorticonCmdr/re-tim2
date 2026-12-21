use super::super::part::PartId;
use super::super::world::SimWorld;
use crate::gfx::framebuffer::SoundEvent;

const DESTRUCTIBLE_WALLS: &[u16] = &[1, 48, 60, 83, 85, 125];
const CANNON_ORIGINS: [(i32, i32); 6] = [(98, 8), (114, 34), (81, -25), (-18, 8), (-26, 34), (6, -25)];
const CANNON_VELS: [(i32, i32); 6] = [
    (0x2400, -0x1000),
    (0x3000, -0x400),
    (0xC00, -0x2000),
    (-0x2400, -0x1000),
    (-0x3000, -0x400),
    (-0xC00, -0x2000),
];
const CANNON_CONTACTS: [(i32, i32); 6] = [(36, 18), (43, 14), (12, 47), (64, 18), (58, 14), (83, 48)];
const REMOTE_ANCHOR_Y: [i32; 5] = [5, 5, 7, 10, 14];

pub fn reset(world: &mut SimWorld, id: PartId, ptype: u16) {
    match ptype {
        4 => {
            // Balloon (`src/behavior/type4.c:reset_4`).
            const ANCHORS_4: [(i32, i32); 4] = [(16, 45), (21, 46), (22, 46), (17, 35)];
            let s1 = world.anim_start(4, 2);
            let s2 = world.anim_start(4, 4);
            let orient = if let Some(p) = world.part_mut(id) {
                let o = if p.frame == 0 {
                    0
                } else if p.frame == s1 {
                    1
                } else if p.frame == s2 {
                    2
                } else {
                    3
                };
                p.anchors[0] = ANCHORS_4[o];
                o
            } else {
                return;
            };
            world.set_part_outline(id, orient);
        }
        18 => {
            // Cannon (`src/behavior/type18.c`).
            if let Some(p) = world.part_mut(id) {
                let idx = (p.saved_frame as usize / 6).min(5);
                p.contact = CANNON_CONTACTS[idx];
            }
        }
        19 => {
            // Dynamite (`src/behavior/type19.c`).
            if let Some(p) = world.part_mut(id) {
                let flipped = (p.flags2 & 0x10) != 0;
                p.contact = (if flipped { 52 } else { 1 }, 5);
            }
        }
        22 => {
            // Remote Control (`src/behavior/type22.c`).
            if let Some(p) = world.part_mut(id) {
                let f = p.frame.clamp(0, 4) as usize;
                p.anchors[0] = (18, REMOTE_ANCHOR_Y[f]);
            }
        }
        75 => {
            // Match-on-a-Spring (`src/behavior/type75.c:reset_75`).
            const ANCHOR_X_75: [[i32; 5]; 2] = [
                [34, 35, 37, 39, 41],
                [2, 1, -1, -3, -5],
            ];
            if let Some(p) = world.part_mut(id) {
                let idx = (p.frame >> 1).clamp(0, 4) as usize;
                let row = usize::from((p.flags2 & 0x10) != 0);
                p.anchors[0] = (ANCHOR_X_75[row][idx], 7);
            }
        }
        79 => {
            // Hot Air Balloon (`src/behavior/type79.c:reset_79`).
            if let Some(p) = world.part_mut(id) {
                p.contact = (17, 59);
                p.anchors[0] = (17, 82);
            }
        }
        36 => {
            // Rocket (`src/behavior/type36.c:reset_36`).
            const CONTACTS_36: [(i32, i32); 3] = [(42, 80), (4, 42), (80, 42)];
            let s1 = world.anim_start(36, 12);
            let s2 = world.anim_start(36, 25);
            let orient = if let Some(p) = world.part_mut(id) {
                let o = usize::from(p.saved_frame >= s1) + usize::from(p.saved_frame >= s2);
                p.contact = CONTACTS_36[o.min(2)];
                o
            } else {
                return;
            };
            world.set_part_outline(id, orient);
        }
        70 => {
            // Missile (`src/behavior/type70.c:reset_70`).
            const CONTACTS_70: [(i32, i32); 3] = [(47, 92), (2, 47), (94, 47)];
            let s1 = world.anim_start(70, 13);
            let s2 = world.anim_start(70, 18);
            let orient = if let Some(p) = world.part_mut(id) {
                let o = usize::from(p.saved_frame >= s1) + usize::from(p.saved_frame >= s2);
                p.contact = CONTACTS_70[o.min(2)];
                o
            } else {
                return;
            };
            world.set_part_outline(id, orient);
        }
        _ => {}
    }
}

pub fn detonate_dynamite(world: &mut SimWorld, id: PartId) {
    let pos = match world.part(id) {
        Some(p) if (p.flags2 & 0x2000) == 0 => p.pos,
        _ => return,
    };
    let last = world.anim_count(19).saturating_sub(1) as i32;
    if let Some(p) = world.part_mut(id) {
        p.flags2 |= 0x2000;
        p.frame = last.max(0);
    }
    let blast = world.spawn_created_part(41, pos.0 - 15, pos.1 - 19, Some(true));
    if let Some(b) = world.part_mut(blast) {
        b.state = 1;
    }
}

pub fn detonate_nitro(world: &mut SimWorld, id: PartId) {
    let pos = match world.part(id) {
        Some(p) if (p.flags2 & 0x2000) == 0 => p.pos,
        _ => return,
    };
    if let Some(p) = world.part_mut(id) {
        p.flags2 |= 0x2000;
    }
    let blast = world.spawn_created_part(41, pos.0 - 20, pos.1 - 24, Some(true));
    if let Some(b) = world.part_mut(blast) {
        b.state = 1;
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
        // Balloon (`4` — `src/behavior/type4.c:collide_4`): only Phazer pulse (`20`) triggers here.
        // Sharp tools (`37`/`77`/`53`) and flames enforce their own directional checks.
        4 => {
            let mtype = world.part(mover_id).map(|p| p.part_type).unwrap_or(0);
            if mtype == 20 {
                if let Some(tp) = world.part_mut(target_id) {
                    tp.state = 1;
                }
            }
            true
        }
        // Bike Pump (`16` — `src/behavior/type16.c:collide_16`): top hit pumps air!
        16 => {
            if edge == 0 || edge == 2 {
                if let Some(tp) = world.part_mut(target_id) {
                    if tp.state == 0 {
                        tp.state = 1;
                    }
                }
            }
            true
        }
        // Dynamite (`19`): phazer pulse detonates instantly.
        19 => {
            if world.part(mover_id).map(|p| p.part_type == 20).unwrap_or(false) {
                detonate_dynamite(world, target_id);
            }
            true
        }
        // Remote Control (`22` — `src/behavior/type22.c:collide_22`): top impact presses button.
        22 => {
            if impact_angle == 0 || edge == 0 {
                if let Some(tp) = world.part_mut(target_id) {
                    if tp.state == 0 {
                        tp.state = 1;
                    }
                }
            }
            true
        }
        // Vacuum (`51` — `src/behavior/type51.c:collide_51`): swallows parts hitting active nozzle.
        51 => {
            let (state, flipped, vc) = match world.part(target_id) {
                Some(t) => (t.state, (t.flags2 & 0x10) != 0, t.vertices.len().max(8) as i32),
                None => return true,
            };
            let eff_edge = if flipped {
                ((vc - edge - 2) % vc + vc) % vc
            } else {
                edge
            };
            if state != 0 && (eff_edge == 5 || (impact_angle as u16) == 0x8000) {
                swallow_vacuum_victim(world, mover_id);
                return false;
            }
            true
        }
        // Remote Control Explosives (`55`): phazer pulse detonates.
        55 => {
            if world.part(mover_id).map(|p| p.part_type == 20).unwrap_or(false) {
                if let Some(tp) = world.part_mut(target_id) {
                    tp.state = 1;
                }
            }
            true
        }
        // Missile (`70`): detonates into Explosion on hard impact while flying.
        70 => {
            let state = world.part(target_id).map(|p| p.state).unwrap_or(0);
            if state >= 2 {
                detonate_dynamite(world, target_id);
                return false;
            }
            true
        }
        // Nitroglycerine (`74`): explodes when bumped hard!
        74 => {
            let mvel = world.part(mover_id).map(|p| p.vel).unwrap_or((0, 0));
            if mvel.0.abs() + mvel.1.abs() > 280 {
                detonate_nitro(world, target_id);
                return false;
            }
            true
        }
        // Flint & Tinder (`78`): bump starts a fire!
        78 => {
            if let Some(tp) = world.part_mut(target_id) {
                if tp.state == 0 {
                    tp.state = 1;
                }
            }
            true
        }
        // Blimp (`109`): bounces off walls and reverses; pops on sharp/flames.
        109 => {
            let mtype = world.part(mover_id).map(|p| p.part_type).unwrap_or(0);
            if matches!(mtype, 20 | 33 | 37 | 45 | 53 | 75 | 77 | 78 | 138) {
                if let Some(tp) = world.part_mut(target_id) {
                    tp.state = if matches!(mtype, 45 | 75 | 78 | 138) { 2 } else { 1 };
                }
            } else if let Some(tp) = world.part_mut(target_id) {
                tp.flags2 ^= 0x10;
                tp.vel.0 = -tp.vel.0;
            }
            true
        }
        // Hot Air Balloon (`79`): sharp parts pop.
        79 => {
            let mtype = world.part(mover_id).map(|p| p.part_type).unwrap_or(0);
            if matches!(mtype, 20 | 33 | 37 | 53 | 77) {
                if let Some(tp) = world.part_mut(target_id) {
                    tp.state = 2;
                }
            }
            true
        }
        _ => true,
    }
}

pub fn on_pull_checked(
    world: &mut SimWorld,
    puller_id: PartId,
    target_id: PartId,
    target_type: u16,
    direction: i32,
    force: i32,
) -> bool {
    match target_type {
        // Balloon (`4` — `src/behavior/type4.c:pull_4`).
        4 => {
            if (direction & 7) == 1 {
                return false;
            }
            let puller_type = world.part(puller_id).map(|p| p.part_type).unwrap_or(0);
            let tforce = world.part(target_id).map(|p| p.force).unwrap_or(0);
            if matches!(puller_type, 3 | 139) {
                tforce > force
            } else {
                tforce.saturating_mul(2) > force
            }
        }
        _ => {
            on_pull(world, puller_id, target_id, target_type, direction);
            false
        }
    }
}

pub fn on_pull(world: &mut SimWorld, _puller_id: PartId, target_id: PartId, target_type: u16, direction: i32) {
    match target_type {
        // Remote Control (`22`): pulling button down detonates linked explosives!
        22 => {
            if (direction & 4) != 0 {
                if let Some(p) = world.part_mut(target_id) {
                    if p.state == 0 {
                        p.state = 1;
                    }
                }
            }
        }
        // Match-on-a-Spring (`75`): pulling peg pops match up lit!
        75 => {
            if let Some(p) = world.part_mut(target_id) {
                if p.state == 0 {
                    p.state = 1;
                }
            }
        }
        // Balloon (`4`) / Hot Air Balloon (`79`): tether tension checks.
        4 | 79 => {
            let _ = direction;
        }
        _ => {}
    }
}

pub fn update(world: &mut SimWorld, id: PartId, ptype: u16) {
    match ptype {
        // Balloon (`4` — `src/behavior/type4.c:update_4`): pops within color sub-sequence & detaches rope into type `49`.
        4 => {
            let (state, frame, saved_frame, flags2, rope_opt, link0) = match world.part(id) {
                Some(p) => (
                    p.state,
                    p.frame,
                    p.saved_frame,
                    p.flags2,
                    p.ropes[0].clone(),
                    p.links[0],
                ),
                None => return,
            };
            if state == 0 {
                return;
            }
            let mut new_flags2 = flags2 | 0x40;
            let new_frame = if frame == saved_frame {
                world.sound_queue.push(SoundEvent::PlaySfx(3004));
                frame + 1
            } else {
                let nf = frame + 1;
                if world.frame_end(4, nf) != 0 {
                    new_flags2 |= 0x2000;
                    nf - 1
                } else {
                    nf
                }
            };
            if let Some(p) = world.part_mut(id) {
                p.flags2 = new_flags2;
                p.frame = new_frame;
            }
            if (new_flags2 & 0x2000) == 0 && state == 1 {
                if let Some(rope_ref) = rope_opt {
                    let owner_id = rope_ref.owner;
                    let (ex, ey, is_first) = if let Some(r) = world.part(owner_id).and_then(|o| o.ropes[0].as_ref()) {
                        if r.first == Some(id) {
                            (r.ends[0].0, r.ends[0].1, true)
                        } else {
                            (r.ends[1].0, r.ends[1].1, false)
                        }
                    } else {
                        return;
                    };
                    let end_id = world.spawn_created_part(49, ex, ey, Some(false));
                    let mut updated_rope = rope_ref.clone();
                    if is_first {
                        updated_rope.first = Some(end_id);
                    } else {
                        updated_rope.last = Some(end_id);
                    }
                    if let Some(ep) = world.part_mut(end_id) {
                        ep.flags |= 0x10;
                        ep.links[0] = link0;
                        ep.ropes[0] = Some(updated_rope.clone());
                        ep.pos = (ex, ey);
                        ep.prev_pos = (ex, ey);
                        ep.old_pos = (ex, ey);
                        ep.sync_fixed_from_pos();
                    }
                    if let Some(nid) = link0 {
                        let slot = super::super::belts_ropes::link_slot(world, id, nid);
                        if slot >= 0 {
                            if let Some(np) = world.part_mut(nid) {
                                np.links[slot as usize] = Some(end_id);
                                if np.part_type == 7 {
                                    np.ropes[1] = Some(updated_rope.clone());
                                } else {
                                    np.ropes[slot as usize] = Some(updated_rope.clone());
                                }
                            }
                        }
                    }
                    if let Some(op) = world.part_mut(owner_id) {
                        if let Some(r) = op.ropes[0].as_mut() {
                            if is_first {
                                r.first = Some(end_id);
                            } else {
                                r.last = Some(end_id);
                            }
                        }
                    }
                    if let Some(p) = world.part_mut(id) {
                        p.ropes[0] = None;
                        p.links[0] = None;
                    }
                }
            }
        }
        // Bike Pump (`16` — `src/behavior/type16.c:update_16`).
        16 => {
            let (state, frame, pos, size, flipped) = match world.part(id) {
                Some(p) => (p.state, p.frame, p.pos, p.size, (p.flags2 & 0x10) != 0),
                None => return,
            };
            if state == 1 && frame < 2 {
                if let Some(p) = world.part_mut(id) {
                    p.frame += 1;
                }
                let cy = pos.1 + size.1 / 2;
                let (x0, x1, base_push) = if flipped {
                    (pos.0 - 128, pos.0, -0x1400)
                } else {
                    (pos.0 + size.0, pos.0 + size.0 + 128, 0x1400)
                };
                blow_air(world, id, x0, cy - 10, x1, cy + 16, base_push, 7);
                world.sound_queue.push(SoundEvent::PlaySfx(3021));
            }
        }
        // Electric Fan (`24` — `src/behavior/type24.c:update_24`).
        24 => {
            let (state, pos, size, flipped) = match world.part(id) {
                Some(p) => (p.state, p.pos, p.size, (p.flags2 & 0x10) != 0),
                None => return,
            };
            if state != 0 {
                let count = world.anim_count(24).max(2) as i32;
                if let Some(p) = world.part_mut(id) {
                    p.frame += 1;
                    if p.frame == 0 || p.frame >= count {
                        p.frame = 1.min(count - 1);
                    }
                }
                let (x0, x1, base_push) = if flipped {
                    (pos.0 + size.0, pos.0 + size.0 + 256, 0x1000)
                } else {
                    (pos.0 - 256, pos.0, -0x1000)
                };
                blow_air(world, id, x0, pos.1, x1, pos.1 + size.1.max(32), base_push, 8);
            } else if let Some(p) = world.part_mut(id) {
                p.frame = 0;
            }
        }
        // Vacuum (`51` — `src/behavior/type51.c:update_51`): sucks upward from below nozzle.
        51 => {
            let (state, pos, size, flipped) = match world.part(id) {
                Some(p) => (p.state, p.pos, p.size, (p.flags2 & 0x10) != 0),
                None => return,
            };
            if state != 0 {
                let count = world.anim_count(51).max(2) as i32;
                if let Some(p) = world.part_mut(id) {
                    p.frame = (p.frame + 1) % count;
                    if p.frame == 0 {
                        p.frame = 1.min(count - 1);
                    }
                }
                let sw = size.0.max(59);
                let sh = size.1.max(33);
                let nozzle_x = pos.0 + if flipped { 0x2C } else { 0x10 };
                let victims = world.find_in_box(Some(id), 0x1000, pos.0, pos.1, pos.0 + sw, pos.1 + sh + 64);
                for vid in victims {
                    let (vpos, vold_pos, vdef_w, vvel, vmass, vtype) = match world.part(vid) {
                        Some(vp) => (vp.pos, vp.old_pos, vp.default_size.0, vp.vel, vp.mass, vp.part_type),
                        None => continue,
                    };
                    if vpos.1 <= pos.1 + 0x1F {
                        continue;
                    }
                    if let Some(vp) = world.part_mut(vid) {
                        vp.flags &= !1;
                    }
                    let v_mid_x = vpos.0 + (vdef_w >> 1);
                    if (v_mid_x - nozzle_x).abs() <= 16 && vpos.1 < pos.1 + 0x21 {
                        swallow_vacuum_victim(world, vid);
                        continue;
                    }
                    if vvel.1 > -0x400 {
                        let sep_y = (vpos.1 - (pos.1 + sh)).abs().min(64);
                        let pull = ((speed_for_mass_51(vmass) as i64 * (80 - sep_y) as i64) >> 6) as i32;
                        let new_vy = (vvel.1 - pull).max(-0x400);
                        let mut new_vx = vvel.0;
                        if vpos.1 != vold_pos.1 || new_vy < 0 {
                            let half = pull >> 1;
                            if v_mid_x < nozzle_x - 4 {
                                if new_vx < 0x200 {
                                    new_vx = (new_vx + half).min(0x200);
                                }
                            } else if v_mid_x > nozzle_x + 4 {
                                if new_vx > -0x200 {
                                    new_vx = (new_vx - half).max(-0x200);
                                }
                            } else if new_vx > 0 {
                                new_vx = (new_vx - half).max(0);
                            } else if new_vx < 0 {
                                new_vx = (new_vx + half).min(0);
                            }
                        }
                        if let Some(vp) = world.part_mut(vid) {
                            vp.vel = (new_vx, new_vy);
                        }
                    }
                    if vtype == 45 {
                        if let Some(vp) = world.part_mut(vid) {
                            vp.span_b[0] = 0;
                            vp.state = 0;
                            vp.frame = 0;
                        }
                    }
                }
            } else if let Some(p) = world.part_mut(id) {
                p.frame = 0;
            }
        }
        // Cannon (`18` — `src/behavior/type18.c:update_18`).
        18 => {
            let (state, span_b, frame, saved_frame, pos) = match world.part(id) {
                Some(p) => (p.state, p.span_b[0], p.frame, p.saved_frame, p.pos),
                None => return,
            };
            if state == 0 && span_b > 20 {
                if let Some(p) = world.part_mut(id) {
                    p.state = 1;
                }
            }
            let state = world.part(id).map(|p| p.state).unwrap_or(0);
            if state == 1 {
                let count = world.anim_count(18) as i32;
                let fire_at = (saved_frame + 3).min(count.saturating_sub(1));
                if frame < fire_at {
                    if let Some(p) = world.part_mut(id) {
                        p.frame += 1;
                    }
                    if frame + 1 == fire_at {
                        let idx = (saved_frame as usize / 6).min(5);
                        let ox = pos.0 + CANNON_ORIGINS[idx].0;
                        let oy = pos.1 + CANNON_ORIGINS[idx].1;
                        let ball = world.spawn_created_part(43, ox, oy, Some(false));
                        if let Some(bp) = world.part_mut(ball) {
                            bp.vel = CANNON_VELS[idx];
                        }
                        if let Some(p) = world.part_mut(id) {
                            p.state = 2;
                        }
                        world.sound_queue.push(SoundEvent::PlaySfx(3018));
                    }
                }
            }
        }
        // Dynamite (`19` — `src/behavior/type19.c:update_19`).
        19 => {
            let (state, span_b, frame, count) = match world.part(id) {
                Some(p) => (p.state, p.span_b[0], p.frame, world.anim_count(19) as i32),
                None => return,
            };
            if state == 0 && span_b > 20 {
                if let Some(p) = world.part_mut(id) {
                    p.state = 1;
                }
            }
            if world.part(id).map(|p| p.state != 0).unwrap_or(false) {
                if frame + 1 >= count.max(2) {
                    detonate_dynamite(world, id);
                } else if let Some(p) = world.part_mut(id) {
                    p.frame += 1;
                }
            }
        }
        // Remote Control (`22` — `src/behavior/type22.c:update_22`).
        22 => {
            let (state, frame, count, linked) = match world.part(id) {
                Some(p) => (p.state, p.frame, world.anim_count(22) as i32, p.links[1]),
                None => return,
            };
            if state == 1 {
                if frame + 1 >= count.max(2) {
                    if let Some(p) = world.part_mut(id) {
                        p.state = 2;
                    }
                    if let Some(exp_id) = linked {
                        if let Some(ep) = world.part_mut(exp_id) {
                            ep.state = 1;
                        }
                    }
                } else if let Some(p) = world.part_mut(id) {
                    p.frame += 1;
                }
                reset(world, id, 22);
            }
        }
        // Remote Control Explosives (`55`).
        55 => {
            let state = world.part(id).map(|p| p.state).unwrap_or(0);
            if state != 0 {
                detonate_dynamite(world, id);
            }
        }
        // Explosion (`41` — `src/behavior/type41.c:update_41`).
        41 => {
            let (frame, count, pos) = match world.part(id) {
                Some(p) => (p.frame, world.anim_count(41) as i32, p.pos),
                None => return,
            };
            if frame == 1 {
                // Blast radius! Destroy destructible walls, chain-detonate explosives, push objects.
                let victims = world.find_in_box(
                    Some(id),
                    0x3000,
                    pos.0 - 40,
                    pos.1 - 36,
                    pos.0 + 72,
                    pos.1 + 64,
                );
                for vid in victims {
                    let (vtype, vflags, vpos) = match world.part(vid) {
                        Some(v) => (v.part_type, v.flags, v.pos),
                        None => continue,
                    };
                    if DESTRUCTIBLE_WALLS.contains(&vtype) {
                        if let Some(vp) = world.part_mut(vid) {
                            vp.flags2 |= 0x2000;
                        }
                        continue;
                    }
                    match vtype {
                        4 => { if let Some(vp) = world.part_mut(vid) { vp.state = 1; } }
                        79 | 109 => { if let Some(vp) = world.part_mut(vid) { vp.state = 2; } }
                        19 => detonate_dynamite(world, vid),
                        55 => { if let Some(vp) = world.part_mut(vid) { vp.state = 1; } }
                        74 => detonate_nitro(world, vid),
                        6 => super::motors::activate_6(world, vid),
                        15 => super::creatures::activate_15(world, vid),
                        _ if (vflags & 0x4000) == 0 => {
                            let dx = (vpos.0 - pos.0) as f32;
                            let dy = (vpos.1 - pos.1) as f32;
                            let d = (dx * dx + dy * dy).sqrt().max(1.0);
                            if let Some(vp) = world.part_mut(vid) {
                                vp.vel.0 += ((dx / d) * 0x2000 as f32) as i32;
                                vp.vel.1 += ((dy / d) * 0x2000 as f32) as i32;
                            }
                        }
                        _ => {}
                    }
                }
                world.sound_queue.push(SoundEvent::PlaySfx(3018));
            }
            if let Some(p) = world.part_mut(id) {
                p.frame += 1;
                if p.frame >= count.max(4) {
                    p.flags2 |= 0x2000;
                }
            }
        }
        // Rocket (`36`) & Missile (`70`).
        36 | 70 => {
            let (state, span_b, saved_frame) = match world.part(id) {
                Some(p) => (p.state, p.span_b[0], p.saved_frame),
                None => return,
            };
            if state == 0 && span_b > 20 {
                if let Some(p) = world.part_mut(id) {
                    p.state = 1;
                }
            }
            let state = world.part(id).map(|p| p.state).unwrap_or(0);
            if state != 0 {
                let (s1, s2) = if ptype == 36 {
                    (world.anim_start(36, 12), world.anim_start(36, 25))
                } else {
                    (world.anim_start(70, 13), world.anim_start(70, 18))
                };
                let orient = usize::from(saved_frame >= s1) + usize::from(saved_frame >= s2);
                let count = world.anim_count(ptype).max(2) as i32;
                if let Some(p) = world.part_mut(id) {
                    p.state = 2;
                    p.frame = (p.frame + 1).max(1) % count;
                    // Thrust by DOS orientation (`0` = up, `1` = right, `2` = left).
                    match orient {
                        1 => p.vel.0 = (p.vel.0 + 0x280).min(0x2000),
                        2 => p.vel.0 = (p.vel.0 - 0x280).max(-0x2000),
                        _ => p.vel.1 = (p.vel.1 - 0x300).max(-0x2200),
                    }
                }
                super::activate_nearby(world, id, -10, 42, -10, 54);
            }
        }
        // Candle (`138`), Aladdin's Lamp (`45`), Match-on-a-Spring (`75`), Flint & Tinder (`78`).
        45 | 75 | 78 | 138 => {
            let (state, span_b) = match world.part(id) {
                Some(p) => (p.state, p.span_b[0]),
                None => return,
            };
            if state == 0 && span_b > 20 {
                if let Some(p) = world.part_mut(id) {
                    p.state = 1;
                }
            }
            if world.part(id).map(|p| p.state != 0).unwrap_or(false) {
                let count = world.anim_count(ptype).max(2) as i32;
                if let Some(p) = world.part_mut(id) {
                    p.frame = if p.frame + 1 >= count { 1.min(count - 1) } else { p.frame + 1 };
                }
                super::activate_nearby(world, id, -12, 48, -24, 36);
            }
        }
        // Coffee Pot (`62`): heated from below -> boils & pushes steam upward!
        62 => {
            let (state, pos, size) = match world.part(id) {
                Some(p) => (p.state, p.pos, p.size),
                None => return,
            };
            if state != 0 {
                let count = world.anim_count(62).max(2) as i32;
                if let Some(p) = world.part_mut(id) {
                    p.frame = (p.frame + 1) % count;
                }
                let above = world.find_in_box(
                    Some(id),
                    0x3000,
                    pos.0 - 8,
                    pos.1 - 128,
                    pos.0 + size.0.max(32) + 8,
                    pos.1,
                );
                for aid in above {
                    if let Some(ap) = world.part_mut(aid) {
                        if ap.part_type == 40 {
                            ap.state = 1;
                            ap.span_b[0] = 20;
                        } else if (ap.flags & 0x4000) == 0 {
                            ap.vel.1 = (ap.vel.1 - 0x260).max(-0x1800);
                        }
                    }
                }
            }
        }
        // Anti-Gravity Pad (`69`): reverses gravity for dynamic parts above it!
        69 => {
            let (pos, size) = match world.part(id) {
                Some(p) => (p.pos, p.size),
                None => return,
            };
            let above = world.find_in_box(Some(id), 0x1000, pos.0, pos.1 - 220, pos.0 + size.0.max(32), pos.1 + 4);
            for aid in above {
                if let Some(ap) = world.part_mut(aid) {
                    ap.flags3 |= 0x0800;
                }
            }
        }
        // Hot Air Balloon (`79`): lit burner rises; state 2 = popped.
        79 => {
            let state = world.part(id).map(|p| p.state).unwrap_or(0);
            if state == 1 {
                if let Some(p) = world.part_mut(id) {
                    p.vel.1 = (p.vel.1 - 180).max(-0x1000);
                }
            } else if state == 2 {
                if let Some(p) = world.part_mut(id) {
                    p.flags2 |= 0x2000;
                }
                world.sound_queue.push(SoundEvent::PlaySfx(3004));
            }
        }
        // Fireworks (`80`).
        80 => {
            let (state, span_b) = match world.part(id) {
                Some(p) => (p.state, p.span_b[0]),
                None => return,
            };
            if state == 0 && span_b > 20 {
                if let Some(p) = world.part_mut(id) {
                    p.state = 1;
                }
            }
            if world.part(id).map(|p| p.state != 0).unwrap_or(false) {
                let count = world.anim_count(80).max(2) as i32;
                if let Some(p) = world.part_mut(id) {
                    p.frame = (p.frame + 1) % count;
                }
            }
        }
        // Blimp (`109`): cruises straight horizontally until bumped.
        109 => {
            let (state, flipped) = match world.part(id) {
                Some(p) => (p.state, (p.flags2 & 0x10) != 0),
                None => return,
            };
            if state == 2 {
                detonate_nitro(world, id);
            } else if state == 1 {
                if let Some(p) = world.part_mut(id) {
                    p.flags2 |= 0x2000;
                }
                world.sound_queue.push(SoundEvent::PlaySfx(3004));
            } else if let Some(p) = world.part_mut(id) {
                p.vel.0 = if flipped { -0x600 } else { 0x600 };
                p.vel.1 = 0;
            }
        }
        _ => {}
    }
}

fn speed_for_mass_51(mass: i32) -> i32 {
    if mass < 2 {
        0xC00
    } else if mass < 6 {
        0xA00
    } else if mass < 10 {
        0x800
    } else if mass < 21 {
        0x600
    } else if mass < 121 {
        0x400
    } else if mass < 151 {
        0x200
    } else if mass < 201 {
        0x100
    } else {
        0x80
    }
}

fn swallow_vacuum_victim(world: &mut SimWorld, vid: PartId) {
    if let Some(vp) = world.part_mut(vid) {
        if vp.part_type == 4 {
            vp.state = 1;
        } else {
            vp.flags2 |= 0x2000;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn blow_air(
    world: &mut SimWorld,
    source_id: PartId,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    base_push: i32,
    shift: u32,
) {
    let (sx, sw) = world
        .part(source_id)
        .map(|p| (p.pos.0, p.size.0.max(p.default_size.0)))
        .unwrap_or((0, 0));
    let targets = world.find_in_box(Some(source_id), 0x3000, x0, y0, x1, y1);
    for tid in targets {
        let (ttype, tflags, tpos, twidth, tmass) = match world.part(tid) {
            Some(t) => (t.part_type, t.flags, t.pos, t.size.0.max(t.default_size.0), t.mass.max(1)),
            None => continue,
        };
        if ttype == 40 {
            if let Some(tp) = world.part_mut(tid) {
                tp.state = 1;
                tp.span_b[0] = 20;
            }
        } else if (tflags & 0x4000) == 0 {
            let sep_x = if base_push > 0 {
                (tpos.0 - (sx + sw)).max(0)
            } else {
                (sx - (tpos.0 + twidth)).max(0)
            };
            let falloff = (256 - sep_x).max(16);
            let push = ((base_push as i64 * falloff as i64) >> shift) / tmass as i64;
            if let Some(tp) = world.part_mut(tid) {
                tp.vel.0 = (tp.vel.0 + push as i32).clamp(-0x2000, 0x2000);
            }
            // Air extinguishes open flames (`45`, `78`, `138`).
            if matches!(ttype, 45 | 78 | 138) {
                if let Some(tp) = world.part_mut(tid) {
                    tp.state = 0;
                    tp.span_b[0] = 0;
                    tp.frame = 0;
                }
            }
        }
    }
}
