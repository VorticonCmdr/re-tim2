use super::part::PartId;
use super::part_defs::mapped_type;
use super::trig::rotate_vector;
use super::world::SimWorld;
use crate::gfx::framebuffer::SoundEvent;

/// Ported from `src/motion.asm:_environment_forces`.
pub fn environment_forces(raw_gravity: i32, raw_air: i32) -> (i32, i32) {
    let mut g = raw_gravity;
    if g < 0x8C {
        g = (g >> 2) + 1;
    } else if g > 0x116 {
        g <<= 1;
    }
    let mut air = raw_air;
    if air < 0x46 {
        air >>= 1;
    } else {
        air <<= 4;
    }
    (g, air)
}

/// Ported from `src/motion.asm:_relative_acceleration`.
pub fn relative_acceleration(density: i32, air: i32, g: i32) -> i32 {
    if density == air {
        return 0;
    }
    if density > air {
        if density == 0 {
            return g;
        }
        g - ((g as i64 * air as i64) / density as i64) as i32
    } else {
        if air == 0 {
            return -g;
        }
        ((g as i64 * density as i64) / air as i64) as i32 - g
    }
}

/// Ported from `src/motion.asm:_update_part_forces`.
pub fn update_part_forces(world: &mut SimWorld) {
    let (g, air) = environment_forces(world.gravity, world.air_density);
    for ty in 0..world.part_types.len() {
        let density = world.part_types[ty].density;
        let acc = relative_acceleration(density, air, g);
        world.part_types[ty].acceleration = acc;
        if ty == 0x14 || ty == 0x2B {
            world.part_types[ty].terminal_velocity = 0x3000;
            if ty == 0x14 {
                world.part_types[ty].acceleration = 0;
            }
        } else {
            if matches!(ty, 0x3F | 0x4F | 0x6D | 0x20 | 0x21) {
                world.part_types[ty].acceleration = 0;
            }
            world.part_types[ty].terminal_velocity = (0x2600 - g).max(0x200);
        }
    }
}

/// Advance the entire machine by one fixed simulation tick (`src/motion.asm:_step_machine`).
pub fn step_machine(world: &mut SimWorld) {
    let dyn_ids = world.dynamic_ids.clone();
    let static_ids = world.static_ids.clone();

    // 1. Update dynamic part gravity/acceleration and integrate position.
    for id in &dyn_ids {
        let (ptype, flags2, flags3, mat_acc) = match world.part(*id) {
            Some(p) => (
                p.part_type,
                p.flags2,
                p.flags3,
                p.material.map(|m| m.acceleration),
            ),
            None => continue,
        };
        if (flags2 & 0x2000) != 0 || (flags3 & 0x4000) != 0 {
            continue;
        }
        let mt = mapped_type(ptype);
        let td_acc = world.part_types[mt].acceleration;
        let td_term = world.part_types[mt].terminal_velocity.max(0x400);
        let acc = if ptype == 87 {
            mat_acc.unwrap_or(td_acc)
        } else {
            td_acc
        };

        if let Some(p) = world.part_mut(*id) {
            p.old_pos = p.prev_pos;
            p.prev_pos = p.pos;
            p.old_frame = p.prev_frame;
            p.prev_frame = p.frame;
            if (p.flags3 & 0x0800) != 0 {
                p.vel.1 -= acc;
            } else {
                p.vel.1 += acc;
            }
            p.vel.0 = p.vel.0.clamp(-td_term, td_term);
            p.vel.1 = p.vel.1.clamp(-td_term, td_term);
            let manhattan = p.vel.0.abs() + p.vel.1.abs();
            p.force = p.mass.saturating_mul(manhattan);

            p.fixed_x = p.fixed_x.wrapping_add(p.vel.0);
            p.fixed_y = p.fixed_y.wrapping_add(p.vel.1);
            p.flags3 &= !0x0800;
            p.pos.0 = p.fixed_x >> 9;
            p.pos.1 = p.fixed_y >> 9;

            // Off-world removal (`src/motion.asm:_integrate_position`: -1000..2000).
            if p.pos.0 < -1000 || p.pos.0 > 2000 || p.pos.1 < -1000 || p.pos.1 > 2000 {
                p.flags2 |= 0x2000;
            }
        }
    }

    // Track prev_frame for static parts so ANIM_PLAY fires accurately.
    for id in &static_ids {
        if let Some(p) = world.part_mut(*id) {
            p.old_frame = p.prev_frame;
            p.prev_frame = p.frame;
        }
    }

    // 2. Collision detection & response (dynamic vs static + dynamic vs dynamic).
    for i in 0..dyn_ids.len() {
        let a_id = dyn_ids[i];
        let a_skip = world
            .part(a_id)
            .map(|p| (p.flags2 & 0x2000) != 0 || (p.flags3 & 0x4000) != 0)
            .unwrap_or(true);
        if a_skip {
            continue;
        }
        // Static collisions.
        for &b_id in &static_ids {
            resolve_pair(world, a_id, b_id, true);
        }
        // Dynamic-dynamic collisions.
        for &b_id in &dyn_ids[i + 1..] {
            resolve_pair(world, a_id, b_id, false);
        }
    }

    // 3. Belts & ropes constraint propagation + bucket contents carry (`src/carry.c`).
    let bucket_prev: Vec<(PartId, (i32, i32), Vec<PartId>)> = collect_bucket_contents(world);
    super::belts_ropes::transfer_belt_drives(world);
    super::belts_ropes::constrain_ropes(world);
    move_bucket_contents(world, &bucket_prev);
    super::belts_ropes::update_all_belts_and_ropes(world);

    // 4. Per-part behaviors (rolling, gears, motors, conveyors, fans, rockets, switches, lasers, creatures, pipes).
    super::behaviors::update_all_behaviors(world);

    // 5. Evaluate puzzle solve goals (`src/motion.asm:_check_goals`).
    world.goal_status = check_goals(world);
}

