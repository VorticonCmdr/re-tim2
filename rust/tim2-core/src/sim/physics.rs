use super::part::{Part, PartId};
use super::part_defs::mapped_type;
use super::trig::{adjust_edge, between, intersect_edges, rotate_vector, trig_x, trig_y, vector_angle, Edge};
use super::world::SimWorld;
use crate::gfx::framebuffer::SoundEvent;

/// Corner offset tables matching `src/runstate.c:5-6`.
const CORNER_DX: [i32; 4] = [0, -1, 0, 1];
const CORNER_DY: [i32; 4] = [-1, 0, 1, 0];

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
            world.part_types[ty].terminal_velocity = 0x2600 - air;
        }
    }
}

/// Ported from `src/overlap.c:allow_overlap`.
#[inline]
pub(crate) fn allow_overlap(mut a: u16, mut b: u16) -> bool {
    if a > b {
        std::mem::swap(&mut a, &mut b);
    }
    (a == 12 && (b == 42 || b == 52))
        || (a == 42 && (b == 52 || b == 42))
        || (a == 54 && (b == 54 || b == 58))
}

/// Ported from `src/overlap.c:part_angle`.
pub(crate) fn part_angle(a: &Part, b: &Part) -> u16 {
    let x1 = a.pos.0 + (a.default_size.0 >> 1);
    let y1 = if a.part_type == 79 {
        a.pos.1 + 19
    } else if a.part_type == 11 {
        a.pos.1 + 16
    } else {
        a.pos.1 + (a.default_size.1 >> 1)
    };
    let x2 = b.pos.0 + (b.default_size.0 >> 1);
    let y2 = if b.part_type == 79 {
        b.pos.1 + 19
    } else if b.part_type == 11 {
        b.pos.1 + 16
    } else {
        b.pos.1 + (b.default_size.1 >> 1)
    };
    vector_angle((x1 - x2) as i64, (y2 - y1) as i64) as u16
}

/// Ported from `src/motion.asm:_angle_quadrant`.
#[inline]
fn angle_quadrant(angle: u16) -> usize {
    if angle == 0x2000 {
        0
    } else if angle == 0xA000 {
        2
    } else {
        ((angle.wrapping_add(0x2000) as i16) >> 14) as usize & 3
    }
}

/// Ported from `src/motion.asm:_travel_angle`.
#[inline]
fn travel_angle(prev: (i32, i32), cur: (i32, i32)) -> u16 {
    vector_angle((prev.0 - cur.0) as i64, (cur.1 - prev.1) as i64) as u16
}

/// Ported from `src/motion.asm:_continuous_contact`.
fn continuous_contact(
    prev_contact: Option<PartId>,
    prev_angle: u16,
    prev_quad: usize,
    angle: u16,
) -> bool {
    if prev_contact.is_none() {
        return false;
    }
    if (angle > 0x2000 && angle < 0x6000) || (angle > 0xA000 && angle < 0xE000) {
        return false;
    }
    if angle == prev_angle {
        return true;
    }
    if angle_quadrant(angle) != prev_quad {
        return false;
    }
    let si1 = angle.wrapping_add(0x2000) as i16;
    let di1 = prev_angle.wrapping_add(0x2000) as i16;
    let (si, di) = if (0..=0x4000).contains(&si1) && (0..=0x4000).contains(&di1) {
        (si1, di1)
    } else {
        let si2 = angle.wrapping_add(0xA000) as i16;
        let di2 = prev_angle.wrapping_add(0xA000) as i16;
        if (0..=0x4000).contains(&si2) && (0..=0x4000).contains(&di2) {
            (si2, di2)
        } else {
            return false;
        }
    };
    si == 0x2000 || di == 0x2000 || (si < 0x2000 && di < 0x2000) || (si > 0x2000 && di > 0x2000)
}

/// Ported from `src/motion.asm:_classify_edge`.
fn classify_edge(edge: &Edge, rel_mid_x: i32, side_a: &mut bool, side_b: &mut bool) {
    if between(rel_mid_x, edge.x1, edge.x2) {
        *side_a = true;
        *side_b = true;
    } else if (edge.x1 < edge.x2 && edge.x1 <= rel_mid_x)
        || (edge.x1 >= edge.x2 && edge.x2 > rel_mid_x)
    {
        *side_a = true;
    } else {
        *side_b = true;
    }
}

#[derive(Clone, Copy)]
struct SweptBox {
    left: i32,
    right: i32,
    top: i32,
    bottom: i32,
    mid_x: i32,
    swept_left: i32,
    swept_top: i32,
    travel_x: i32,
    travel_y: i32,
}

fn compute_swept_bounds(p: &Part) -> SweptBox {
    let w = if p.default_size.0 > 0 { p.default_size.0 } else { p.size.0 }.max(4);
    let h = if p.default_size.1 > 0 { p.default_size.1 } else { p.size.1 }.max(4);
    let left = p.pos.0;
    let top = p.pos.1;
    let travel_x = left - p.prev_pos.0;
    let travel_y = top - p.prev_pos.1;
    SweptBox {
        left,
        right: left + w + travel_x.abs(),
        top,
        bottom: top + h + travel_y.abs(),
        mid_x: left + (w >> 1),
        swept_left: left.min(p.prev_pos.0),
        swept_top: top.min(p.prev_pos.1),
        travel_x,
        travel_y,
    }
}

fn part_aabb(p: &Part) -> (i32, i32, i32, i32) {
    let w = if p.default_size.0 > 0 { p.default_size.0 } else { p.size.0 }.max(4);
    let h = if p.default_size.1 > 0 { p.default_size.1 } else { p.size.1 }.max(4);
    (p.pos.0, p.pos.1, p.pos.0 + w, p.pos.1 + h)
}

