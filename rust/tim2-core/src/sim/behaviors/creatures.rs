use super::super::part::PartId;
use super::super::world::SimWorld;
use crate::gfx::framebuffer::SoundEvent;

pub fn reset(world: &mut SimWorld, id: PartId, ptype: u16) {
    match ptype {
        // Curie Cat (`12`), Newton Mouse (`42`), Mel Schlemming (`54`).
        12 | 42 | 54 => {
            if let Some(p) = world.part_mut(id) {
                p.span_b[0] = 0;
            }
        }
        // Fish Tank (`15`).
        15 => {
            if let Some(p) = world.part_mut(id) {
                p.frame = 0;
            }
        }
        _ => {}
    }
}

/// Break Fish Tank (`15`) — attracts Curie Cat from farther away!
pub fn activate_15(world: &mut SimWorld, tank_id: PartId) {
    let f = 1.min(world.anim_count(15).saturating_sub(1) as i32);
    if let Some(p) = world.part_mut(tank_id) {
        if p.state == 0 {
            p.state = 1;
            p.frame = f;
            world.sound_queue.push(SoundEvent::PlaySfx(3063));
        }
    }
}

pub fn on_collide(
    world: &mut SimWorld,
    mover_id: PartId,
    target_id: PartId,
    target_type: u16,
    edge: i32,
    _impact_angle: i32,
) -> bool {
    let mtype = world.part(mover_id).map(|p| p.part_type).unwrap_or(0);
    match target_type {
        // Curie Cat (`12`): turns around when bumped; eats Mouse (`42`).
        12 => {
            if mtype == 42 {
                if let Some(mp) = world.part_mut(mover_id) {
                    mp.flags2 |= 0x2000;
                }
            } else if edge == 2 || edge == 6 {
                if let Some(tp) = world.part_mut(target_id) {
                    tp.flags2 ^= 0x10;
                }
            }
            true
        }
        // Fish Tank (`15`): breaks when hit by falling objects!
        15 => {
            if world.part(mover_id).map(|p| p.vel.1.abs() > 100 || p.vel.0.abs() > 100).unwrap_or(false) {
                activate_15(world, target_id);
            }
            true
        }
        // Boris the Bat (`32`): hangs until bumped, then flies around!
        32 => {
            if let Some(tp) = world.part_mut(target_id) {
                if tp.state == 0 {
                    tp.state = 1;
                    tp.vel = (0x600, -0x400);
                }
            }
            true
        }
        // Cupid (`33`): bump makes him fly; arrow pops balloons (`4`).
        33 => {
            if mtype == 4 {
                if let Some(mp) = world.part_mut(mover_id) {
                    mp.state = 1;
                }
            } else if let Some(tp) = world.part_mut(target_id) {
                if tp.state == 0 {
                    tp.state = 1;
                    tp.vel = (0x500, -0x300);
                }
            }
            true
        }
        // Newton Mouse (`42`): turns around when bumped; enters Mouse Hole (`66`).
        42 => {
            if edge == 2 || edge == 6 {
                if let Some(tp) = world.part_mut(target_id) {
                    tp.flags2 ^= 0x10;
                }
            }
            true
        }
        // Mel Schlemming (`54`): wakes up / turns around on bump.
        54 => {
            if let Some(tp) = world.part_mut(target_id) {
                if tp.state == 0 {
                    tp.state = 1;
                } else if edge == 2 || edge == 6 {
                    tp.flags2 ^= 0x10;
                }
            }
            true
        }
        // Mel's House (`58`): Mel enters and disappears!
        58 => {
            if mtype == 54 {
                if let Some(mp) = world.part_mut(mover_id) {
                    mp.flags2 |= 0x2000;
                }
                if let Some(tp) = world.part_mut(target_id) {
                    tp.state = 1;
                }
                return false;
            }
            true
        }
        // Mouse Hole (`66`): Mouse enters and hides!
        66 => {
            if mtype == 42 {
                if let Some(mp) = world.part_mut(mover_id) {
                    mp.flags2 |= 0x2000;
                }
                if let Some(tp) = world.part_mut(target_id) {
                    tp.state = 1;
                }
                return false;
            }
            true
        }
        // Alligator (`61`): eats Mouse (`42`) / Mel (`54`); flips other things upward!
        61 => {
            if matches!(mtype, 42 | 54) {
                if let Some(mp) = world.part_mut(mover_id) {
                    mp.flags2 |= 0x2000;
                }
                if let Some(tp) = world.part_mut(target_id) {
                    tp.state = 1;
                }
                world.sound_queue.push(SoundEvent::PlaySfx(3063));
                return false;
            } else if edge == 0 {
                if let Some(mp) = world.part_mut(mover_id) {
                    mp.vel.1 = -0x1800;
                }
                return false;
            }
            true
        }
        // Leprechaun (`65`): nudge makes him dance a jig!
        65 => {
            if let Some(tp) = world.part_mut(target_id) {
                tp.state = 1;
            }
            true
        }
        _ => true,
    }
}