fn resolve_pair(world: &mut SimWorld, a_id: PartId, b_id: PartId, b_static: bool) {
    let (a, b) = match (world.part(a_id), world.part(b_id)) {
        (Some(a), Some(b)) => (a.clone(), b.clone()),
        _ => return,
    };
    if (a.flags2 & 0x2000) != 0 || (b.flags2 & 0x2000) != 0 || (b.flags3 & 0x4000) != 0 {
        return;
    }
    if matches!(b.part_type, 8 | 10 | 76 | 49) || matches!(a.part_type, 8 | 10 | 76 | 49) {
        return;
    }
    // Scenery parts (`flags3 & 0x1000`) and Laser Mixer (`95`) don't physically block.
    if (b.flags3 & 0x1000) != 0 || b.part_type == 95 || b.part_type == 41 || a.part_type == 41 {
        return;
    }

    let (ax0, ay0, ax1, ay1) = a.bounds();
    let (bx0, by0, bx1, by1) = b.bounds();
    if ax1 <= bx0 || ax0 >= bx1 || ay1 <= by0 || ay0 >= by1 {
        return;
    }

    // Hollow open-top containment for Bucket (`17`), Leaky Bucket (`108`), Laundry Basket (`11`), Boxes (`71`).
    if matches!(b.part_type, 11 | 17 | 71 | 108) && (ax1 - ax0) < (bx1 - bx0) - 4 {
        resolve_container(world, a_id, b_id, &a, &b);
        return;
    }

    // Incline / diagonal wall handling (`2`, `99..102`, `126`).
    if matches!(b.part_type, 2 | 99 | 100 | 101 | 102 | 126) {
        resolve_incline(world, a_id, &a, &b);
        return;
    }

    let overlap_x = (ax1 - bx0).min(bx1 - ax0);
    let overlap_y = (ay1 - by0).min(by1 - ay0);
    if overlap_x <= 0 || overlap_y <= 0 {
        return;
    }

    // Determine contact normal, edge (`0`=top, `2`=right, `4`=bottom, `6`=left), and impact_angle.
    let (nx, ny, pen, edge, impact_angle) = if overlap_y <= overlap_x {
        let acy = (ay0 + ay1) / 2;
        let bcy = (by0 + by1) / 2;
        if acy < bcy {
            (0, -1, overlap_y, 0, 0x0000)
        } else {
            (0, 1, overlap_y, 4, 0x8000)
        }
    } else {
        let acx = (ax0 + ax1) / 2;
        let bcx = (bx0 + bx1) / 2;
        if acx < bcx {
            (-1, 0, overlap_x, 6, 0xC000)
        } else {
            (1, 0, overlap_x, 2, 0x4000)
        }
    };

    // Invoke behavior collision callbacks on target `b`, AND on mover `a` for dynamic-dynamic pairs.
    let mut do_bounce = super::behaviors::on_collide(world, a_id, b_id, edge, impact_angle);
    if !b_static {
        let opp_edge = (edge + 4) & 7;
        let opp_angle = (impact_angle + 0x8000) & 0xFFFF;
        if !super::behaviors::on_collide(world, b_id, a_id, opp_edge, opp_angle) {
            do_bounce = false;
        }
    }
    if !do_bounce {
        return;
    }

    let a_bounce = part_bounce(world, &a);
    let b_bounce = part_bounce(world, &b);
    let mut restitution = a_bounce.min(b_bounce).clamp(0, 256);
    // Super Ball (`59`) gains height slightly on each bounce!
    if a.part_type == 59 || b.part_type == 59 {
        restitution = 264;
    }
    let b_friction = part_friction(world, &b).clamp(0, 256);

    if b_static {
        if let Some(ap) = world.part_mut(a_id) {
            ap.pos.0 += nx * pen;
            ap.pos.1 += ny * pen;
            ap.sync_fixed_from_pos();
            ap.contact_part = Some(b_id);
            ap.impact_angle = impact_angle;

            let mut vx = ap.vel.0;
            let mut vy = ap.vel.1;
            if ny != 0 {
                let vn = vy * ny;
                if vn < 0 {
                    let bounced = -((vy * restitution) >> 8);
                    vy = if bounced.abs() < 64 { 0 } else { bounced };
                    vx -= (vx * b_friction) >> 10;
                    if vx.abs() < 16 {
                        vx = 0;
                    }
                }
            } else {
                let vn = vx * nx;
                if vn < 0 {
                    let bounced = -((vx * restitution) >> 8);
                    vx = if bounced.abs() < 64 { 0 } else { bounced };
                }
            }
            ap.vel = (vx, vy);
            ap.flags |= 1;
        }
    } else {
        let half = (pen + 1) / 2;
        if let Some(ap) = world.part_mut(a_id) {
            ap.pos.0 += nx * half;
            ap.pos.1 += ny * half;
            ap.sync_fixed_from_pos();
        }
        if let Some(bp) = world.part_mut(b_id) {
            bp.pos.0 -= nx * (pen - half);
            bp.pos.1 -= ny * (pen - half);
            bp.sync_fixed_from_pos();
        }
        let ma = a.mass.max(1) as i64;
        let mb = b.mass.max(1) as i64;
        let total = ma + mb;
        let rvx = b.vel.0 - a.vel.0;
        let rvy = b.vel.1 - a.vel.1;
        let vel_along = rvx * (-nx) + rvy * (-ny);
        if vel_along < 0 {
            if vel_along < -350 {
                // Crisp ball-click sound matching `src/motion.asm:1307` (0xBF7 = 3063).
                world.sound_queue.push(SoundEvent::PlaySfx(3063));
            }
            let e = restitution as i64;
            let j_num = -(256 + e) * vel_along as i64;
            let impulse_a = ((j_num * mb) / (total * 256)) as i32;
            let impulse_b = ((j_num * ma) / (total * 256)) as i32;
            if let Some(ap) = world.part_mut(a_id) {
                ap.vel.0 -= -nx * impulse_a;
                ap.vel.1 -= -ny * impulse_a;
                ap.contact_part = Some(b_id);
            }
            if let Some(bp) = world.part_mut(b_id) {
                bp.vel.0 += -nx * impulse_b;
                bp.vel.1 += -ny * impulse_b;
                bp.contact_part = Some(a_id);
            }
        }
    }
}