#[inline]
pub(crate) fn part_acc(world: &SimWorld, p: &Part) -> i32 {
    if p.part_type == 87 {
        p.material
            .map(|m| m.acceleration)
            .unwrap_or_else(|| world.part_types[mapped_type(p.part_type)].acceleration)
    } else {
        world.part_types[mapped_type(p.part_type)].acceleration
    }
}

#[inline]
pub(crate) fn part_term_vel(world: &SimWorld, ptype: u16) -> i32 {
    world.part_types[mapped_type(ptype)]
        .terminal_velocity
        .max(0x400)
}

#[inline]
pub(crate) fn limit_velocity(tv: i32, p: &mut Part) {
    p.vel.0 = p.vel.0.clamp(-tv, tv);
    p.vel.1 = p.vel.1.clamp(-tv, tv);
}

#[inline]
fn part_bounce_friction(world: &SimWorld, p: &Part) -> (i32, i32) {
    if p.part_type == 87 {
        if let Some(m) = p.material {
            return (m.bounce, m.friction);
        }
    }
    let td = &world.part_types[mapped_type(p.part_type)];
    (td.bounce, td.friction)
}

#[inline]
fn resync_fixed_x(p: &mut Part) {
    p.fixed_x = if p.vel.0 >= 0 {
        ((p.pos.0 + 1) << 9) - 1
    } else {
        p.pos.0 << 9
    };
}

#[inline]
pub(crate) fn resync_fixed_y(p: &mut Part, acc: i32) {
    p.fixed_y = if acc >= 0 {
        ((p.pos.1 + 1) << 9) - 1
    } else {
        p.pos.1 << 9
    };
}

#[inline]
fn carries_part(world: &SimWorld, a_id: PartId, b_id: PartId) -> bool {
    let Some(a) = world.part(a_id) else {
        return false;
    };
    matches!(a.part_type, 17 | 108) && a.carried_ids.contains(&b_id)
}

/// Ported from `src/motion.asm:_apply_acceleration`.
fn apply_acceleration(world: &mut SimWorld, id: PartId) {
    let (ptype, flags2, flags3, mat_acc) = match world.part(id) {
        Some(p) => (
            p.part_type,
            p.flags2,
            p.flags3,
            p.material.map(|m| m.acceleration),
        ),
        None => return,
    };
    let should_accel = (flags2 & 0x2000) == 0 && (flags3 & 0x4000) == 0;
    let mt = mapped_type(ptype);
    let td_acc = world.part_types[mt].acceleration;
    let td_term = world.part_types[mt].terminal_velocity.max(0x400);
    let acc = if ptype == 87 {
        mat_acc.unwrap_or(td_acc)
    } else {
        td_acc
    };
    if let Some(p) = world.part_mut(id) {
        if should_accel {
            if (p.flags3 & 0x0800) != 0 {
                p.vel.1 -= acc;
            } else {
                p.vel.1 += acc;
            }
            p.vel.0 = p.vel.0.clamp(-td_term, td_term);
            p.vel.1 = p.vel.1.clamp(-td_term, td_term);
            let manhattan = p.vel.0.abs() + p.vel.1.abs();
            p.force = p.mass.saturating_mul(manhattan);
        }
        // Always clear per-tick contact/carry bits (`-49h` = `~0x0048`, preserving slide bit 0; `src/motion.asm:3179`).
        p.flags &= !0x0048;
        p.flags3 &= !0x0010;
    }
}

/// Ported from `src/motion.asm:_integrate_position`.
fn integrate_position(world: &mut SimWorld, id: PartId) {
    let (ptype, mat_acc) = match world.part(id) {
        Some(p) => (p.part_type, p.material.map(|m| m.acceleration)),
        None => return,
    };
    let td_acc = world.part_types[mapped_type(ptype)].acceleration;
    let acc_base = if ptype == 87 {
        mat_acc.unwrap_or(td_acc)
    } else {
        td_acc
    };
    if let Some(p) = world.part_mut(id) {
        p.fixed_x = p.fixed_x.wrapping_add(p.vel.0);
        p.fixed_y = p.fixed_y.wrapping_add(p.vel.1);
        if (p.flags & 1) != 0 && (p.flags2 & 4) == 0 {
            let acc = if (p.flags3 & 0x0800) != 0 {
                -acc_base
            } else {
                acc_base
            };
            if acc > 0 {
                p.fixed_y = p.fixed_y.wrapping_add(0x400);
            } else {
                p.fixed_y = p.fixed_y.wrapping_sub(0x400);
            }
        }
        p.flags3 &= !0x0800;
        p.pos.0 = p.fixed_x >> 9;
        p.pos.1 = p.fixed_y >> 9;
        if p.pos.0 < -1000 || p.pos.0 > 2000 || p.pos.1 < -1000 || p.pos.1 > 2000 {
            p.flags2 |= 0x2000;
        }
    }
    world.refresh_part_size(id);
}

