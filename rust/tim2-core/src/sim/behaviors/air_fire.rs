use super::super::part::PartId;
use super::super::physics;
use super::super::trig::{trig_x, trig_y};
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
const CANNON_OFFSETS: [(i32, i32); 6] = [(18, 8), (24, 2), (6, 16), (-18, 8), (-24, 2), (-6, 16)];
const CANNON_CONTACTS: [(i32, i32); 6] = [(36, 18), (43, 14), (12, 47), (64, 18), (58, 14), (83, 48)];
const REMOTE_ANCHOR_Y: [i32; 5] = [5, 5, 7, 10, 14];
const MISSILE_OFF_X: [i32; 12] = [-15, 60, 10, 15, 60, 10, 0, 80, -10, 0, 40, 20];
const MISSILE_OFF_Y: [i32; 12] = [-10, -1, -1, -10, 39, 39, -30, 19, 19, 10, 19, 19];
const MISSILE_BOXES: [(i32, i32, i32, i32); 3] = [(39, 54, 71, 105), (-12, 24, 40, 55), (90, 125, 39, 54)];

#[inline]
fn cannon_seqs(world: &SimWorld) -> ([i32; 6], [i32; 6], [i32; 6]) {
    let starts = [
        world.anim_start(18, 1),
        world.anim_start(18, 4),
        world.anim_start(18, 7),
        world.anim_start(18, 34),
        world.anim_start(18, 41),
        world.anim_start(18, 47),
    ];
    let fires = [
        world.anim_start(18, 29),
        world.anim_start(18, 30),
        world.anim_start(18, 31),
        world.anim_start(18, 39),
        world.anim_start(18, 44),
        world.anim_start(18, 51),
    ];
    let ends = [
        world.anim_start(18, 3),
        world.anim_start(18, 6),
        world.anim_start(18, 9),
        world.anim_start(18, 40),
        world.anim_start(18, 46),
        world.anim_start(18, 52),
    ];
    (starts, fires, ends)
}

#[inline]
fn rocket_seqs(world: &SimWorld) -> ([i32; 3], [i32; 3], [i32; 3], [i32; 3], [i32; 3]) {
    (
        [world.anim_start(36, 2), world.anim_start(36, 12), world.anim_start(36, 25)],
        [world.anim_start(36, 17), world.anim_start(36, 18), world.anim_start(36, 21)],
        [world.anim_start(36, 9), world.anim_start(36, 14), world.anim_start(36, 23)],
        [world.anim_start(36, 8), world.anim_start(36, 15), world.anim_start(36, 24)],
        [world.anim_start(36, 12), world.anim_start(36, 25), world.anim_start(36, -1)],
    )
}

#[inline]
fn missile_seqs(world: &SimWorld) -> ([i32; 3], [i32; 3], [i32; 3], [i32; 3]) {
    (
        [world.anim_start(70, 2), world.anim_start(70, 13), world.anim_start(70, 18)],
        [world.anim_start(70, 4), world.anim_start(70, 15), world.anim_start(70, 20)],
        [world.anim_start(70, 3), world.anim_start(70, 16), world.anim_start(70, 21)],
        [world.anim_start(70, 12), world.anim_start(70, 17), world.anim_start(70, 22)],
    )
}

#[inline]
fn fireworks_seqs(world: &SimWorld) -> ([i32; 3], [i32; 3], [i32; 3], [i32; 3]) {
    (
        [world.anim_start(80, 10), world.anim_start(80, 14), world.anim_start(80, 17)],
        [world.anim_start(80, 11), world.anim_start(80, 15), world.anim_start(80, 18)],
        [world.anim_start(80, 6), world.anim_start(80, 7), world.anim_start(80, 8)],
        [world.anim_start(80, 12), world.anim_start(80, 16), world.anim_start(80, -1)],
    )
}

#[inline]
fn spawn_explosion(world: &mut SimWorld, x: i32, y: i32) -> PartId {
    let blast = world.spawn_created_part(41, x, y, Some(true));
    if let Some(b) = world.part_mut(blast) {
        b.flags |= 0x10;
        b.sync_fixed_from_pos();
    }
    blast
}