/// Hollow open-top container containment (`11` Laundry Basket, `17` Bucket, `71` Boxes, `108` Leaky Bucket).
fn resolve_container(
    world: &mut SimWorld,
    a_id: PartId,
    b_id: PartId,
    a: &super::part::Part,
    b: &super::part::Part,
) {
    let (ax0, ay0, ax1, ay1) = a.bounds();
    let (bx0, _by0, bx1, by1) = b.bounds();
    let inner_bottom = by1 - 4;
    let inner_left = bx0 + 4;
    let inner_right = bx1 - 4;
    // Allow objects inside the open top to rest on inner bottom and bounce against inner walls.
    if ay1 > inner_bottom && ay0 < inner_bottom {
        if let Some(ap) = world.part_mut(a_id) {
            ap.pos.1 = inner_bottom - (ay1 - ay0);
            ap.sync_fixed_from_pos();
            if ap.vel.1 > 0 {
                ap.vel.1 = 0;
            }
            ap.vel.0 -= ap.vel.0 >> 3;
            ap.flags |= 1;
        }
        // Transfer rider weight onto the container (`force` / slight downward tug).
        if let Some(bp) = world.part_mut(b_id) {
            bp.force = bp.force.saturating_add(a.mass * 20);
        }
    }
    if ax0 < inner_left && ay1 > _by0 + 6 {
        if let Some(ap) = world.part_mut(a_id) {
            ap.pos.0 = inner_left;
            ap.sync_fixed_from_pos();
            if ap.vel.0 < 0 {
                ap.vel.0 = -(ap.vel.0 >> 1);
            }
        }
    } else if ax1 > inner_right && ay1 > _by0 + 6 {
        if let Some(ap) = world.part_mut(a_id) {
            ap.pos.0 = inner_right - (ax1 - ax0);
            ap.sync_fixed_from_pos();
            if ap.vel.0 > 0 {
                ap.vel.0 = -(ap.vel.0 >> 1);
            }
        }
    }
}