/// Test candidate polygon edges against moving polygon vertices (`src/motion.asm:_test_candidate_edges`).
#[allow(clippy::too_many_arguments)]
fn test_candidate_edges(
    moving: &mut Part,
    cand: &Part,
    cand_id: PartId,
    swept: &mut SweptBox,
    travel_dir: u16,
    prev_contact: Option<PartId>,
    prev_angle: u16,
    prev_quad: usize,
) -> bool {
    let mn = moving.vertices.len();
    let cn = cand.vertices.len();
    if mn == 0 || cn == 0 {
        return false;
    }
    let mut hit = false;
    let c_edge_limit = if cand.part_type == 21 { 1.min(cn) } else { cn };
    for ci in 0..c_edge_limit {
        let cnext = (ci + 1) % cn;
        let cx1 = cand.pos.0 + cand.vertices[ci].x;
        let cy1 = cand.pos.1 + cand.vertices[ci].y;
        let cx2 = cand.pos.0 + cand.vertices[cnext].x;
        let cy2 = cand.pos.1 + cand.vertices[cnext].y;
        let edge_angle = cand.vertices[ci].angle as u16;
        let quad = angle_quadrant(edge_angle);
        if (travel_dir.wrapping_sub(edge_angle).wrapping_add(0x4000) as i16) <= 0 {
            continue;
        }
        for mi in 0..mn {
            let k = (mi + 1) % mn;
            let prev_va = moving.vertices[mi].angle as u16;
            let curr_va = moving.vertices[k].angle as u16;
            let d1 = prev_va.wrapping_sub(edge_angle).wrapping_add(0x8000) as i16;
            if d1 < 0 && d1 != i16::MIN {
                continue;
            }
            let d2 = curr_va.wrapping_sub(edge_angle).wrapping_add(0x8000) as i16;
            if d2 > 0 {
                continue;
            }
            if swept.travel_x == 0 && swept.travel_y == 0 {
                continue;
            }
            let mx1 = moving.prev_pos.0 + moving.vertices[k].x - cx1;
            let my1 = moving.prev_pos.1 + moving.vertices[k].y - cy1;
            let mx2 = mx1 + swept.travel_x;
            let my2 = my1 + swept.travel_y;
            let motion_edge = Edge {
                x1: mx1,
                y1: my1,
                x2: mx2,
                y2: my2,
            };
            let mut cand_edge = Edge {
                x1: 0,
                y1: 0,
                x2: cx2 - cx1,
                y2: cy2 - cy1,
            };
            adjust_edge(&mut cand_edge);
            let Some((hx, hy)) = intersect_edges(&motion_edge, &cand_edge) else {
                continue;
            };
            if hy == cand_edge.y2 && hx == cand_edge.x2 {
                continue;
            }
            let off_edge = Edge {
                x1: CORNER_DX[quad],
                y1: CORNER_DY[quad],
                x2: cand_edge.x2 + CORNER_DX[quad],
                y2: cand_edge.y2 + CORNER_DY[quad],
            };
            let cont = continuous_contact(prev_contact, prev_angle, prev_quad, edge_angle);
            if !cont {
                if let Some((ohx, ohy)) = intersect_edges(&motion_edge, &off_edge) {
                    moving.pos.0 += ohx - mx2;
                    moving.pos.1 += ohy - my2;
                } else {
                    moving.pos = moving.prev_pos;
                }
            } else {
                let dy = off_edge.y2 - off_edge.y1;
                let dx = off_edge.x2 - off_edge.x1;
                let c = dy * off_edge.x1 - dx * off_edge.y1;
                let denom = -dx;
                if denom != 0 {
                    let ny = (c - dy * mx2) / denom;
                    moving.pos.1 += ny - my2;
                } else {
                    moving.pos = moving.prev_pos;
                }
            }
            *swept = compute_swept_bounds(moving);
            moving.flags &= !6;
            moving.flags2 &= !0x1000;
            if ((moving.flags2 | cand.flags2) & 0x8000) != 0 || (cand.flags & 0x4000) != 0 {
                moving.flags |= 2;
            } else {
                moving.flags |= 4;
            }
            moving.contact_part = Some(cand_id);
            moving.impact_angle = edge_angle as i32;
            moving.edge = ci as i32;
            classify_edge(
                &off_edge,
                swept.mid_x - cx1,
                &mut moving.contact_side_a,
                &mut moving.contact_side_b,
            );
            hit = true;
        }
    }
    hit
}