pub fn update(world: &mut SimWorld, id: PartId, ptype: u16) {
    match ptype {
        // Curie Cat (`12`): chases Mouse (`42`), Fish Tank (`15`), open Can (`67`).
        12 => {
            let (pos, flipped, state) = match world.part(id) {
                Some(p) => (p.pos, (p.flags2 & 0x10) != 0, p.state),
                None => return,
            };
            // Check if trapped inside a Laundry Basket (`11`).
            if is_trapped_in_basket(world, id, pos) {
                if let Some(p) = world.part_mut(id) {
                    p.vel.0 = 0;
                    p.state = 0;
                }
                return;
            }
            let vision = world.find_in_box(Some(id), 0x3000, pos.0 - 200, pos.1 - 40, pos.0 + 230, pos.1 + 50);
            let mut target_dx: Option<i32> = None;
            for vid in vision {
                if let Some(v) = world.part(vid) {
                    if v.part_type == 42 || v.part_type == 15 || (v.part_type == 67 && v.state != 0) {
                        target_dx = Some(v.pos.0 - pos.0);
                        break;
                    }
                }
            }
            if let Some(dx) = target_dx {
                if let Some(p) = world.part_mut(id) {
                    p.state = 1;
                    let dir = if dx >= 0 { 1 } else { -1 };
                    p.flags2 = if dir < 0 { p.flags2 | 0x10 } else { p.flags2 & !0x10 };
                    p.vel.0 = dir * 0x500;
                }
            } else if state == 1 {
                if let Some(p) = world.part_mut(id) {
                    p.vel.0 = if flipped { -0x400 } else { 0x400 };
                }
            }
            let count = world.anim_count(12).max(1) as i32;
            if let Some(p) = world.part_mut(id) {
                if p.state != 0 {
                    p.frame = (p.frame + 1) % count;
                }
            }
        }
        // Newton Mouse (`42`): chases Cheese (`52`), flees Cat (`12`), heads for Mouse Hole (`66`).
        42 => {
            let (pos, flipped) = match world.part(id) {
                Some(p) => (p.pos, (p.flags2 & 0x10) != 0),
                None => return,
            };
            if is_trapped_in_basket(world, id, pos) {
                if let Some(p) = world.part_mut(id) {
                    p.vel.0 = 0;
                    p.state = 0;
                }
                return;
            }
            let vision = world.find_in_box(Some(id), 0x3000, pos.0 - 200, pos.1 - 36, pos.0 + 220, pos.1 + 48);
            let mut desired_dir: Option<i32> = None;
            for vid in vision {
                if let Some(v) = world.part(vid) {
                    if v.part_type == 12 {
                        desired_dir = Some(if v.pos.0 >= pos.0 { -1 } else { 1 });
                        break;
                    } else if matches!(v.part_type, 52 | 66) {
                        desired_dir = Some(if v.pos.0 >= pos.0 { 1 } else { -1 });
                    }
                }
            }
            if let Some(dir) = desired_dir {
                if let Some(p) = world.part_mut(id) {
                    p.state = 1;
                    p.flags2 = if dir < 0 { p.flags2 | 0x10 } else { p.flags2 & !0x10 };
                    p.vel.0 = dir * 0x580;
                }
            } else if world.part(id).map(|p| p.state != 0).unwrap_or(false) {
                if let Some(p) = world.part_mut(id) {
                    p.vel.0 = if flipped { -0x400 } else { 0x400 };
                }
            }
            let count = world.anim_count(42).max(1) as i32;
            if let Some(p) = world.part_mut(id) {
                if p.state != 0 {
                    p.frame = (p.frame + 1) % count;
                }
            }
        }
        // Mel Schlemming (`54`): walks forward, turns at walls, heads home to Mel's House (`58`).
        54 => {
            let (pos, flipped, state) = match world.part(id) {
                Some(p) => (p.pos, (p.flags2 & 0x10) != 0, p.state),
                None => return,
            };
            if is_trapped_in_basket(world, id, pos) {
                if let Some(p) = world.part_mut(id) {
                    p.vel.0 = 0;
                    p.state = 0;
                }
                return;
            }
            if state != 0 {
                let houses = world.find_in_box(Some(id), 0x2000, pos.0 - 200, pos.1 - 36, pos.0 + 230, pos.1 + 48);
                let mut dir = if flipped { -1 } else { 1 };
                for hid in houses {
                    if let Some(h) = world.part(hid) {
                        if h.part_type == 58 {
                            dir = if h.pos.0 >= pos.0 { 1 } else { -1 };
                            break;
                        }
                    }
                }
                let count = world.anim_count(54).max(1) as i32;
                if let Some(p) = world.part_mut(id) {
                    p.flags2 = if dir < 0 { p.flags2 | 0x10 } else { p.flags2 & !0x10 };
                    p.vel.0 = dir * if state >= 2 { 0x700 } else { 0x400 };
                    p.frame = (p.frame + 1) % count;
                }
            }
        }
        // Boris the Bat (`32`) & Cupid (`33`): fly around after bump.
        32 | 33 => {
            let (state, pos) = match world.part(id) {
                Some(p) => (p.state, p.pos),
                None => return,
            };
            if state != 0 {
                let count = world.anim_count(ptype).max(1) as i32;
                let wobble = ((world.run_frames as i32) / 6) % 2;
                if let Some(p) = world.part_mut(id) {
                    p.frame = (p.frame + 1) % count;
                    p.vel.1 = if wobble == 0 { -0x280 } else { 0x280 };
                    if pos.0 < 20 { p.vel.0 = 0x500; }
                    if pos.0 > 480 { p.vel.0 = -0x500; }
                }
            }
        }
        // Leprechaun (`65`): dances when nudged.
        65 => {
            let count = world.anim_count(65).max(1) as i32;
            if let Some(p) = world.part_mut(id) {
                if p.state != 0 {
                    p.frame = (p.frame + 1) % count;
                }
            }
        }
        // Fish Tank (`15`), Alligator (`61`), Mel's House (`58`), Mouse Hole (`66`).
        15 | 58 | 61 | 66 => {
            let count = world.anim_count(ptype).max(1) as i32;
            if let Some(p) = world.part_mut(id) {
                if p.state != 0 && count > 1 {
                    p.frame = (p.frame + 1) % count;
                }
            }
        }
        _ => {}
    }
}

fn is_trapped_in_basket(world: &SimWorld, self_id: PartId, pos: (i32, i32)) -> bool {
    let baskets = world.find_in_box(Some(self_id), 0x1000, pos.0 - 8, pos.1 - 8, pos.0 + 32, pos.1 + 32);
    baskets.iter().any(|&bid| world.part(bid).map(|b| b.part_type == 11).unwrap_or(false))
}