fn resolve_incline(world: &mut SimWorld, a_id: PartId, a: &super::part::Part, b: &super::part::Part) {
    // 45-degree incline: flipped (`flags2 & 0x10`) slopes down-right (`\`), else slopes up-right (`/`).
    let (ax0, ay0, ax1, ay1) = a.bounds();
    let (bx0, by0, bx1, by1) = b.bounds();
    let cx = (ax0 + ax1) / 2;
    let cy = ay1;
    let bw = (bx1 - bx0).max(1);
    let bh = (by1 - by0).max(1);
    let rel_x = (cx - bx0).clamp(0, bw);
    let slope_down_right = (b.flags2 & 0x10) != 0;
    let surface_y = if slope_down_right {
        by0 + (rel_x * bh) / bw
    } else {
        by1 - (rel_x * bh) / bw
    };

    if cy >= surface_y && ay0 < by1 {
        let bounce = part_bounce(world, a).min(part_bounce(world, b)).clamp(0, 220);
        let angle = if slope_down_right { 0x2000 } else { 0xE000 };
        if let Some(ap) = world.part_mut(a_id) {
            let push_up = cy - surface_y;
            ap.pos.1 -= push_up;
            ap.sync_fixed_from_pos();
            ap.contact_part = Some(b.id);
            ap.impact_angle = angle;
            let (mut vx, mut vy) = ap.vel;
            rotate_vector(&mut vx, &mut vy, angle);
            if vy > 0 {
                vy = -((vy * bounce) >> 8);
                if vy.abs() < 64 {
                    vy = 0;
                }
            }
            rotate_vector(&mut vx, &mut vy, -angle);
            vx += if slope_down_right { 64 } else { -64 };
            ap.vel = (vx, vy);
            ap.flags |= 1;
        }
    }
}

fn part_bounce(world: &SimWorld, p: &super::part::Part) -> i32 {
    if p.part_type == 87 {
        if let Some(m) = p.material {
            return m.bounce;
        }
    }
    world.part_types[mapped_type(p.part_type)].bounce
}

fn part_friction(world: &SimWorld, p: &super::part::Part) -> i32 {
    if p.part_type == 87 {
        if let Some(m) = p.material {
            return m.friction;
        }
    }
    world.part_types[mapped_type(p.part_type)].friction
}