/// Test moving polygon edges against candidate polygon vertices (`src/motion.asm:_test_moving_edges`).
#[allow(clippy::too_many_arguments)]
fn test_moving_edges(
    moving: &mut Part,
    cand: &Part,
    cand_id: PartId,
    swept: &mut SweptBox,
    travel_dir: u16,
    prev_contact: Option<PartId>,
    prev_angle: u16,
    prev_quad: usize,
) -> bool {
    let mn = moving.vertices.len();
    let cn = cand.vertices.len();
    if mn == 0 || cn == 0 {
        return false;
    }
    let mut hit = false;
    for mi in 0..mn {
        let mnext = (mi + 1) % mn;
        let mx1 = swept.left + moving.vertices[mi].x;
        let my1 = swept.top + moving.vertices[mi].y;
        let mx2 = swept.left + moving.vertices[mnext].x;
        let my2 = swept.top + moving.vertices[mnext].y;
        let edge_angle = moving.vertices[mi].angle as u16;
        let eff_angle = edge_angle.wrapping_add(0x8000);
        let quad = angle_quadrant(eff_angle);
        if (travel_dir
            .wrapping_add(0x8000)
            .wrapping_sub(edge_angle)
            .wrapping_add(0x4000) as i16)
            <= 0
        {
            continue;
        }
        for ci in 0..cn {
            if cand.part_type == 21 && ci > 0 {
                break;
            }
            let k = (ci + 1) % cn;
            let prev_va = cand.vertices[ci].angle as u16;
            let curr_va = cand.vertices[k].angle as u16;
            let d1 = prev_va.wrapping_sub(edge_angle).wrapping_add(0x8000) as i16;
            if d1 < 0 && d1 != i16::MIN {
                continue;
            }
            let d2 = curr_va.wrapping_sub(edge_angle).wrapping_add(0x8000) as i16;
            if d2 > 0 {
                continue;
            }
            if swept.travel_x == 0 && swept.travel_y == 0 {
                continue;
            }
            let sx1 = cand.pos.0 + cand.vertices[k].x - mx1;
            let sy1 = cand.pos.1 + cand.vertices[k].y - my1;
            let motion_edge = Edge {
                x1: sx1 + swept.travel_x,
                y1: sy1 + swept.travel_y,
                x2: sx1,
                y2: sy1,
            };
            let mut m_edge = Edge {
                x1: 0,
                y1: 0,
                x2: mx2 - mx1,
                y2: my2 - my1,
            };
            adjust_edge(&mut m_edge);
            let Some((mut hit_x, hy)) = intersect_edges(&motion_edge, &m_edge) else {
                continue;
            };
            if hy == m_edge.y2 && hit_x == m_edge.x2 {
                continue;
            }
            let off_edge = Edge {
                x1: -CORNER_DX[quad],
                y1: -CORNER_DY[quad],
                x2: m_edge.x2 - CORNER_DX[quad],
                y2: m_edge.y2 - CORNER_DY[quad],
            };
            let cont = continuous_contact(prev_contact, prev_angle, prev_quad, eff_angle);
            if !cont {
                if let Some((ohx, ohy)) = intersect_edges(&motion_edge, &off_edge) {
                    hit_x = ohx;
                    moving.pos.0 -= ohx - sx1;
                    moving.pos.1 -= ohy - sy1;
                } else {
                    moving.pos = moving.prev_pos;
                }
            } else {
                let dy = off_edge.y2 - off_edge.y1;
                let dx = off_edge.x2 - off_edge.x1;
                let c = dy * off_edge.x1 - dx * off_edge.y1;
                let denom = -dx;
                if denom != 0 {
                    let ny = (c - dy * sx1) / denom;
                    moving.pos.1 -= ny - sy1;
                } else {
                    moving.pos = moving.prev_pos;
                }
            }
            let rel_mid_x = swept.mid_x - mx1;
            *swept = compute_swept_bounds(moving);
            moving.flags &= !6;
            moving.flags2 |= 0x1000;
            if ((moving.flags2 | cand.flags2) & 0x8000) != 0 || (cand.flags & 0x4000) != 0 {
                moving.flags |= 2;
            } else {
                moving.flags |= 4;
            }
            moving.contact_part = Some(cand_id);
            moving.impact_angle = eff_angle as i32;
            moving.edge = ci as i32;
            if (mx1 > mx2 && rel_mid_x <= hit_x) || (mx1 <= mx2 && rel_mid_x > hit_x) {
                moving.contact_side_b = true;
            } else {
                moving.contact_side_a = true;
            }
            hit = true;
        }
    }
    hit
}

/// Ported from `src/motion.asm:_resolve_motion`.
pub fn resolve_motion(world: &mut SimWorld, moving_id: PartId) -> bool {
    let (mut moving, prev_contact, prev_angle, prev_quad) = match world.part(moving_id) {
        Some(p) => {
            if p.vertices.is_empty() {
                return false;
            }
            let pc = p.contact_part;
            let pa = p.impact_angle as u16;
            let pq = if pc.is_some() { angle_quadrant(pa) } else { 0 };
            (p.clone(), pc, pa, pq)
        }
        None => return false,
    };

    moving.contact_side_a = false;
    moving.contact_side_b = false;
    let mut swept = compute_swept_bounds(&moving);
    if swept.travel_x == 0 && swept.travel_y == 0 {
        return false;
    }
    let mut travel_dir = travel_angle(moving.prev_pos, moving.pos);
    let mut hit_any = false;

    let mut order: Vec<PartId> = Vec::new();
    if let Some(pc) = prev_contact {
        order.push(pc);
    }
    for &id in world.static_ids.iter().chain(world.dynamic_ids.iter()) {
        if id != moving_id && Some(id) != prev_contact {
            order.push(id);
        }
    }

    for cand_id in order {
        if carries_part(world, moving_id, cand_id) {
            continue;
        }
        let Some(cand) = world.part(cand_id) else {
            continue;
        };
        if cand.vertices.is_empty()
            || (cand.flags2 & 0x2000) != 0
            || (cand.flags3 & 0x4000) != 0
            || (cand.flags3 & 0x1000) != 0
            || matches!(cand.part_type, 8 | 10 | 76 | 49 | 95 | 41)
        {
            continue;
        }
        if Some(cand_id) != prev_contact && allow_overlap(moving.part_type, cand.part_type) {
            continue;
        }
        let (ox0, oy0, ox1, oy1) = part_aabb(cand);
        if ox0 >= swept.right || ox1 <= swept.swept_left || oy0 >= swept.bottom || oy1 <= swept.swept_top {
            continue;
        }
        let cand_clone = cand.clone();
        if test_candidate_edges(
            &mut moving,
            &cand_clone,
            cand_id,
            &mut swept,
            travel_dir,
            prev_contact,
            prev_angle,
            prev_quad,
        ) {
            hit_any = true;
            travel_dir = travel_angle(moving.prev_pos, moving.pos);
        }
        if ox0 < swept.right && ox1 > swept.swept_left && oy0 < swept.bottom && oy1 > swept.swept_top {
            if test_moving_edges(
                &mut moving,
                &cand_clone,
                cand_id,
                &mut swept,
                travel_dir,
                prev_contact,
                prev_angle,
                prev_quad,
            ) {
                hit_any = true;
                travel_dir = travel_angle(moving.prev_pos, moving.pos);
            }
        }
    }

    if !hit_any {
        moving.contact_part = None;
    } else if continuous_contact(prev_contact, prev_angle, prev_quad, moving.impact_angle as u16) {
        moving.flags |= 1;
    }
    if let Some(p) = world.part_mut(moving_id) {
        p.pos = moving.pos;
        p.fixed_x = moving.fixed_x;
        p.fixed_y = moving.fixed_y;
        p.flags = moving.flags;
        p.flags2 = moving.flags2;
        p.contact_part = moving.contact_part;
        p.contact_side_a = moving.contact_side_a;
        p.contact_side_b = moving.contact_side_b;
        p.impact_angle = moving.impact_angle;
        p.edge = moving.edge;
    }
    hit_any
}