fn detach_rope_end(
    world: &mut SimWorld,
    id: PartId,
    replacement_type: u16,
    custom_pos: Option<(i32, i32)>,
    copy_flip: bool,
) -> Option<PartId> {
    let (rope_opt, link0, flags2) = match world.part(id) {
        Some(p) => (p.ropes[0].clone(), p.links[0], p.flags2),
        None => return None,
    };
    let rope_ref = rope_opt?;
    let owner_id = rope_ref.owner;
    let (rx, ry, is_first) = match world.part(owner_id).and_then(|o| o.ropes[0].as_ref()) {
        Some(r) => {
            if r.first == Some(id) {
                (r.ends[0].0, r.ends[0].1, true)
            } else {
                (r.ends[1].0, r.ends[1].1, false)
            }
        }
        None => return None,
    };
    let (ex, ey) = custom_pos.unwrap_or((rx, ry));
    let end_id = world.spawn_created_part(replacement_type, ex, ey, Some(false));
    let mut updated_rope = rope_ref.clone();
    if is_first {
        updated_rope.first = Some(end_id);
    } else {
        updated_rope.last = Some(end_id);
    }
    if let Some(ep) = world.part_mut(end_id) {
        ep.flags |= 0x10;
        if copy_flip && (flags2 & 0x10) != 0 {
            ep.flags2 |= 0x10;
        }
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
    if replacement_type == 72 {
        super::ropes_levers::reset(world, end_id, 72);
    }
    world.sync_rope_state(owner_id);
    Some(end_id)
}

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
        16 => {
            // Bike Pump (`src/behavior/type16.c:reset_16`).
            let f = world.part(id).map(|p| p.frame.clamp(0, 2) as usize).unwrap_or(0);
            world.set_part_outline(id, f);
        }
        18 => {
            // Cannon (`src/behavior/type18.c:reset_18`).
            let (starts, _, _) = cannon_seqs(world);
            let orient = if let Some(p) = world.part(id) {
                starts
                    .iter()
                    .position(|&s| s == p.frame)
                    .or_else(|| starts.iter().position(|&s| s == p.saved_frame))
                    .unwrap_or(0)
            } else {
                return;
            };
            if let Some(p) = world.part_mut(id) {
                p.contact = CANNON_CONTACTS[orient];
            }
            world.set_part_outline(id, orient);
        }
        19 => {
            // Dynamite (`src/behavior/type19.c:reset_19`).
            if let Some(p) = world.part_mut(id) {
                let flipped = (p.flags2 & 0x10) != 0;
                p.contact = (if flipped { 52 } else { 1 }, 5);
            }
            world.set_part_outline(id, 0);
        }
        22 => {
            // Remote Control (`src/behavior/type22.c:reset_22`).
            let f = if let Some(p) = world.part_mut(id) {
                let fi = p.frame.clamp(0, 4) as usize;
                p.anchors[0] = (18, REMOTE_ANCHOR_Y[fi]);
                p.frame
            } else {
                return;
            };
            world.set_part_outline(id, usize::from(f != 0));
        }
        36 => {
            // Rocket (`src/behavior/type36.c:reset_36`).
            const CONTACTS_36: [(i32, i32); 3] = [(42, 80), (4, 42), (80, 42)];
            let (s_idle, _, _, _, _) = rocket_seqs(world);
            let orient = if let Some(p) = world.part_mut(id) {
                let o = (usize::from(p.saved_frame >= s_idle[1])
                    + usize::from(p.saved_frame >= s_idle[2]))
                .min(2);
                p.contact = CONTACTS_36[o];
                o
            } else {
                return;
            };
            world.set_part_outline(id, orient);
        }
        45 => {
            // Aladdin's Lamp (`src/behavior/type45.c:reset_45`).
            if let Some(p) = world.part_mut(id) {
                let flipped = (p.flags2 & 0x10) != 0;
                p.contact = (if flipped { 4 } else { 48 }, 3);
            }
            world.set_part_outline(id, 0);
        }
        55 => {
            // Remote Control Explosives (`src/behavior/type55.c:reset_55`).
            world.set_part_outline(id, 0);
        }
        62 => {
            // Coffee Pot (`src/behavior/type62.c:reset_62`).
            world.set_part_outline(id, 0);
        }
        70 => {
            // Missile (`src/behavior/type70.c:reset_70`).
            const CONTACTS_70: [(i32, i32); 3] = [(47, 92), (2, 47), (94, 47)];
            let (s_start, _, _, _) = missile_seqs(world);
            let orient = if let Some(p) = world.part_mut(id) {
                let o = (usize::from(p.saved_frame >= s_start[1])
                    + usize::from(p.saved_frame >= s_start[2]))
                .min(2);
                p.contact = CONTACTS_70[o];
                o
            } else {
                return;
            };
            world.set_part_outline(id, orient);
        }
        74 => {
            // Nitroglycerine (`src/behavior/type74.c:reset_74`).
            world.set_part_outline(id, 0);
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
        78 => {
            // Flint & Tinder (`src/behavior/type78.c:reset_78`).
            let f = world.part(id).map(|p| p.frame).unwrap_or(0);
            world.set_part_outline(id, usize::from(f != 0));
        }
        79 => {
            // Hot Air Balloon (`src/behavior/type79.c:reset_79`).
            if let Some(p) = world.part_mut(id) {
                p.contact = (17, 59);
                p.anchors[0] = (17, 82);
            }
            world.set_part_outline(id, 0);
        }
        80 => {
            // Fireworks (`src/behavior/type80.c:reset_80`).
            if let Some(p) = world.part_mut(id) {
                p.contact = (13, 75);
            }
            world.set_part_outline(id, 0);
        }
        109 => {
            world.set_part_outline(id, 0);
        }
        138 => {
            // Candle (`src/behavior/type138.c:reset_138`).
            if let Some(p) = world.part_mut(id) {
                p.contact = (12, 1);
            }
            world.set_part_outline(id, 0);
        }
        _ => {}
    }
}

/// Mover self-collision hook for Blimp (`109` — `src/behavior/type109.c:236-246`).
pub fn on_blimp_mover_collide(world: &mut SimWorld, blimp_id: PartId) {
    if let Some(p) = world.part_mut(blimp_id) {
        p.state = if (p.flags2 & 0x10) != 0 { 3 } else { 4 };
    }
}

pub fn detonate_dynamite(world: &mut SimWorld, id: PartId) {
    let pos = match world.part(id) {
        Some(p) if (p.flags2 & 0x2000) == 0 => p.pos,
        _ => return,
    };
    spawn_explosion(world, pos.0 - 15, pos.1 - 19);
    let end_f = (world.anim_start(19, -1) - 1).max(0);
    if let Some(p) = world.part_mut(id) {
        p.flags2 |= 0x2000;
        p.frame = end_f;
    }
}

pub fn activate_55(world: &mut SimWorld, id: PartId) {
    let pos = match world.part(id) {
        Some(p) if (p.flags2 & 0x2000) == 0 => p.pos,
        _ => return,
    };
    // `offsets_55 = {-20, 10}`, spawned at `y - offset`.
    spawn_explosion(world, pos.0, pos.1 + 20);
    spawn_explosion(world, pos.0, pos.1 - 10);
    let end_f = (world.anim_start(55, -1) - 1).max(0);
    if let Some(p) = world.part_mut(id) {
        p.flags2 |= 0x2000;
        p.frame = end_f;
    }
}

pub fn detonate_70(world: &mut SimWorld, id: PartId) {
    let (pos, saved_frame) = match world.part(id) {
        Some(p) => (p.pos, p.saved_frame),
        None => return,
    };
    let (s_start, _, _, s_end) = missile_seqs(world);
    let orient = (usize::from(saved_frame >= s_start[1]) + usize::from(saved_frame >= s_start[2])).min(2);
    for i in 0..4 {
        let idx = i * 3 + orient;
        spawn_explosion(world, pos.0 + MISSILE_OFF_X[idx], pos.1 + MISSILE_OFF_Y[idx]);
    }
    if let Some(p) = world.part_mut(id) {
        p.frame = s_end[orient];
    }
}