/// Ported from `src/motion.asm:_check_goals`.
/// Returns `0` for no goals, `1` for pending, `2` for satisfied!
pub fn check_goals(world: &mut SimWorld) -> i32 {
    if world.goals_enabled == 0 || world.goals.is_empty() {
        world.goal_ticks = world.goal_ticks.saturating_add(1);
        return 0;
    }

    let mut all_ok = true;
    for g in &world.goals {
        let target_type = match g.part_id {
            Some(pid) => world
                .part(pid)
                .map(|p| p.part_type)
                .unwrap_or(g.part_type),
            None => continue,
        };
        let mut matched_count = 0i32;
        let required = if g.count > 0 { g.count } else { 1 };

        for &id in world.dynamic_ids.iter().chain(world.static_ids.iter()) {
            let p = match world.part(id) {
                Some(p) => p,
                None => continue,
            };
            if p.part_type != target_type {
                continue;
            }
            if g.count == 0 && Some(id) != g.part_id {
                continue;
            }
            let ok = if g.w == -1 {
                if (p.flags2 & 0x2000) != 0 {
                    true
                } else {
                    let (cx, cy) = p.center();
                    cx < 0 || cx > 640 || cy < 0 || cy > 400
                }
            } else if g.w > 0 && g.h > 0 {
                if (p.flags2 & 0x2000) != 0 {
                    false
                } else {
                    let (cx, cy) = p.center();
                    cx > g.x && cx < g.x + g.w && cy > g.y && cy < g.y + g.h
                }
            } else {
                p.frame >= g.first && p.frame <= g.last
            };
            if ok {
                matched_count += 1;
            }
        }
        if matched_count < required {
            all_ok = false;
            break;
        }
    }

    world.goal_ticks = world.goal_ticks.saturating_add(1);
    if all_ok {
        if world.goal_ticks >= world.goal_delay {
            2
        } else {
            1
        }
    } else {
        1
    }
}

/// Ported from `src/carry.c:collect_contents`.
fn collect_bucket_contents(world: &mut SimWorld) -> Vec<(PartId, (i32, i32), Vec<PartId>)> {
    let mut out = Vec::new();
    let buckets: Vec<(PartId, (i32, i32), (i32, i32), (i32, i32))> = world
        .dynamic_ids
        .iter()
        .filter_map(|&id| {
            let p = world.part(id)?;
            if matches!(p.part_type, 17 | 108) && (p.flags2 & 0x2000) == 0 {
                Some((id, p.prev_pos, p.pos, p.size))
            } else {
                None
            }
        })
        .collect();
    for (bid, bprev, bpos, bsize) in buckets {
        let left = bprev.0 + 4;
        let right = left + 28;
        let top = bprev.1;
        let bottom = top + bsize.1.max(32);
        let surface = bpos.1 + 20;
        let mut riders = Vec::new();
        for &qid in &world.dynamic_ids {
            if qid == bid {
                continue;
            }
            let Some(q) = world.part(qid) else { continue };
            if (q.flags2 & 0x2000) != 0 || (q.flags3 & 0x4000) != 0 || q.part_type == 11 {
                continue;
            }
            let (qx, qy) = match q.part_type {
                36 => (q.prev_pos.0 + 42, q.prev_pos.1 + 61),
                70 => (q.prev_pos.0 + 47, q.prev_pos.1 + 74),
                _ => (q.prev_pos.0 + q.size.0 / 2, q.prev_pos.1 + q.size.1),
            };
            let inside = (q.contact_part == Some(bid) && q.vel.1 > 0 && qx > left && qx < right)
                || (qx > left && qx < right && top + 20 < qy && qy - 4 < bottom);
            if inside {
                riders.push(qid);
            }
        }
        let bvel = world.part(bid).map(|b| b.vel).unwrap_or((0, 0));
        for &rid in &riders {
            if let Some(rp) = world.part_mut(rid) {
                rp.flags3 |= 0x10;
                rp.vel = bvel;
                rp.span_a[0] = surface;
            }
        }
        out.push((bid, bpos, riders));
    }
    out
}

/// Ported from `src/carry.c:move_contents`.
fn move_bucket_contents(world: &mut SimWorld, entries: &[(PartId, (i32, i32), Vec<PartId>)]) {
    for &(bid, old_pos, ref riders) in entries {
        let Some(new_pos) = world.part(bid).map(|b| b.pos) else {
            continue;
        };
        let dx = new_pos.0 - old_pos.0;
        let dy = new_pos.1 - old_pos.1;
        if dx == 0 && dy == 0 {
            continue;
        }
        for &rid in riders {
            if let Some(rp) = world.part_mut(rid) {
                rp.pos.0 += dx;
                rp.pos.1 += dy;
                rp.sync_fixed_from_pos();
            }
        }
    }
}