/// Ported from `src/motion.asm:_slide_contact`.
fn slide_contact(world: &mut SimWorld, id: PartId) {
    let (a, b_id, b) = match world.part(id) {
        Some(a) => match a.contact_part.and_then(|bid| world.part(bid).map(|b| (bid, b))) {
            Some((bid, b)) => (a.clone(), bid, b.clone()),
            None => return,
        },
        None => return,
    };
    let (_, fa) = part_bounce_friction(world, &a);
    let (_, fb) = part_bounce_friction(world, &b);
    let acc = part_acc(world, &a);
    let mut angle = a.impact_angle as u16;
    if angle == 0 && b.part_type == 0x88 {
        angle = 0xF000;
    }
    if a.vel.0.abs() < 0x400 && (angle == 0 || angle == 0x8000) {
        if !a.contact_side_a {
            angle = angle.wrapping_add(0x1000);
        } else if !a.contact_side_b {
            angle = angle.wrapping_sub(0x1000);
        }
    }
    let mut vx = a.vel.0;
    let friction = if b.part_type == 5 && b.state != 0 {
        0x100
    } else if a.part_type == 87 {
        fa
    } else {
        fa.max(fb)
    };
    let neg_ang = angle.wrapping_neg() as i32;
    let ty = trig_y(neg_ang);
    let tx = trig_x(neg_ang);
    let abs_acc = acc.abs();
    let n_acc = ((abs_acc as i64 * ty as i64) >> 14) as i32;
    let n_vel = if (vx > 0 && (angle as i16) > 0) || (vx < 0 && (angle as i16) < 0) {
        ((vx as i64 * tx as i64) >> 14) as i32
    } else {
        0
    };
    let f_mag = ((friction as i64 * (n_acc.abs() + n_vel.abs()) as i64) >> 8) as i32;
    let mut decel = ((f_mag as i64 * ty as i64) >> 14) as i32;
    if friction != 0 {
        decel = decel.abs() + if (a.flags & 0x20) != 0 { 0x20 } else { 2 };
    }
    let slope_sin = ((abs_acc as i64 * tx as i64) >> 14) as i32;
    let push = ((slope_sin as i64 * ty.abs() as i64) >> 14) as i32;
    vx += push;
    if vx < 0 {
        vx = (vx + decel).min(0);
    } else {
        vx = (vx - decel).max(0);
    }
    let vy_sign = if (angle.wrapping_add(0x4000) & 0x8000) != 0 {
        -vx
    } else {
        vx
    };
    let vy = ((vy_sign as i64 * tx as i64) >> 14) as i32;
    let tv = part_term_vel(world, a.part_type);
    if let Some(ap) = world.part_mut(id) {
        ap.vel = (vx, vy);
        limit_velocity(tv, ap);
        let vx_now = ap.vel.0;
        let cur_fx = ap.pos.0 << 9;
        if cur_fx != ap.fixed_x {
            ap.fixed_x = if vx_now >= 0 {
                ((ap.pos.0 + 1) << 9) - 1
            } else {
                ap.pos.0 << 9
            };
        }
        resync_fixed_y(ap, acc);
    }
    let _ = b_id;
}

/// Ported from `src/motion.asm:_bounce_contact`.
fn bounce_contact(world: &mut SimWorld, id: PartId) {
    let (a, b) = match world.part(id) {
        Some(a) => match a.contact_part.and_then(|bid| world.part(bid)) {
            Some(b) => (a.clone(), b.clone()),
            None => return,
        },
        None => return,
    };
    let (ba, fa) = part_bounce_friction(world, &a);
    let (bb, _fb) = part_bounce_friction(world, &b);
    let mut angle = a.impact_angle as u16;
    if angle == 0 && b.part_type == 0x88 {
        angle = 0xF000;
    }
    if angle == 0 || angle == 0x8000 {
        if !a.contact_side_a {
            angle = angle.wrapping_add(0x1000);
        } else if !a.contact_side_b {
            angle = angle.wrapping_sub(0x1000);
        }
    }
    let mut vx = a.vel.0;
    let mut vy = a.vel.1;
    rotate_vector(&mut vx, &mut vy, angle as i32);
    let mut restitution = ba.min(bb);
    // Super Ball (`59`) keeps its own bounce coefficient (`src/motion.asm:1156-1162`).
    if a.part_type == 59 && restitution >= 0x80 {
        restitution = ba;
    }
    if fa != 0 {
        vy = -(((vy as i64 * restitution as i64) >> 8) as i32);
        if vy < 0 {
            vy = (vy + 0x40).min(0);
        } else {
            vy = (vy - 0x40).max(0);
        }
    } else {
        vy = -vy;
    }
    rotate_vector(&mut vx, &mut vy, angle.wrapping_neg() as i32);
    let acc = part_acc(world, &a);
    let tv = part_term_vel(world, a.part_type);
    if let Some(ap) = world.part_mut(id) {
        ap.vel = (vx, vy);
        limit_velocity(tv, ap);
        resync_fixed_x(ap);
        resync_fixed_y(ap, acc);
    }
}

