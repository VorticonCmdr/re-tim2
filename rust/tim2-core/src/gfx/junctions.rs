use super::framebuffer::Framebuffer;
use crate::res::anim::AnimAsset;
use crate::res::bitmap::BitmapAsset;
use crate::sim::part::Part;
use crate::sim::world::SimWorld;
use std::collections::HashMap;

/// Exact helper from `src/types.c:uses_tile_joints`.
#[inline]
pub fn uses_tile_joints(part_type: u16) -> bool {
    matches!(part_type, 1 | 46 | 48 | 56 | 60 | 82 | 83 | 84 | 85 | 125)
}

/// Find the starting frame index of the junction sequence (`src/joints.c:FIND_JOINTS`).
fn find_joint_base(anim: &AnimAsset) -> Option<usize> {
    let mut base = 0usize;
    for _ in 0..2 {
        loop {
            base += 1;
            if base >= anim.count() {
                return None;
            }
            if anim.frame_end(base as i32) != 0 {
                break;
            }
        }
    }
    if base < anim.count() {
        Some(base)
    } else {
        None
    }
}

fn find_neighbors_in(world: &SimWorld, exclude: usize, x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<&Part> {
    let mut out = Vec::new();
    for &id in &world.static_ids {
        if id == exclude {
            continue;
        }
        if let Some(q) = world.part(id) {
            if (q.flags2 & 0x2000) != 0 || (q.flags3 & 0x4000) != 0 {
                continue;
            }
            let (qx0, qy0, qx1, qy1) = q.bounds();
            if qx0 < x1 && qx1 > x0 && qy0 < y1 && qy1 > y0 {
                out.push(q);
            }
        }
    }
    out
}

/// Compute perpendicular wall/tile junction codes `(a, b)` matching `src/joints.c:update_tile_joints`.
pub fn compute_tile_joints(world: &SimWorld, p: &Part) -> (i32, i32) {
    let mut a = 0;
    let mut b = 0;
    if p.size.1 != 16 {
        let nb = find_neighbors_in(world, p.id, p.pos.0, p.pos.1 - 16, p.pos.0 + 16, p.pos.1);
        for q in nb {
            if q.size.1 == 16 && uses_tile_joints(q.part_type) {
                a = if q.pos.0 == p.pos.0 {
                    7
                } else if q.pos.0 + q.size.0 == p.pos.0 + p.size.0 {
                    9
                } else {
                    8
                };
                break;
            }
        }
        let nb = find_neighbors_in(
            world,
            p.id,
            p.pos.0,
            p.pos.1 + p.size.1,
            p.pos.0 + 16,
            p.pos.1 + p.size.1 + 16,
        );
        for q in nb {
            if q.size.1 == 16 && uses_tile_joints(q.part_type) {
                b = if q.pos.0 == p.pos.0 {
                    10
                } else if q.pos.0 + q.size.0 == p.pos.0 + p.size.0 {
                    12
                } else {
                    11
                };
                break;
            }
        }
    } else {
        let nb = find_neighbors_in(world, p.id, p.pos.0 - 16, p.pos.1, p.pos.0, p.pos.1 + 16);
        for q in nb {
            if q.size.1 != 16 && uses_tile_joints(q.part_type) {
                a = if q.pos.1 == p.pos.1 {
                    1
                } else if q.pos.1 + q.size.1 == p.pos.1 + p.size.1 {
                    5
                } else {
                    3
                };
                break;
            }
        }
        let nb = find_neighbors_in(
            world,
            p.id,
            p.pos.0 + p.size.0,
            p.pos.1,
            p.pos.0 + p.size.0 + 16,
            p.pos.1 + 16,
        );
        for q in nb {
            if q.size.1 != 16 && uses_tile_joints(q.part_type) {
                b = if q.pos.1 == p.pos.1 {
                    2
                } else if q.pos.1 + q.size.1 == p.pos.1 + p.size.1 {
                    6
                } else {
                    4
                };
                break;
            }
        }
    }
    (a, b)
}

/// Compute 32px pool/wall corner codes `(a, b)` for type `118` matching `src/corners.c:update_corners`.
pub fn compute_corners(world: &SimWorld, p: &Part) -> (i32, i32) {
    let mut a = 0;
    let mut b = 0;
    let flip = (p.flags2 & 0x30) != 0;
    if p.size.0 == 32 {
        let nb = find_neighbors_in(world, p.id, p.pos.0, p.pos.1 - 16, p.pos.0 + 16, p.pos.1);
        for q in nb {
            if q.part_type == 118 && q.size.1 == 32 && q.pos.1 == p.pos.1 - 32 {
                let other = (q.flags2 & 0x30) != 0;
                if !flip && !other && q.pos.0 == p.pos.0 {
                    a = 7;
                    break;
                } else if flip && !other && q.pos.0 + q.size.0 == p.pos.0 + p.size.0 {
                    a = 9;
                    break;
                }
            }
        }
        let nb = find_neighbors_in(
            world,
            p.id,
            p.pos.0,
            p.pos.1 + p.size.1,
            p.pos.0 + 16,
            p.pos.1 + p.size.1 + 16,
        );
        for q in nb {
            if q.part_type == 118 && q.size.1 == 32 && q.pos.1 == p.pos.1 + p.size.1 {
                let other = (q.flags2 & 0x30) != 0;
                if !flip && other && q.pos.0 == p.pos.0 {
                    b = 10;
                    break;
                } else if flip && other && q.pos.0 + q.size.0 == p.pos.0 + p.size.0 {
                    b = 12;
                    break;
                }
            }
        }
    } else if p.size.1 == 32 {
        let nb = find_neighbors_in(world, p.id, p.pos.0 - 16, p.pos.1, p.pos.0, p.pos.1 + 16);
        for q in nb {
            if q.part_type == 118 && q.size.0 == 32 && q.pos.0 == p.pos.0 - 32 {
                let other = (q.flags2 & 0x30) != 0;
                if !flip && !other && q.pos.1 == p.pos.1 {
                    a = 1;
                    break;
                } else if flip && !other && q.pos.1 + q.size.1 == p.pos.1 + p.size.1 {
                    a = 5;
                    break;
                }
            }
        }
        let nb = find_neighbors_in(
            world,
            p.id,
            p.pos.0 + p.size.0,
            p.pos.1,
            p.pos.0 + p.size.0 + 16,
            p.pos.1 + 16,
        );
        for q in nb {
            if q.part_type == 118 && q.size.0 == 32 && q.pos.0 == p.pos.0 + p.size.0 {
                let other = (q.flags2 & 0x30) != 0;
                if !flip && other && q.pos.1 == p.pos.1 {
                    b = 2;
                    break;
                } else if flip && other && q.pos.1 + q.size.1 == p.pos.1 + p.size.1 {
                    b = 6;
                    break;
                }
            }
        }
    }
    (a, b)
}

/// Dispatch junction & corner drawing for all static `flags3 & 0x2000` parts (`src/interact.c`, `src/nearby.c`).
pub fn draw_all_junctions(
    fb: &mut Framebuffer,
    world: &SimWorld,
    anims: &HashMap<u16, AnimAsset>,
    bitmaps: &HashMap<String, BitmapAsset>,
    origin_x: i32,
    origin_y: i32,
) {
    for &id in &world.static_ids {
        let Some(p) = world.part(id) else { continue };
        if (p.flags2 & 0x2000) != 0 || (p.flags3 & 0x2000) == 0 {
            continue;
        }
        let Some(anim) = anims.get(&p.part_type) else { continue };
        if uses_tile_joints(p.part_type) {
            let Some(base) = find_joint_base(anim) else { continue };
            let (ja, jb) = compute_tile_joints(world, p);
            if ja > 0 {
                let mut x = p.pos.0 - origin_x;
                let mut y = p.pos.1 - origin_y;
                match ja {
                    1 | 3 | 5 => x -= 16,
                    7 | 8 | 9 => y -= 16,
                    _ => {}
                }
                let fi = (base + ja as usize - 1).min(anim.count().saturating_sub(1));
                fb.draw_anim(anim, bitmaps, fi, x, y, 0, false);
            }
            if jb > 0 {
                let mut x = p.pos.0 - origin_x;
                let mut y = p.pos.1 - origin_y;
                match jb {
                    2 | 4 | 6 => x += p.size.0,
                    10 | 11 | 12 => y += p.size.1,
                    _ => {}
                }
                let fi = (base + jb as usize - 1).min(anim.count().saturating_sub(1));
                fb.draw_anim(anim, bitmaps, fi, x, y, 0, false);
            }
        } else if p.part_type == 118 {
            let frame = anim.anim_start(3).max(0) as usize;
            if frame >= anim.count() {
                continue;
            }
            let (ca, cb) = compute_corners(world, p);
            if ca > 0 {
                let mut x = p.pos.0 - origin_x;
                let mut y = p.pos.1 - origin_y;
                let flip = match ca {
                    1 => { x -= 32; 0 }
                    5 => { x -= 32; 1 }
                    7 => { y -= 32; 0 }
                    9 => { y -= 32; x += 16; 2 }
                    _ => 0,
                };
                fb.draw_anim(anim, bitmaps, frame, x, y, flip, false);
            }
            if cb > 0 {
                let mut x = p.pos.0 - origin_x;
                let mut y = p.pos.1 - origin_y;
                let flip = match cb {
                    2 => { x += p.size.0 + 16; 2 }
                    6 => { x += p.size.0 + 16; 3 }
                    10 => { y += p.size.1; 1 }
                    12 => { y += p.size.1; x += 16; 3 }
                    _ => 0,
                };
                fb.draw_anim(anim, bitmaps, frame, x, y, flip, false);
            }
        }
    }
}