pub fn detonate_nitro(world: &mut SimWorld, id: PartId) {
    let pos = match world.part(id) {
        Some(p) if (p.flags2 & 0x2000) == 0 => p.pos,
        _ => return,
    };
    spawn_explosion(world, pos.0 - 36, pos.1 - 14);
    let fire_f = world.anim_start(74, 3);
    if let Some(p) = world.part_mut(id) {
        p.flags2 |= 0x2000;
        p.frame = fire_f;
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
        4 => {
            if world.part(mover_id).map(|p| p.part_type == 20).unwrap_or(false) {
                if let Some(tp) = world.part_mut(target_id) {
                    tp.state = 1;
                }
            }
            true
        }
        // Bike Pump (`16` — `src/behavior/type16.c:collide_16`): top hit pumps air (edge mirrored when flipped).
        16 => {
            let (flipped, vc) = match world.part(target_id) {
                Some(t) => ((t.flags2 & 0x10) != 0, t.vertices.len().max(1) as i32),
                None => return true,
            };
            let mut eff_edge = edge;
            if flipped {
                eff_edge = vc - eff_edge - 2;
                if eff_edge < 0 {
                    eff_edge += vc;
                }
            }
            if eff_edge == 0 || eff_edge == 2 {
                if let Some(tp) = world.part_mut(target_id) {
                    tp.state = 1;
                }
            }
            true
        }
        // Dynamite (`19` — `src/behavior/type19.c:collide_19`): phazer pulse detonates instantly.
        19 => {
            if world.part(mover_id).map(|p| p.part_type == 20).unwrap_or(false) {
                detonate_dynamite(world, target_id);
            }
            true
        }
        // Remote Control (`22` — `src/behavior/type22.c:collide_22`): ONLY `impact_angle == 0`.
        22 => {
            if impact_angle == 0 {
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
        // Remote Control Explosives (`55` — `src/behavior/type55.c:collide_55`): phazer pulse detonates.
        55 => {
            if world.part(mover_id).map(|p| p.part_type == 20).unwrap_or(false) {
                activate_55(world, target_id);
            }
            true
        }
        // Missile (`70` — `src/behavior/type70.c:collide_70`): armed frame detonates into 4 blasts.
        70 => {
            let (frame, saved_frame) = match world.part(target_id) {
                Some(t) => (t.frame, t.saved_frame),
                None => return true,
            };
            let (s_start, _, s_armed, _) = missile_seqs(world);
            let orient = (usize::from(saved_frame >= s_start[1])
                + usize::from(saved_frame >= s_start[2]))
            .min(2);
            if frame > s_armed[orient] {
                detonate_70(world, target_id);
            }
            true
        }
        // Nitroglycerine (`74` — `src/behavior/type74.c:collide_74`): explodes on any collision.
        74 => {
            detonate_nitro(world, target_id);
            true
        }
        // Flint & Tinder (`78` — `src/behavior/type78.c:collide_78`): edge 0 or 3 sparks fire.
        78 => {
            if edge == 0 || edge == 3 {
                if let Some(tp) = world.part_mut(target_id) {
                    tp.state = 1;
                }
            }
            true
        }
        // Hot Air Balloon (`79` — `src/behavior/type79.c:collide_79`): ONLY Phazer pulse (`20`).
        79 => {
            if world.part(mover_id).map(|p| p.part_type == 20).unwrap_or(false) {
                if let Some(tp) = world.part_mut(target_id) {
                    tp.state = 2;
                }
            }
            true
        }
        // Blimp (`109` — `src/behavior/type109.c:collide_109`): ONLY Phazer pulse (`20`) sets state = 2.
        109 => {
            if world.part(mover_id).map(|p| p.part_type == 20).unwrap_or(false) {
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
        // Remote Control (`22` — `src/behavior/type22.c:pull_22`).
        22 => {
            if (direction & 7) == 1 {
                return false;
            }
            let raw = direction & 0x8006;
            let dir_bits = raw & 0x7FFF;
            let (state, frame) = match world.part(target_id) {
                Some(p) => (p.state, p.frame),
                None => return false,
            };
            if dir_bits == 2 || (dir_bits == 4 && frame != 0) {
                return true;
            }
            if raw == 4 && state == 0 {
                if let Some(p) = world.part_mut(target_id) {
                    p.state = 1;
                }
            }
            false
        }
        // Match-on-a-Spring (`75` — `src/behavior/type75.c:pull_75`).
        75 => {
            if (direction & 7) == 1 {
                return false;
            }
            let raw = direction & 0x8018;
            let dir_bits = raw & 0x7FFF;
            let (state, flipped) = match world.part(target_id) {
                Some(p) => (p.state, (p.flags2 & 0x10) != 0),
                None => return false,
            };
            if !flipped {
                if dir_bits == 8 || (dir_bits == 16 && state != 0) {
                    return true;
                }
                if raw == 16 && state == 0 {
                    if let Some(p) = world.part_mut(target_id) {
                        p.state = 1;
                    }
                }
            } else {
                if dir_bits == 16 || (dir_bits == 8 && state != 0) {
                    return true;
                }
                if raw == 8 && state == 0 {
                    if let Some(p) = world.part_mut(target_id) {
                        p.state = 1;
                    }
                }
            }
            false
        }
        // Hot Air Balloon (`79` — `src/behavior/type79.c:pull_79`).
        79 => {
            if (direction & 7) == 1 {
                return false;
            }
            let puller_type = world.part(puller_id).map(|p| p.part_type).unwrap_or(0);
            let (tstate, tforce) = match world.part(target_id) {
                Some(p) => (p.state, p.force),
                None => return false,
            };
            if tstate != 0 {
                return true;
            }
            if matches!(puller_type, 3 | 139) {
                tforce > force
            } else {
                tforce.saturating_mul(2) > force
            }
        }
        _ => false,
    }
}

pub fn update(world: &mut SimWorld, id: PartId, ptype: u16) {
    match ptype {
        // Balloon (`4` — `src/behavior/type4.c:update_4`): pops within color sub-sequence & detaches rope into type `49`.
        4 => {
            let (state, frame, saved_frame, flags2) = match world.part(id) {
                Some(p) => (p.state, p.frame, p.saved_frame, p.flags2),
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
                detach_rope_end(world, id, 49, None, false);
            }
        }
        // Bike Pump (`16` — `src/behavior/type16.c:update_16`).
        16 => {
            let (state, frame, prev_frame, pos, size, def_size, flipped) = match world.part_mut(id) {
                Some(p) => {
                    p.flags2 |= 0x40;
                    (p.state, p.frame, p.prev_frame, p.pos, p.size, p.default_size, (p.flags2 & 0x10) != 0)
                }
                None => return,
            };
            let mut new_frame = frame;
            if state == 1 && frame != 2 {
                new_frame = frame + 1;
                if let Some(p) = world.part_mut(id) {
                    p.frame = new_frame;
                }
                let w = size.0.max(def_size.0);
                let mid_y = size.1.max(def_size.1) >> 1;
                let (x0, x1, base_push) = if flipped {
                    (pos.0 - 128, pos.0, -0x1400)
                } else {
                    (pos.0 + w, pos.0 + w + 128, 0x1400)
                };
                blow_air(world, id, x0, pos.1 + mid_y - 6, x1, pos.1 + mid_y + 10, base_push, 7, false);
                world.sound_queue.push(SoundEvent::PlaySfx(3021));
            }
            if new_frame != prev_frame {
                reset(world, id, 16);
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
                blow_air(world, id, x0, pos.1, x1, pos.1 + size.1.max(32), base_push, 8, false);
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
            let mut active = state;
            if active == 0 && span_b > 20 {
                active = 1;
                if let Some(p) = world.part_mut(id) {
                    p.state = 1;
                }
            }
            if active == 0 {
                return;
            }
            let (starts, fires, ends) = cannon_seqs(world);
            let orient = starts.iter().position(|&s| s == saved_frame).unwrap_or(0);
            if frame == ends[orient] {
                return;
            }
            let nf = frame + 1;
            if let Some(p) = world.part_mut(id) {
                p.frame = nf;
            }
            if nf == fires[orient] {
                let bx = pos.0 + CANNON_ORIGINS[orient].0;
                let by = pos.1 + CANNON_ORIGINS[orient].1;
                let ball = world.spawn_created_part(43, bx, by, Some(false));
                world.set_part_outline(ball, 0);
                let tv = physics::part_term_vel(world, 43);
                if let Some(bp) = world.part_mut(ball) {
                    bp.flags |= 0x10;
                    bp.prev_pos = (bx - CANNON_OFFSETS[orient].0, by + CANNON_OFFSETS[orient].1);
                    bp.old_pos = bp.prev_pos;
                    bp.vel = CANNON_VELS[orient];
                    physics::limit_velocity(tv, bp);
                    bp.sync_fixed_from_pos();
                }
                world.sound_queue.push(SoundEvent::PlaySfx(3018));
            }
        }
        // Dynamite (`19` — `src/behavior/type19.c:update_19`).
        19 => {
            let (state, span_b, frame) = match world.part(id) {
                Some(p) => (p.state, p.span_b[0], p.frame),
                None => return,
            };
            let mut active = state;
            if active == 0 && span_b > 20 {
                active = 1;
                if let Some(p) = world.part_mut(id) {
                    p.state = 1;
                }
            }
            if active != 0 {
                if world.frame_end(19, frame) == -1 {
                    detonate_dynamite(world, id);
                } else if let Some(p) = world.part_mut(id) {
                    p.frame += 1;
                }
            }
        }
        // Remote Control (`22` — `src/behavior/type22.c:update_22`).
        22 => {
            let (state, frame, linked) = match world.part(id) {
                Some(p) => (p.state, p.frame, p.links[1]),
                None => return,
            };
            if state != 0 {
                let nf = frame + 1;
                if world.frame_end(22, nf) == -1 {
                    if let Some(p) = world.part_mut(id) {
                        p.frame = (nf - 1).max(0);
                    }
                    if state != 2 {
                        if let Some(p) = world.part_mut(id) {
                            p.state = 2;
                        }
                        if let Some(exp_id) = linked {
                            if let Some(ep) = world.part_mut(exp_id) {
                                ep.state = 1;
                            }
                        }
                    }
                } else {
                    if let Some(p) = world.part_mut(id) {
                        p.frame = nf;
                    }
                    reset(world, id, 22);
                }
            }
        }
        // Remote Control Explosives (`55` — `src/behavior/type55.c:update_55`).
        55 => {
            let (state, frame) = match world.part(id) {
                Some(p) => (p.state, p.frame),
                None => return,
            };
            if state != 0 {
                let nf = frame + 1;
                if world.frame_end(55, nf) == -1 {
                    activate_55(world, id);
                } else if let Some(p) = world.part_mut(id) {
                    p.frame = nf;
                }
            }
        }
        // Explosion (`41` — `src/behavior/type41.c:update_41`).
        41 => {
            let (frame, pos, blast_snapshot) = match world.part_mut(id) {
                Some(p) => {
                    p.state = 1;
                    p.frame += 1;
                    (p.frame, p.pos, p.clone())
                }
                None => return,
            };
            if world.frame_end(41, frame) == -1 {
                if let Some(p) = world.part_mut(id) {
                    p.frame -= 1;
                    p.flags2 |= 0x2000;
                }
            }
            if frame == 1 {
                let (fx0, fy0, fw0, fh0) = world
                    .anim_frame_bounds(41, 0)
                    .unwrap_or((0, 0, 72, 66));
                let victims = world.find_in_box(
                    Some(id),
                    0x3000,
                    pos.0 + fx0 - 40 - 1,
                    pos.1 + fy0 - 24 - 1,
                    pos.0 + fx0 + fw0 + 20 + 1,
                    pos.1 + fy0 + fh0 + 8 + 1,
                );
                let (_, _, fw1, fh1) = world
                    .anim_frame_bounds(41, 1)
                    .unwrap_or((0, 0, 133, 121));
                if let Some(p) = world.part_mut(id) {
                    p.size = (fw1, fh1);
                }
                let blast_cx = pos.0 + (fw1 >> 1);
                let blast_cy = pos.1 + (fh1 >> 1);
                let wake_54 = world.anim_start(54, 8);
                for vid in victims {
                    let vpart = match world.part(vid) {
                        Some(v) => v.clone(),
                        None => continue,
                    };
                    if (vpart.flags & 0x4000) == 0 {
                        match vpart.part_type {
                            4 => {
                                if let Some(vp) = world.part_mut(vid) {
                                    vp.state = 1;
                                }
                            }
                            79 | 109 => {
                                if let Some(vp) = world.part_mut(vid) {
                                    vp.state = 2;
                                }
                            }
                            19 => detonate_dynamite(world, vid),
                            74 => detonate_nitro(world, vid),
                            _ => {
                                let spd = speed_for_mass_41(vpart.mass);
                                let ang = physics::part_angle(&blast_snapshot, &vpart);
                                let vx = ((spd as i64 * trig_x(ang as i32) as i64) >> 14) as i32;
                                let vy = ((spd as i64 * trig_y(ang as i32) as i64) >> 14) as i32;
                                if let Some(vp) = world.part_mut(vid) {
                                    vp.vel = (vx, vy);
                                    if vp.part_type == 54 && vp.frame < wake_54 {
                                        vp.frame = wake_54;
                                    }
                                }
                            }
                        }
                    } else {
                        match vpart.part_type {
                            15 => super::creatures::activate_15(world, vid),
                            6 => super::motors::activate_6(world, vid),
                            55 => activate_55(world, vid),
                            t if DESTRUCTIBLE_WALLS.contains(&t) => {
                                carve_wall_41(world, vid, blast_cx, blast_cy);
                            }
                            _ => {}
                        }
                    }
                }
                world.sound_queue.push(SoundEvent::PlaySfx(3018));
            }
        }
        // Rocket (`36` — `src/behavior/type36.c:update_36`).
        36 => {
            let (state, span_b, frame, saved_frame, timer) = match world.part(id) {
                Some(p) => (p.state, p.span_b[0], p.frame, p.saved_frame, p.timer),
                None => return,
            };
            let mut active = state;
            if active == 0 && span_b > 20 {
                active = 1;
                if let Some(p) = world.part_mut(id) {
                    p.state = 1;
                }
            }
            let (s_idle, s_ign, s_thrust, s_loop, s_end) = rocket_seqs(world);
            let orient = (usize::from(saved_frame >= s_idle[1])
                + usize::from(saved_frame >= s_idle[2]))
            .min(2);
            if active != 0 {
                let mut nf = if frame < s_ign[orient] {
                    s_ign[orient]
                } else {
                    frame + 1
                };
                if nf == s_end[orient] {
                    nf = s_loop[orient];
                }
                let tv = physics::part_term_vel(world, 36);
                if let Some(p) = world.part_mut(id) {
                    p.frame = nf;
                    if nf >= s_thrust[orient] {
                        match orient {
                            0 => {
                                p.contact_part = None;
                                p.vel.1 -= 0x400;
                            }
                            1 => p.vel.0 += 0x400,
                            _ => p.vel.0 -= 0x400,
                        }
                        physics::limit_velocity(tv, p);
                    }
                }
                if nf >= s_thrust[orient] {
                    let (l, r, t, b) = match orient {
                        0 => (34, 49, 60, 96),
                        1 => (-10, 23, 35, 50),
                        _ => (60, 96, 34, 49),
                    };
                    super::activate_nearby(world, id, l, r, t, b);
                }
            } else {
                let mut t = if timer <= 0 { 120 } else { timer };
                let mut nf = frame;
                if nf != s_idle[orient] {
                    nf += 1;
                    if nf == s_ign[orient] {
                        nf = s_idle[orient];
                    }
                }
                t -= 1;
                if t <= 0 {
                    nf += 1;
                    t = 40 + (world.rand_u16() as i32 % 200);
                }
                if let Some(p) = world.part_mut(id) {
                    p.frame = nf;
                    p.timer = t;
                }
            }
        }
        // Missile (`70` — `src/behavior/type70.c:update_70`).
        70 => {
            let (state, span_b, frame, saved_frame, contact_part, flags) = match world.part(id) {
                Some(p) => (p.state, p.span_b[0], p.frame, p.saved_frame, p.contact_part, p.flags),
                None => return,
            };
            let mut active = state;
            if active == 0 && span_b > 20 {
                active = 1;
                if let Some(p) = world.part_mut(id) {
                    p.state = 1;
                }
            }
            if active == 0 {
                return;
            }
            let (s_start, s_thrust, s_armed, s_end) = missile_seqs(world);
            let orient = (usize::from(saved_frame >= s_start[1])
                + usize::from(saved_frame >= s_start[2]))
            .min(2);
            if frame == s_end[orient] {
                if let Some(p) = world.part_mut(id) {
                    p.flags2 |= 0x2000;
                }
                return;
            }
            let mut nf = frame + 1;
            if nf == s_end[orient] {
                nf = s_armed[orient];
            }
            if let Some(p) = world.part_mut(id) {
                p.frame = nf;
            }
            if active > 1 {
                if let Some(p) = world.part_mut(id) {
                    p.state = active - 1;
                }
            } else if nf >= s_armed[orient] && contact_part.is_some() && (flags & 1) == 0 {
                detonate_70(world, id);
                nf = s_end[orient];
            }
            if nf >= s_thrust[orient] {
                let tv = physics::part_term_vel(world, 70);
                if let Some(p) = world.part_mut(id) {
                    match orient {
                        0 => {
                            p.contact_part = None;
                            p.vel.1 -= 0x400;
                        }
                        1 => p.vel.0 += 0x400,
                        _ => p.vel.0 -= 0x400,
                    }
                    physics::limit_velocity(tv, p);
                }
                let (l, r, t, b) = MISSILE_BOXES[orient];
                super::activate_nearby(world, id, l, r, t, b);
            }
        }
        // Aladdin's Lamp (`45` — `src/behavior/type45.c:update_45`).
        45 => {
            let (state, span_b, frame, flipped, timer) = match world.part(id) {
                Some(p) => (p.state, p.span_b[0], p.frame, (p.flags2 & 0x10) != 0, p.timer),
                None => return,
            };
            let mut active = state;
            if active == 0 && span_b > 20 {
                active = 1;
                if let Some(p) = world.part_mut(id) {
                    p.state = 1;
                }
            }
            let s2 = world.anim_start(45, 2);
            if active != 0 {
                let nf = if frame < s2 {
                    s2
                } else {
                    let cand = frame + 1;
                    if world.frame_end(45, cand) == -1 { s2 } else { cand }
                };
                if let Some(p) = world.part_mut(id) {
                    p.frame = nf;
                }
                let (l, r) = if flipped { (-5, 10) } else { (40, 55) };
                super::activate_nearby(world, id, l, r, -24, 5);
            } else {
                let mut t = if timer <= 0 { 120 } else { timer };
                let mut nf = frame;
                if nf != 0 {
                    nf += 1;
                    if nf == s2 {
                        nf = 0;
                    }
                } else {
                    t -= 1;
                    if t <= 0 {
                        nf = 1;
                        t = 40 + (world.rand_u16() as i32 % 200);
                    }
                }
                if let Some(p) = world.part_mut(id) {
                    p.frame = nf;
                    p.timer = t;
                }
            }
        }
        // Coffee Pot (`62` — `src/behavior/type62.c:update_62`).
        62 => {
            let (state, mut span_b, mut frame, pos, flipped) = match world.part(id) {
                Some(p) => (p.state, p.span_b[0], p.frame, p.pos, (p.flags2 & 0x10) != 0),
                None => return,
            };
            let s3 = world.anim_start(62, 3);
            let s4 = world.anim_start(62, 4);
            let s_end = world.anim_start(62, -1);
            if state != 0 {
                if span_b < 40 && frame < s4 {
                    span_b += 2;
                    frame += 1;
                    if frame == s4 {
                        frame = s3;
                    }
                } else {
                    span_b = 40;
                    if frame < s4 {
                        frame = s4 - 1;
                    }
                }
                if span_b == 40 {
                    frame += 1;
                    if frame == s_end {
                        frame = s4;
                    }
                }
                if let Some(p) = world.part_mut(id) {
                    p.span_b[0] = span_b;
                    p.frame = frame;
                    p.state = 0;
                }
            } else {
                if span_b > 0 {
                    span_b -= 1;
                }
                if span_b == 0 {
                    frame = 0;
                } else if frame < s4 {
                    frame += 1;
                    if frame == s4 {
                        frame = s3;
                    }
                } else {
                    frame += 1;
                    if frame == s_end {
                        frame = s4;
                    }
                }
                if let Some(p) = world.part_mut(id) {
                    p.span_b[0] = span_b;
                    p.frame = frame;
                }
            }
            if frame >= s4 {
                let (x0, x1) = if flipped {
                    if let Some(p) = world.part_mut(id) {
                        if p.vel.0 > -0x100 {
                            p.vel.0 -= 0x20;
                        }
                    }
                    (pos.0 + 30, pos.0 + 75)
                } else {
                    if let Some(p) = world.part_mut(id) {
                        if p.vel.0 < 0x100 {
                            p.vel.0 += 0x20;
                        }
                    }
                    (pos.0 - 45, pos.0)
                };
                let targets = world.find_in_box(Some(id), 0x3000, x0, pos.1 - 35, x1, pos.1);
                for tid in targets {
                    let (tflags, ttype, tmass) = match world.part(tid) {
                        Some(t) => (t.flags, t.part_type, t.mass),
                        None => continue,
                    };
                    if (tflags & 0x4000) == 0 {
                        let spd = if tmass < 151 { 0x600 } else { 0x400 };
                        let tv = physics::part_term_vel(world, ttype);
                        if let Some(tp) = world.part_mut(tid) {
                            if flipped {
                                if tp.vel.0 < 0x600 {
                                    tp.vel.0 += spd;
                                }
                            } else if tp.vel.0 > -0x600 {
                                tp.vel.0 -= spd;
                            }
                            if tp.vel.1 > -0x600 {
                                tp.vel.1 -= spd;
                            }
                            physics::limit_velocity(tv, tp);
                            if matches!(ttype, 45 | 78 | 138) {
                                tp.span_b[0] = 0;
                                tp.state = 0;
                                tp.frame = 0;
                            }
                        }
                    } else if ttype == 40 {
                        if let Some(tp) = world.part_mut(tid) {
                            tp.state = 1;
                            tp.span_b[0] = 20;
                        }
                    } else if ttype == 6 {
                        super::motors::activate_6(world, tid);
                    }
                }
            }
        }
        // Anti-Gravity Pad (`69` — `src/behavior/type69.c:update_69`).
        69 => {
            let (pos, def_w) = match world.part(id) {
                Some(p) => (p.pos, p.default_size.0),
                None => return,
            };
            let above = world.find_in_box(Some(id), 0x1000, pos.0, pos.1 - 400, pos.0 + 31, pos.1 + 1);
            let mut any_active = false;
            let p_mid = pos.0 + (def_w >> 1);
            let p_half = def_w >> 1;
            for aid in above {
                if let Some(ap) = world.part_mut(aid) {
                    let a_half = ap.default_size.0 >> 1;
                    let dist = (p_mid - (ap.pos.0 + a_half)).abs();
                    if dist <= p_half || dist <= a_half {
                        ap.flags3 |= 0x0800;
                        any_active = true;
                    }
                }
            }
            let nf = if any_active {
                let cur = world.part(id).map(|p| p.frame).unwrap_or(0) + 1;
                if world.frame_end(69, cur) == -1 { 1 } else { cur }
            } else {
                0
            };
            if let Some(p) = world.part_mut(id) {
                p.frame = nf;
            }
        }
        // Nitroglycerine (`74` — `src/behavior/type74.c:update_74`).
        74 => {
            let (has_contact, speed, hidden, frame) = match world.part(id) {
                Some(p) => (
                    p.contact_part.is_some(),
                    p.vel.0.abs() + p.vel.1.abs(),
                    (p.flags2 & 0x2000) != 0,
                    p.frame,
                ),
                None => return,
            };
            if has_contact && speed > 0x200 {
                detonate_nitro(world, id);
            }
            if !hidden && world.part(id).map(|p| (p.flags2 & 0x2000) == 0).unwrap_or(false) {
                let nf = frame + 1;
                let final_f = if world.frame_end(74, nf) != 0 { 1 } else { nf };
                if let Some(p) = world.part_mut(id) {
                    p.frame = final_f;
                }
            }
        }
        // Match-on-a-Spring (`75` — `src/behavior/type75.c:update_75`).
        75 => {
            let (state, frame, pos, flipped) = match world.part(id) {
                Some(p) => (p.state, p.frame, p.pos, (p.flags2 & 0x10) != 0),
                None => return,
            };
            if state == 0 {
                return;
            }
            let s_detach = world.anim_start(75, 3);
            let s_flame = world.anim_start(75, 2);
            let s_end = world.anim_start(75, -1);
            let mut nf = frame + 1;
            if let Some(p) = world.part_mut(id) {
                p.flags2 |= 0x40;
                p.frame = nf;
            }
            if nf < s_detach {
                reset(world, id, 75);
            }
            if nf == s_detach {
                let px = pos.0 + if flipped { -6 } else { 28 };
                detach_rope_end(world, id, 72, Some((px, pos.1)), true);
            }
            if nf == s_end {
                nf = s_flame;
                if let Some(p) = world.part_mut(id) {
                    p.frame = nf;
                }
            }
            if nf >= s_flame {
                let (l, r) = if flipped { (25, 40) } else { (-5, 10) };
                super::activate_nearby(world, id, l, r, -32, -2);
            }
        }
        // Flint & Tinder (`78` — `src/behavior/type78.c:update_78`).
        78 => {
            let (state, frame) = match world.part(id) {
                Some(p) => (p.state, p.frame),
                None => return,
            };
            if state == 0 {
                return;
            }
            let s_flame = world.anim_start(78, 7);
            let s_end = world.anim_start(78, -1);
            if let Some(p) = world.part_mut(id) {
                p.flags2 |= 0x40;
            }
            if frame == 0 {
                world.set_part_outline(id, 1);
            }
            let mut nf = frame + 1;
            if nf == s_end {
                nf = s_flame;
            }
            if let Some(p) = world.part_mut(id) {
                p.frame = nf;
            }
            if nf >= s_flame {
                super::activate_nearby(world, id, 16, 30, -12, 19);
            }
        }
        // Hot Air Balloon (`79` — `src/behavior/type79.c:update_79`).
        79 => {
            let (state, span_b, frame, pos) = match world.part(id) {
                Some(p) => (p.state, p.span_b[0], p.frame, p.pos),
                None => return,
            };
            let mut active = state;
            if active == 0 && span_b > 20 {
                active = 1;
                if let Some(p) = world.part_mut(id) {
                    p.state = 1;
                }
            }
            let s_pop = world.anim_start(79, 4);
            let s_fall = world.anim_start(79, 3);
            let s_end = world.anim_start(79, -1);
            if active == 2 {
                if let Some(p) = world.part_mut(id) {
                    p.vel.1 = (p.vel.1 + 0x400).min(0x2000);
                }
                let mut nf = frame;
                if nf < s_pop {
                    if let Some(p) = world.part_mut(id) {
                        p.vertices.clear();
                        p.frame = s_pop;
                    }
                    nf = s_pop;
                    detach_rope_end(world, id, 49, None, false);
                    world.sound_queue.push(SoundEvent::PlaySfx(3004));
                } else {
                    nf += 1;
                    if let Some(p) = world.part_mut(id) {
                        p.frame = nf;
                    }
                }
                if nf >= s_end {
                    if let Some(p) = world.part_mut(id) {
                        p.frame = s_fall;
                        if pos.1 > 400 {
                            p.flags2 |= 0x2000;
                        }
                    }
                }
            } else if active == 1 {
                let mut nf = frame + 1;
                if nf >= s_pop {
                    nf = 1;
                }
                if let Some(p) = world.part_mut(id) {
                    p.frame = nf;
                    if p.vel.1 > -0x800 {
                        p.vel.1 -= 0x200;
                    }
                }
                super::activate_nearby(world, id, 13, 21, 49, 62);
            }
        }
        // Fireworks (`80` — `src/behavior/type80.c:update_80`).
        80 => {
            let (state, span_b, frame, pos, size) = match world.part(id) {
                Some(p) => (p.state, p.span_b[0], p.frame, p.pos, p.size),
                None => return,
            };
            let (s_launch, s_loop, s_burst, s_end) = fireworks_seqs(world);
            let c = if frame < s_end[0] {
                0
            } else if frame < s_end[1] {
                1
            } else {
                2
            };
            let mut active = state;
            if active == 0 && span_b > 20 {
                active = 1;
                if let Some(p) = world.part_mut(id) {
                    p.state = 1;
                }
            }
            if active == 0 {
                return;
            }
            let mut nf = frame + 1;
            if nf == s_burst[c] {
                nf = s_loop[c];
            }
            if let Some(p) = world.part_mut(id) {
                p.frame = nf;
            }
            if nf >= s_burst[c] {
                let w = size.0.max(24);
                let h = size.1.max(64);
                let nearby = world.find_in_box(
                    Some(id),
                    0x3000,
                    pos.0 - 10,
                    pos.1 - 10,
                    pos.0 + w + 10,
                    pos.1 + h + 10,
                );
                for qid in nearby {
                    if world.part(qid).map(|q| q.part_type == 6).unwrap_or(false) {
                        super::motors::activate_6(world, qid);
                    }
                }
                if let Some(p) = world.part_mut(id) {
                    p.vel = (0, 0);
                    if nf == s_end[c] {
                        p.frame = (nf - 1).max(0);
                        p.flags2 |= 0x2000;
                    }
                }
            } else if nf >= s_launch[c] {
                let mut new_state = active;
                if let Some(p) = world.part_mut(id) {
                    p.contact_part = None;
                    p.vel.1 = (p.vel.1 - 0x800).max(-0x2000);
                    if p.pos.1 < 40 {
                        p.pos.1 = 39;
                        p.sync_fixed_from_pos();
                        new_state = 40;
                    }
                    new_state += 1;
                    p.state = new_state;
                    if new_state > 20 {
                        p.frame = s_burst[c];
                    }
                }
                super::activate_nearby(world, id, 5, 21, 56, 94);
            }
        }
        // Blimp (`109` — `src/behavior/type109.c:update_109`).
        109 => {
            let (state, mut frame, flipped, pos, size, def_size) = match world.part(id) {
                Some(p) => (p.state, p.frame, (p.flags2 & 0x10) != 0, p.pos, p.size, p.default_size),
                None => return,
            };
            let s_turn_l = world.anim_start(109, 3);
            let s_turn_r = world.anim_start(109, 4);
            let s_deflate = world.anim_start(109, 2);
            let s_burn = world.anim_start(109, 5);
            let s_burn_loop = world.anim_start(109, 6);
            let s_end = world.anim_start(109, -1);
            if frame < s_deflate {
                match state {
                    0 => {
                        if frame < s_turn_l {
                            frame += 1;
                            if frame == s_turn_l {
                                frame = 0;
                            }
                            if let Some(p) = world.part_mut(id) {
                                p.frame = frame;
                                if flipped {
                                    if p.vel.0 < 0x200 {
                                        p.vel.0 += 0x40;
                                    }
                                } else if p.vel.0 > -0x200 {
                                    p.vel.0 -= 0x40;
                                }
                            }
                        } else {
                            let mut turned = false;
                            if let Some(p) = world.part_mut(id) {
                                if (flipped && p.vel.0 > 0) || (!flipped && p.vel.0 < 0) {
                                    p.vel.0 = 0;
                                }
                                frame += 1;
                                if frame == s_turn_r || frame == s_deflate {
                                    p.frame = 0;
                                    p.flags2 ^= 0x10;
                                    turned = true;
                                } else {
                                    p.frame = frame;
                                }
                            }
                            if turned {
                                reset(world, id, 109);
                            }
                        }
                    }
                    1 => {
                        if let Some(p) = world.part_mut(id) {
                            p.frame = s_deflate;
                            p.vertices.clear();
                        }
                    }
                    2 => {
                        spawn_explosion(world, pos.0 - 10, pos.1 - 12);
                        if let Some(p) = world.part_mut(id) {
                            p.frame = s_burn;
                            p.vertices.clear();
                        }
                    }
                    3 => {
                        if let Some(p) = world.part_mut(id) {
                            p.frame = s_turn_r;
                            if p.vel.0 > 0 {
                                p.vel.0 = 0;
                            }
                            p.state = 0;
                        }
                    }
                    _ => {
                        if let Some(p) = world.part_mut(id) {
                            p.frame = s_turn_l;
                            if p.vel.0 < 0 {
                                p.vel.0 = 0;
                            }
                            p.state = 0;
                        }
                    }
                }
            } else {
                frame += 1;
                if frame == s_burn {
                    frame -= 1;
                } else if frame == s_end {
                    frame = s_burn_loop;
                }
                if let Some(p) = world.part_mut(id) {
                    p.vel.1 = (p.vel.1 + 0x200).min(0x1000);
                    p.frame = frame;
                    if p.pos.1 > 400 {
                        p.flags2 |= 0x2000;
                    }
                }
                if frame >= s_burn_loop {
                    super::activate_nearby(world, id, 0, size.0.max(def_size.0), 0, size.1.max(def_size.1));
                }
            }
        }
        // Candle (`138` — `src/behavior/type138.c:update_138`).
        138 => {
            let (state, span_b, frame) = match world.part(id) {
                Some(p) => (p.state, p.span_b[0], p.frame),
                None => return,
            };
            let mut active = state;
            if active == 0 && span_b > 20 {
                active = 1;
                if let Some(p) = world.part_mut(id) {
                    p.state = 1;
                }
            }
            if active != 0 {
                let s2 = world.anim_start(138, 2);
                let nf = if frame < s2 {
                    s2
                } else {
                    let cand = frame + 1;
                    if world.frame_end(138, cand) == -1 { s2 } else { cand }
                };
                if let Some(p) = world.part_mut(id) {
                    p.frame = nf;
                }
                super::activate_nearby(world, id, 6, 17, -16, 4);
            }
        }
        _ => {}
    }
}

/// Ported from `src/behavior/type41.c:speed_for_mass_41`.
fn speed_for_mass_41(mass: i32) -> i32 {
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
        0xE00
    } else if mass < 201 {
        0xC00
    } else if mass < 1801 {
        0xA00
    } else {
        0x800
    }
}

/// Carve or split a destructible wall around an explosion center (`src/behavior/type41.c:helper_570a`).
fn carve_wall_41(world: &mut SimWorld, wall_id: PartId, blast_cx: i32, blast_cy: i32) {
    let wpart = match world.part(wall_id) {
        Some(w) if (w.flags2 & 0x2000) == 0 => w.clone(),
        _ => return,
    };
    let (wx, wy) = wpart.pos;
    let (ww, wh) = (wpart.size.0.max(wpart.default_size.0), wpart.size.1.max(wpart.default_size.1));

    if ww > wh {
        let cut_l = ((blast_cx - 64) & !15) + 8;
        let cut_r = ((blast_cx + 24) & !15) + 8;
        if wx < cut_l && wx + ww > cut_r {
            // Split into left (original) and right (new) segments.
            let right_w = (wx + ww) - cut_r;
            let rid = world.spawn_created_part(wpart.part_type, cut_r, wy, Some(true));
            if let Some(rp) = world.part_mut(rid) {
                rp.flags = wpart.flags | 0x10;
                rp.flags2 = wpart.flags2;
                rp.flags3 = wpart.flags3;
                rp.frame = wpart.frame;
                rp.saved_frame = wpart.saved_frame;
                rp.saved_flags2 = wpart.saved_flags2;
                rp.size = (right_w, wh);
                rp.default_size = (right_w, wh);
                rp.extent = (right_w, wh);
                rp.sync_fixed_from_pos();
                rp.set_rect_vertices();
            }
            let left_w = cut_l - wx;
            if let Some(lp) = world.part_mut(wall_id) {
                lp.size = (left_w, wh);
                lp.default_size = (left_w, wh);
                lp.extent = (left_w, wh);
                lp.set_rect_vertices();
            }
        } else if wx < cut_l && wx + ww > cut_l {
            let new_w = cut_l - wx;
            if let Some(lp) = world.part_mut(wall_id) {
                lp.size = (new_w, wh);
                lp.default_size = (new_w, wh);
                lp.extent = (new_w, wh);
                lp.set_rect_vertices();
            }
        } else if wx >= cut_l && wx + ww > cut_r {
            if wx < cut_r {
                let new_w = (wx + ww) - cut_r;
                if let Some(rp) = world.part_mut(wall_id) {
                    rp.pos = (cut_r, wy);
                    rp.prev_pos = (cut_r, wy);
                    rp.old_pos = (cut_r, wy);
                    rp.saved_pos = (cut_r, wy);
                    rp.size = (new_w, wh);
                    rp.default_size = (new_w, wh);
                    rp.extent = (new_w, wh);
                    rp.sync_fixed_from_pos();
                    rp.set_rect_vertices();
                }
            }
        } else if wx < cut_r && wx + ww > cut_l {
            if let Some(p) = world.part_mut(wall_id) {
                p.flags2 |= 0x2000;
            }
        }
    } else {
        let cut_t = ((blast_cy - 64) & !15) + 8;
        let cut_b = ((blast_cy + 8) & !15) + 8;
        if wy < cut_t && wy + wh > cut_b {
            // Split into top (original) and bottom (new) segments.
            let bot_h = (wy + wh) - cut_b;
            let bid = world.spawn_created_part(wpart.part_type, wx, cut_b, Some(true));
            if let Some(bp) = world.part_mut(bid) {
                bp.flags = wpart.flags | 0x10;
                bp.flags2 = wpart.flags2;
                bp.flags3 = wpart.flags3;
                bp.frame = wpart.frame;
                bp.saved_frame = wpart.saved_frame;
                bp.saved_flags2 = wpart.saved_flags2;
                bp.size = (ww, bot_h);
                bp.default_size = (ww, bot_h);
                bp.extent = (ww, bot_h);
                bp.sync_fixed_from_pos();
                bp.set_rect_vertices();
            }
            let top_h = cut_t - wy;
            if let Some(tp) = world.part_mut(wall_id) {
                tp.size = (ww, top_h);
                tp.default_size = (ww, top_h);
                tp.extent = (ww, top_h);
                tp.set_rect_vertices();
            }
        } else if wy < cut_t && wy + wh > cut_t {
            let new_h = cut_t - wy;
            if let Some(tp) = world.part_mut(wall_id) {
                tp.size = (ww, new_h);
                tp.default_size = (ww, new_h);
                tp.extent = (ww, new_h);
                tp.set_rect_vertices();
            }
        } else if wy >= cut_t && wy + wh > cut_b {
            if wy < cut_b {
                let new_h = (wy + wh) - cut_b;
                if let Some(bp) = world.part_mut(wall_id) {
                    bp.pos = (wx, cut_b);
                    bp.prev_pos = (wx, cut_b);
                    bp.old_pos = (wx, cut_b);
                    bp.saved_pos = (wx, cut_b);
                    bp.size = (ww, new_h);
                    bp.default_size = (ww, new_h);
                    bp.extent = (ww, new_h);
                    bp.sync_fixed_from_pos();
                    bp.set_rect_vertices();
                }
            }
        } else if wy < cut_b && wy + wh > cut_t {
            if let Some(p) = world.part_mut(wall_id) {
                p.flags2 |= 0x2000;
            }
        }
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
    distance_falloff: bool,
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
        if (tflags & 0x4000) == 0 {
            let falloff = if distance_falloff {
                let sep_x = if base_push > 0 {
                    (tpos.0 - (sx + sw)).max(0)
                } else {
                    (sx - (tpos.0 + twidth)).max(0)
                };
                (256 - sep_x).max(0)
            } else {
                256
            };
            let push = ((base_push as i64 * falloff as i64) >> shift) / tmass as i64;
            let tv = physics::part_term_vel(world, ttype);
            if let Some(tp) = world.part_mut(tid) {
                tp.vel.0 = tp.vel.0.saturating_add(push as i32);
                physics::limit_velocity(tv, tp);
                // Air extinguishes open flames (`45`, `78`, `138`).
                if matches!(ttype, 45 | 78 | 138) {
                    tp.state = 0;
                    tp.span_b[0] = 0;
                    tp.frame = 0;
                }
            }
        } else if ttype == 40 {
            if let Some(tp) = world.part_mut(tid) {
                tp.state = 1;
                tp.span_b[0] = 20;
            }
        }
    }
}