/// Ported from `src/motion.asm:_collide_pair`.
fn collide_pair(world: &mut SimWorld, a_id: PartId) {
    let (a, b_id, b) = match world.part(a_id) {
        Some(a) => match a.contact_part.and_then(|bid| world.part(bid).map(|b| (bid, b))) {
            Some((bid, b)) => (a.clone(), bid, b.clone()),
            None => return,
        },
        None => return,
    };
    let e = 0xC0i64;
    if a.part_type == 63 && b.part_type == 63 {
        world.sound_queue.push(SoundEvent::PlaySfx(3063));
    }
    let container_pair = if matches!(a.part_type, 17 | 108 | 11) {
        Some((a_id, &a, b_id, &b))
    } else if matches!(b.part_type, 17 | 108 | 11) {
        Some((b_id, &b, a_id, &a))
    } else {
        None
    };
    let inside_rim = container_pair
        .map(|(_, c, _, o)| {
            if c.part_type == 11 {
                o.pos.1 + o.default_size.1 < c.pos.1 + 30
            } else {
                c.pos.1 + c.default_size.1 - 14 < o.pos.1
            }
        })
        .unwrap_or(false);

    let mut avx = a.vel.0;
    let mut avy = a.vel.1;
    let mut bvx = b.vel.0;
    let mut bvy = b.vel.1;
    let ang = part_angle(&a, &b).wrapping_sub(0x4000);
    rotate_vector(&mut avx, &mut avy, ang as i32);
    rotate_vector(&mut bvx, &mut bvy, ang as i32);
    let flipped_dir = if avx <= 0 {
        avx = -avx;
        true
    } else {
        false
    };
    let ma = a.mass.max(1) as i64;
    let mb = b.mass.max(1) as i64;
    let ea = (ma * e) >> 8;
    let eb = (mb * e) >> 8;
    let total = ma + mb;
    let nv_a = (avx as i64 * ma + bvx as i64 * mb + bvx as i64 * eb - avx as i64 * eb) / total;
    let nv_b = (avx as i64 * ma + avx as i64 * ea + bvx as i64 * mb - bvx as i64 * ea) / total;
    avx = nv_a as i32;
    bvx = nv_b as i32;
    rotate_vector(&mut avx, &mut avy, ang.wrapping_neg() as i32);
    rotate_vector(&mut bvx, &mut bvy, ang.wrapping_neg() as i32);

    if !flipped_dir || container_pair.is_some() {
        if let Some(ap) = world.part_mut(a_id) {
            ap.vel = (avx, avy);
        }
    }
    if let Some(bp) = world.part_mut(b_id) {
        bp.vel = (bvx, bvy);
    }

    if let Some((cid, c, oid, o)) = container_pair {
        let cl = c.pos.0 + 5;
        let cr = c.pos.0 + c.default_size.0 - 6;
        let cm = c.pos.0 + (c.default_size.0 >> 1);
        let om = o.pos.0 + (o.default_size.0 >> 1);
        if inside_rim {
            if let Some(op) = world.part_mut(oid) {
                op.vel.0 = if om < cm { -op.vel.0.abs() } else { op.vel.0.abs() };
            }
        } else if om <= cl || (om >= cm && om < cr) {
            if let Some(op) = world.part_mut(oid) {
                op.vel.0 = -op.vel.0.abs();
            }
            if om <= cl {
                if let Some(cp) = world.part_mut(cid) {
                    cp.vel.0 = cp.vel.0.abs();
                }
            } else if let Some(cp) = world.part_mut(cid) {
                cp.vel.0 = 0;
            }
        } else {
            if let Some(op) = world.part_mut(oid) {
                op.vel.0 = op.vel.0.abs();
            }
            if om >= cr {
                if let Some(cp) = world.part_mut(cid) {
                    cp.vel.0 = -cp.vel.0.abs();
                }
            } else if let Some(cp) = world.part_mut(cid) {
                cp.vel.0 = 0;
            }
        }
    }

    let acc_a = part_acc(world, &a);
    let acc_b = part_acc(world, &b);
    let tv_a = part_term_vel(world, a.part_type);
    let tv_b = part_term_vel(world, b.part_type);
    if let Some(ap) = world.part_mut(a_id) {
        limit_velocity(tv_a, ap);
        resync_fixed_x(ap);
        resync_fixed_y(ap, acc_a);
    }
    if let Some(bp) = world.part_mut(b_id) {
        limit_velocity(tv_b, bp);
        resync_fixed_x(bp);
        resync_fixed_y(bp, acc_b);
    }
}

