use super::super::part::PartId;
use super::super::world::SimWorld;
use crate::gfx::framebuffer::SoundEvent;

pub fn reset(world: &mut SimWorld, id: PartId, ptype: u16) {
    match ptype {
        // Tipsy Trailer (`3`) & Teeter-Totter (`139`).
        3 | 139 => {
            if let Some(p) = world.part_mut(id) {
                let f = p.frame.clamp(0, 2);
                match f {
                    0 => {
                        p.anchors[0] = (10, 12);
                        p.anchors[1] = (72, 34);
                    }
                    1 => {
                        p.anchors[0] = (10, 22);
                        p.anchors[1] = (72, 22);
                    }
                    _ => {
                        p.anchors[0] = (10, 34);
                        p.anchors[1] = (72, 12);
                    }
                }
            }
        }
        // Laundry Basket (`11` — `src/behavior/type11.c:reset_11`).
        11 => {
            if let Some(p) = world.part_mut(id) {
                p.anchors[0] = (31, 2);
            }
        }
        // Bucket (`17` — `src/behavior/type17.c:reset_17`).
        17 => {
            if let Some(p) = world.part_mut(id) {
                p.anchors[0] = (18, 1);
            }
        }
        // Leaky Bucket (`108`).
        108 => {
            if let Some(p) = world.part_mut(id) {
                p.anchors[0] = (18, 1);
            }
        }
        // Boat Cleat (`23`).
        23 => {
            if let Some(p) = world.part_mut(id) {
                p.anchors[0] = (8, 8);
            }
        }
        // Peg (`72`).
        72 => {
            if let Some(p) = world.part_mut(id) {
                p.anchors[0] = (8, 8);
            }
        }
        // Hedge Trimmers (`37`) / Tin Snips (`77`).
        37 | 77 => {
            if let Some(p) = world.part_mut(id) {
                p.frame = 0;
            }
        }
        _ => {}
    }
}