/// Ported from `src/motion.asm:_move_part`.
pub fn move_part(world: &mut SimWorld, id: PartId, depth: u8) {
    if depth > 16 {
        return;
    }
    let (ptype, run_behavior) = match world.part_mut(id) {
        Some(p) => {
            p.flags |= 0x40;
            if (p.flags2 & 0x2000) != 0 || (p.flags3 & 0x4000) != 0 {
                return;
            }
            (p.part_type, p.part_type != 62 && !super::behaviors::is_rolling_ball(p))
        }
        None => return,
    };
    if run_behavior {
        super::behaviors::update_part_behavior(world, id, ptype);
    }
    let Some(p) = world.part(id) else { return };
    let saved_fixed = (p.fixed_x, p.fixed_y);
    let saved_pos = p.pos;
    let saved_flags = p.flags;
    let saved_flags3 = p.flags3;
    let saved_contact = (
        p.contact_part,
        p.contact_side_a,
        p.contact_side_b,
        p.impact_angle,
        p.edge,
    );

    integrate_position(world, id);
    if let Some(p) = world.part_mut(id) {
        p.flags &= !0x0F;
    }
    let hit = resolve_motion(world, id);
    if hit {
        let neighbor_opt = world.part(id).and_then(|p| p.contact_part);
        if let Some(nid) = neighbor_opt {
            let recurse = world
                .part(nid)
                .map(|n| {
                    (n.flags & 0x1000) != 0
                        && (n.flags & 0x40) == 0
                        && !matches!(n.part_type, 17 | 108)
                })
                .unwrap_or(false);
            if recurse {
                if let Some(p) = world.part_mut(id) {
                    p.fixed_x = saved_fixed.0;
                    p.fixed_y = saved_fixed.1;
                    p.pos = p.prev_pos;
                    p.flags = saved_flags;
                    p.flags3 = saved_flags3;
                    p.contact_part = saved_contact.0;
                    p.contact_side_a = saved_contact.1;
                    p.contact_side_b = saved_contact.2;
                    p.impact_angle = saved_contact.3;
                    p.edge = saved_contact.4;
                }
                move_part(world, nid, depth + 1);
                integrate_position(world, id);
                if let Some(p) = world.part_mut(id) {
                    p.flags &= !0x0F;
                }
                let _ = resolve_motion(world, id);
            }
        }
    }
    // Rope constraint & re-check contact (`src/motion.asm:3594-3651`).
    if world.part(id).map(|p| p.ropes[0].is_some()).unwrap_or(false) {
        let moved = super::belts_ropes::constrain_rope_part(world, id, 0);
        if moved {
            if let Some(p) = world.part_mut(id) {
                p.flags &= !0x0F;
            }
            let _ = resolve_motion(world, id);
        } else {
            let saved_hit = world
                .part_mut(id)
                .map(|p| {
                    let s = (p.contact_part, p.contact_side_a, p.contact_side_b);
                    p.contact_part = None;
                    s
                });
            let _ = resolve_motion(world, id);
            if let Some((cp, sa, sb)) = saved_hit {
                if let Some(p) = world.part_mut(id) {
                    if p.contact_part.is_none() {
                        p.contact_part = cp;
                        p.contact_side_a = sa;
                        p.contact_side_b = sb;
                    }
                }
            }
        }
    }
    let _ = saved_pos;
}

/// Ported from `src/motion.asm:_respond_to_contact`.
fn respond_to_contact(world: &mut SimWorld, id: PartId, depth: u8) {
    if depth > 16 {
        return;
    }
    let (flags, flags2, flags3, contact_part, edge, impact_angle) = match world.part_mut(id) {
        Some(p) => {
            p.flags |= 8;
            (
                p.flags,
                p.flags2,
                p.flags3,
                p.contact_part,
                p.edge,
                p.impact_angle,
            )
        }
        None => return,
    };
    if (flags & 4) != 0 {
        if let Some(nid) = contact_part {
            if world.part(nid).map(|n| (n.flags & 8) == 0).unwrap_or(false) {
                respond_to_contact(world, nid, depth + 1);
            }
        }
    }
    if (flags3 & 0x4000) != 0 {
        if let Some(p) = world.part_mut(id) {
            p.span_b[0] -= 1;
            if p.span_b[0] <= 0 {
                p.flags3 &= !0x4000;
            }
        }
        return;
    }
    if (flags2 & 0x2000) != 0 {
        return;
    }
    if (flags & 6) != 0 {
        let mtype = world.part(id).map(|p| p.part_type).unwrap_or(0);
        match mtype {
            109 => super::behaviors::air_fire::on_blimp_mover_collide(world, id),
            33 => {
                if let Some(nid) = contact_part {
                    super::behaviors::creatures::on_cupid_mover_collide(world, id, nid, impact_angle);
                }
            }
            54 => {
                if let Some(nid) = contact_part {
                    super::behaviors::creatures::on_mel_mover_collide(world, id, nid, impact_angle);
                }
            }
            _ => {}
        }
    }
    if (flags & 2) != 0 {
        if let Some(nid) = contact_part {
            if super::behaviors::on_collide(world, id, nid, edge, impact_angle) {
                let is_slide = world.part(id).map(|p| (p.flags & 1) != 0).unwrap_or(false);
                if is_slide {
                    slide_contact(world, id);
                } else {
                    bounce_contact(world, id);
                }
            }
        }
    } else if (flags & 4) != 0 {
        if let Some(nid) = contact_part {
            if super::behaviors::on_collide(world, id, nid, edge, impact_angle) {
                collide_pair(world, id);
            }
        }
    }
    let rolling_update = world
        .part(id)
        .filter(|p| (p.flags3 & 0x4000) == 0 && (p.flags2 & 0x2000) == 0 && super::behaviors::is_rolling_ball(p))
        .map(|p| p.part_type);
    if let Some(ptype) = rolling_update {
        super::behaviors::update_part_behavior(world, id, ptype);
    }
}

/// Advance the entire machine by one fixed simulation tick (`src/motion.asm:_step_machine`).
pub fn step_machine(world: &mut SimWorld) {
    let dyn_ids = world.dynamic_ids.clone();
    let static_ids = world.static_ids.clone();

    // Track prev_pos / prev_frame and clear per-tick flags2 bits (`0x0640` on static list matching `src/motion.asm:3021`).
    for &id in &static_ids {
        if let Some(p) = world.part_mut(id) {
            p.old_pos = p.prev_pos;
            p.prev_pos = p.pos;
            p.old_frame = p.prev_frame;
            p.prev_frame = p.frame;
            p.flags2 &= !0x0640;
            p.carried_ids.clear();
        }
    }
    for &id in &dyn_ids {
        if let Some(p) = world.part_mut(id) {
            p.old_pos = p.prev_pos;
            p.prev_pos = p.pos;
            p.old_frame = p.prev_frame;
            p.prev_frame = p.frame;
            p.carried_ids.clear();
        }
    }

    // 1. Exact DOS static behavior passes + dynamic coffee pot pre-pass (`src/motion.asm:3030-3163`).
    super::behaviors::update_static_and_coffee_behaviors(world);

    // Refresh dynamic list so parts spawned during Pass 1 (Cannon `18`, Phazer `27`) are stepped this tick (`src/motion.asm:3164`).
    let dyn_ids = world.dynamic_ids.clone();

    // 2. Accelerate all dynamic parts (`_apply_acceleration`).
    for &id in &dyn_ids {
        apply_acceleration(world, id);
    }

    // 3. Move non-bucket dynamic parts (`_move_part`).
    for &id in &dyn_ids {
        let skip = world
            .part(id)
            .map(|p| {
                matches!(p.part_type, 17 | 108)
                    || (p.flags2 & 0x2000) != 0
                    || (p.flags3 & 0x4000) != 0
            })
            .unwrap_or(true);
        if !skip {
            move_part(world, id, 0);
        }
    }

    // 4. Bucket contents carry (`src/carry.c`).
    let bucket_prev: Vec<(PartId, (i32, i32), Vec<PartId>)> = collect_bucket_contents(world);
    for &id in &dyn_ids {
        let is_bucket = world
            .part(id)
            .map(|p| matches!(p.part_type, 17 | 108) && (p.flags2 & 0x2000) == 0)
            .unwrap_or(false);
        if is_bucket {
            move_part(world, id, 0);
        }
    }
    move_bucket_contents(world, &bucket_prev);

    // 5. Contact responses (`_respond_to_contact`).
    for &id in &dyn_ids {
        let skip = world
            .part(id)
            .map(|p| (p.flags & 8) != 0 || (p.flags2 & 0x2000) != 0)
            .unwrap_or(true);
        if !skip {
            respond_to_contact(world, id, 0);
        }
    }

    // 5b. Trace all laser beams & apply heat/activation (`src/motion.asm:3339-3366`).
    super::behaviors::electric_light::trace_all_lasers(world);
    super::behaviors::electric_light::check_all_lasers(world);

    // 6. Refresh belts, pulley orientations & rope endpoints.
    super::belts_ropes::update_all_belts_and_ropes(world);

    // 7. Evaluate puzzle solve goals (`src/motion.asm:_check_goals`).
    world.goal_status = check_goals(world);
}

/// Match a single part against a single puzzle goal (`src/motion.asm:_check_goals`).
pub fn goal_matches_part(g: &super::part::Goal, p: &Part) -> bool {
    if g.w == -1 {
        if (p.flags2 & 0x2000) != 0 {
            true
        } else {
            let (cx, cy) = p.center();
            cx < 0 || cx > 640 || cy < 0 || cy > 400
        }
    } else if g.w > 0 && g.h > 0 {
        // Match `src/motion.asm:_check_goals` (`L2719`): do NOT reject `flags2 & 0x2000`,
        // because popped Blimps (`109`), Hot Air Balloons (`79`), swallowed balls (`119`),
        // and Mel/Mouse inside shelters set `flags2 |= 0x2000` inside their goal rect!
        let (cx, cy) = p.center();
        cx > g.x && cx < g.x + g.w && cy > g.y && cy < g.y + g.h
    } else {
        p.frame >= g.first && p.frame <= g.last
    }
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
            if goal_matches_part(g, p) {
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

/// Ported from `src/carry.c:collect_contents` and `src/history.c:accumulate_mass`.
fn collect_bucket_contents(world: &mut SimWorld) -> Vec<(PartId, (i32, i32), Vec<PartId>)> {
    let mut out = Vec::new();
    let buckets: Vec<(PartId, u16, (i32, i32), (i32, i32), (i32, i32), i32)> = world
        .dynamic_ids
        .iter()
        .filter_map(|&id| {
            let p = world.part(id)?;
            if matches!(p.part_type, 17 | 108) && (p.flags2 & 0x2000) == 0 {
                Some((id, p.part_type, p.prev_pos, p.pos, p.size, p.span_b[0]))
            } else {
                None
            }
        })
        .collect();
    for (bid, btype, bprev, bpos, bsize, bspan_b) in buckets {
        let left = bprev.0 + 4;
        let right = left + 28;
        let top = bprev.1;
        let bottom = top + bsize.1.max(32);
        let surface = bpos.1 + 20;
        let mut riders = Vec::new();
        let mut total_mass = world.part_types[mapped_type(btype)].mass;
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
                total_mass = total_mass.saturating_add(q.mass.max(0)).min(32000);
                riders.push(qid);
            }
        }
        if btype == 108 {
            total_mass = total_mass.saturating_add((bspan_b >> 1).max(0)).min(32000);
        }
        let bvel = if let Some(bp) = world.part_mut(bid) {
            bp.mass = total_mass;
            let manhattan = bp.vel.0.abs() + bp.vel.1.abs();
            bp.force = bp.mass.saturating_mul(manhattan);
            bp.carried_ids = riders.clone();
            bp.vel
        } else {
            (0, 0)
        };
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