pub fn on_collide(
    world: &mut SimWorld,
    mover_id: PartId,
    target_id: PartId,
    target_type: u16,
    _edge: i32,
    _impact_angle: i32,
) -> bool {
    match target_type {
        // Teeter-Totter (`3`, `139`): heavy hit on high end tilts and catapults low end!
        3 | 139 => {
            let (mpos, mvel) = match world.part(mover_id) {
                Some(m) => (m.pos, m.vel),
                None => return true,
            };
            let (tpos, tsize, cur_frame) = match world.part(target_id) {
                Some(t) => (t.pos, t.size, t.frame),
                None => return true,
            };
            let rel_x = mpos.0 - tpos.0;
            let w = tsize.0.max(80);
            if mvel.1 > 80 {
                let desired = if rel_x < w / 3 {
                    -1
                } else if rel_x > (w * 2) / 3 {
                    1
                } else {
                    0
                };
                if desired != 0 {
                    let old_frame = cur_frame;
                    let new_frame = (cur_frame + desired).clamp(0, 2);
                    if new_frame != old_frame {
                        if let Some(t) = world.part_mut(target_id) {
                            t.frame = new_frame;
                            t.state = desired;
                        }
                        reset(world, target_id, target_type);
                        // Catapult objects resting on the opposite end upward!
                        let cat_x0 = if desired < 0 { tpos.0 + w / 2 } else { tpos.0 - 8 };
                        let cat_x1 = if desired < 0 { tpos.0 + w + 8 } else { tpos.0 + w / 2 };
                        let victims = world.find_in_box(
                            Some(mover_id),
                            0x1000,
                            cat_x0,
                            tpos.1 - 36,
                            cat_x1,
                            tpos.1 + tsize.1 + 8,
                        );
                        let launch = (-mvel.1.abs() * 3 / 2).clamp(-0x2600, -0x1200);
                        for vid in victims {
                            if vid == target_id {
                                continue;
                            }
                            if let Some(vp) = world.part_mut(vid) {
                                vp.vel.1 = launch;
                                vp.vel.0 += if desired < 0 { 0x300 } else { -0x300 };
                            }
                        }
                        world.sound_queue.push(SoundEvent::PlaySfx(3063));
                    }
                }
            }
            true
        }
        // Hedge Trimmers (`37`) / Tin Snips (`77`): handle bump closes blades & pops balloons at tips.
        37 | 77 => {
            let mtype = world.part(mover_id).map(|p| p.part_type).unwrap_or(0);
            if matches!(mtype, 4 | 109) {
                if let Some(mp) = world.part_mut(mover_id) {
                    mp.state = 1;
                }
                return true;
            }
            if let Some(tp) = world.part_mut(target_id) {
                if tp.state == 0 {
                    tp.state = 1;
                }
            }
            true
        }
        _ => true,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn on_pull(
    world: &mut SimWorld,
    _puller_id: PartId,
    target_id: PartId,
    target_type: u16,
    slot: i32,
    direction: i32,
    _mass: i32,
    force: i32,
) {
    match target_type {
        // Teeter-Totter (`3`, `139`): pulling rope on left/right anchor tilts the board.
        3 | 139 => {
            if let Some(t) = world.part_mut(target_id) {
                let step = if (direction & 4) != 0 {
                    if slot == 0 {
                        if t.frame > 0 { -1 } else { 0 }
                    } else if t.frame < 2 { 1 } else { 0 }
                } else if slot == 0 {
                    if t.frame < 2 { 1 } else { 0 }
                } else if t.frame > 0 { -1 } else { 0 };
                if step != 0 {
                    t.frame = (t.frame + step).clamp(0, 2);
                    t.state = step;
                    t.force = force;
                }
            }
            reset(world, target_id, target_type);
        }
        // Laundry Basket (`11`) / Bucket (`17`) / Leaky Bucket (`108`): lift upward when pulled by heavier object.
        11 | 17 | 108 => {
            if (direction & 2) != 0 {
                if let Some(t) = world.part_mut(target_id) {
                    if force > t.force {
                        t.vel.1 -= 0x200;
                        t.state += 1;
                    }
                }
            }
        }
        _ => {}
    }
}

pub fn update(world: &mut SimWorld, id: PartId, ptype: u16) {
    match ptype {
        // Hedge Trimmers (`37`) / Tin Snips (`77`): close blades & cut overlapping ropes (`10`; `77` also cuts `76`).
        37 | 77 => {
            let (state, frame, pos, size) = match world.part(id) {
                Some(p) => (p.state, p.frame, p.pos, p.size),
                None => return,
            };
            let count = world.anim_count(ptype).max(2) as i32;
            if state != 0 && frame < count - 1 {
                if let Some(p) = world.part_mut(id) {
                    p.frame += 1;
                }
                // Check for ropes passing through the blade area and cut them!
                let bx0 = pos.0 - 10;
                let by0 = pos.1 - 10;
                let bx1 = pos.0 + size.0.max(40) + 10;
                let by1 = pos.1 + size.1.max(24) + 10;
                let cut_types: &[u16] = if ptype == 77 { &[10, 76] } else { &[10] };
                let ropes_to_cut: Vec<PartId> = world
                    .static_ids
                    .iter()
                    .copied()
                    .filter(|&rid| {
                        let Some(rp) = world.part(rid) else { return false };
                        if !cut_types.contains(&rp.part_type) || (rp.flags2 & 0x2000) != 0 {
                            return false;
                        }
                        if let Some(r) = &rp.ropes[0] {
                            let mx = (r.ends[0].0 + r.ends[1].0) / 2;
                            let my = (r.ends[0].1 + r.ends[1].1) / 2;
                            let seg_hit = (r.ends[0].0 >= bx0 && r.ends[0].0 <= bx1 && r.ends[0].1 >= by0 && r.ends[0].1 <= by1)
                                || (r.ends[1].0 >= bx0 && r.ends[1].0 <= bx1 && r.ends[1].1 >= by0 && r.ends[1].1 <= by1)
                                || (mx >= bx0 && mx <= bx1 && my >= by0 && my <= by1);
                            seg_hit
                        } else {
                            false
                        }
                    })
                    .collect();
                for rid in ropes_to_cut {
                    if let Some(rp) = world.part_mut(rid) {
                        rp.flags2 |= 0x2000;
                        rp.ropes[0] = None;
                    }
                    // Clear references from endpoints.
                    for p in &mut world.parts {
                        for r in p.ropes.iter_mut() {
                            if r.as_ref().map(|x| x.owner == rid).unwrap_or(false) {
                                *r = None;
                            }
                        }
                    }
                    world.sound_queue.push(SoundEvent::PlaySfx(3063));
                }
            }
        }
        // Leaky Bucket (`108`): slowly drains water, reducing its mass.
        108 => {
            if let Some(p) = world.part_mut(id) {
                p.span_a[0] += 1;
                if p.span_a[0] >= 12 && p.mass > 40 {
                    p.span_a[0] = 0;
                    p.mass = (p.mass - 8).max(40);
                }
            }
        }
        _ => {}
    }
}
