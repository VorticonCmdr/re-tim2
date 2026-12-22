use super::framebuffer::Framebuffer;
use crate::res::anim::AnimAsset;
use crate::res::bitmap::BitmapAsset;
use crate::sim::belts_ropes::rope_segments;
use crate::sim::part::{Part, PartId};
use crate::sim::part_defs::part_desc;
use crate::sim::part_defs_table::DrawKind;
use crate::sim::world::SimWorld;
use std::collections::HashMap;

/// Render all visible parts in the 9 DOS depth layers (8 down to 0).
/// Ported from `src/render.c` and `src/sprites.c`.
#[allow(clippy::too_many_arguments)]
pub fn render_world(
    fb: &mut Framebuffer,
    world: &SimWorld,
    anims: &HashMap<u16, AnimAsset>,
    bitmaps: &HashMap<String, BitmapAsset>,
    origin_x: i32,
    origin_y: i32,
    selected: Option<PartId>,
    invalid_selected: bool,
    show_goals: bool,
) {
    let mut layers: [Vec<PartId>; 9] = Default::default();
    for &id in world.static_ids.iter().chain(world.dynamic_ids.iter()) {
        if let Some(p) = world.part(id) {
            if (p.flags2 & 0x2000) != 0 || (p.flags3 & 0x4000) != 0 {
                continue;
            }
            if !world.show_background && (p.flags3 & 0x1000) != 0 {
                continue;
            }
            let desc = part_desc(p.part_type);
            for &l in &desc.layers {
                if l < 9 {
                    layers[l as usize].push(id);
                }
            }
        }
    }

    for layer in (0..9).rev() {
        for &id in &layers[layer] {
            if let Some(p) = world.part(id) {
                draw_part(fb, world, p, layer as u8, anims, bitmaps, origin_x, origin_y);
            }
        }
    }

    // Draw wall/pool/tile junctions (`src/corners.c`, `src/joints.c`, `src/interact.c`).
    super::junctions::draw_all_junctions(fb, world, anims, bitmaps, origin_x, origin_y);

    // Draw lasers (`91..93`, `95`) on top of sprites for clear visibility.
    for &id in &world.static_ids {
        if let Some(p) = world.part(id) {
            if matches!(p.part_type, 91 | 92 | 93 | 95) && !p.beam_path.is_empty() {
                let color = match p.part_type {
                    91 => 12,
                    92 => 10,
                    93 => 9,
                    _ => {
                        const BC: [u8; 8] = [0, 9, 10, 11, 12, 1, 14, 15];
                        BC[(p.state as usize).min(7)]
                    }
                };
                for win in p.beam_path.windows(2) {
                    fb.video_line(
                        win[0].0 - origin_x,
                        win[0].1 - origin_y,
                        win[1].0 - origin_x,
                        win[1].1 - origin_y,
                        color,
                    );
                }
            }
        }
    }

    // Subtle dashed goal area hint when toggled.
    if show_goals && world.goals_enabled != 0 {
        for g in &world.goals {
            if g.part_id.is_some() && g.w > 0 && g.h > 0 {
                fb.draw_rect_outline(g.x - origin_x, g.y - origin_y, g.w, g.h, 14);
            }
        }
    }

    // Draw selection outline (never on locked parts).
    if let Some(sel_id) = selected {
        if let Some(p) = world.part(sel_id) {
            if (p.flags & 0x8000) == 0 {
                let (bx, by, w, h) = crate::sim::belts_ropes::part_selection_bounds(world, p);
                let x = bx - origin_x;
                let y = by - origin_y;
                if invalid_selected {
                    fb.video_line(x, y + 1, x + w - 1, y + h - 1, 0);
                    fb.video_line(x, y + h - 1, x + w - 1, y + 1, 0);
                    fb.video_line(x, y, x + w - 1, y + h - 2, 12);
                    fb.video_line(x, y + h - 2, x + w - 1, y, 12);
                    fb.draw_border_style(x, y, w, h, 2);
                } else {
                    fb.draw_marching_border(x, y, w, h, world.run_frames as i32, 0);
                }
                // Highlight paired Remote Control (22) <-> RC Explosives (55) partner (`src/redraw.c:130-132`).
                if matches!(p.part_type, 22 | 55) {
                    if let Some(partner_id) = p.links[1] {
                        if let Some(partner) = world.part(partner_id) {
                            if (partner.flags2 & 0x2000) == 0 {
                                let (px, py, pw, ph) =
                                    crate::sim::belts_ropes::part_selection_bounds(world, partner);
                                fb.draw_border_style(px - origin_x, py - origin_y, pw, ph, 0);
                            }
                        }
                    }
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_part(
    fb: &mut Framebuffer,
    world: &SimWorld,
    p: &Part,
    layer: u8,
    anims: &HashMap<u16, AnimAsset>,
    bitmaps: &HashMap<String, BitmapAsset>,
    origin_x: i32,
    origin_y: i32,
) {
    let desc = part_desc(p.part_type);
    match desc.draw_kind {
        DrawKind::Belt => {
            if let Some(b) = &p.belt {
                if b.first.is_some() && b.last.is_some() {
                    fb.stroke_line(
                        b.ends[0].0 - origin_x,
                        b.ends[0].1 - origin_y,
                        b.ends[1].0 - origin_x,
                        b.ends[1].1 - origin_y,
                        0x84,
                    );
                    fb.stroke_line(
                        b.ends[2].0 - origin_x,
                        b.ends[2].1 - origin_y,
                        b.ends[3].0 - origin_x,
                        b.ends[3].1 - origin_y,
                        0x84,
                    );
                }
            }
        }
        DrawKind::Rope => {
            if let Some(r) = &p.ropes[0] {
                let color = if p.part_type == 10 { 0x86 } else { 0x85 };
                let segs = rope_segments(world, p.id);
                let knot_anim = anims.get(&p.part_type).filter(|a| a.count() > 0);
                for (p1, p2, curved, knot1, knot2) in segs {
                    let x1 = p1.0 - origin_x;
                    let y1 = p1.1 - origin_y;
                    let x2 = p2.0 - origin_x;
                    let y2 = p2.1 - origin_y;
                    if curved {
                        fb.draw_rope_line(x1, y1, x2, y2, r.slack.clamp(0, 32), color);
                    } else {
                        fb.stroke_line(x1, y1, x2, y2, color);
                    }
                    if let Some(anim) = knot_anim {
                        if knot1 {
                            fb.draw_anim(anim, bitmaps, 0, x1 - 8, y1 - 7, 0, false);
                        }
                        if knot2 {
                            fb.draw_anim(anim, bitmaps, 0, x2 - 8, y2 - 7, 0, false);
                        }
                    }
                }
            }
        }
        DrawKind::Tiled => {
            draw_tiled_part(fb, p, anims, bitmaps, origin_x, origin_y);
        }
        DrawKind::Special if matches!(p.part_type, 111..=113 | 121..=124) => {
            draw_tiled_backdrop(fb, p, anims, bitmaps, origin_x, origin_y);
        }
        DrawKind::Special if p.part_type == 127 => {
            let color = if p.span_a[0] == 0 {
                5
            } else {
                p.span_a[0] as u8
            };
            fb.fill_box(
                p.pos.0 - origin_x,
                p.pos.1 - origin_y,
                p.size.0.max(16),
                p.size.1.max(16),
                color,
            );
        }
        DrawKind::None => {}
        _ => {
            if desc.layers[0] != layer && desc.layers[1] != layer {
                return;
            }
            let anim = match anims.get(&p.part_type) {
                Some(a) if a.count() > 0 => a,
                _ => return,
            };

            // Two-layer special drawing (`draw_11`, `draw_17`, `draw_108`, `draw_37`, `draw_77`, `draw_71`).
            let frame_idx = match p.part_type {
                11 | 17 => {
                    if layer == 2 {
                        1.min(anim.count() - 1)
                    } else {
                        0
                    }
                }
                108 => {
                    // Leaky Bucket (`src/behavior/type108.c:draw_108`): glass/rim frame `0x5A` on layer 2.
                    if layer == 2 {
                        0x5A.min(anim.count() - 1)
                    } else {
                        (p.frame.max(0) as usize).min(anim.count() - 1)
                    }
                }
                71 => {
                    // Boxes (`src/behavior/type71.c:draw_71`): frame 4 is layer-0 only; others pair f and f+5.
                    let base = p.frame.max(0) as usize;
                    if base == 4 {
                        if layer != 0 {
                            return;
                        }
                        4.min(anim.count() - 1)
                    } else if layer == 0 {
                        (base + 5).min(anim.count() - 1)
                    } else {
                        base.min(anim.count() - 1)
                    }
                }
                37 => {
                    // Hedge Trimmers (`src/behavior/type37.c:draw_37`).
                    let fg = world.anim_start(37, 11).max(0) as usize;
                    let cur = p.frame.max(0) as usize;
                    if layer == 0 {
                        if cur < fg {
                            fg.min(anim.count() - 1)
                        } else {
                            return;
                        }
                    } else {
                        cur.min(anim.count() - 1)
                    }
                }
                77 => {
                    // Tin Snips (`src/behavior/type37.c:draw_77`).
                    let fg = world.anim_start(77, 5).max(0) as usize;
                    let cur = p.frame.max(0) as usize;
                    if layer == 0 {
                        if p.frame == 0 {
                            fg.min(anim.count() - 1)
                        } else {
                            return;
                        }
                    } else {
                        cur.min(anim.count() - 1)
                    }
                }
                _ => (p.frame.max(0) as usize).min(anim.count() - 1),
            };

            let r0 = anim.anim_bounds(0).unwrap_or((0, 0, p.size.0, p.size.1));
            let mut x = p.pos.0 - origin_x;
            let mut y = p.pos.1 - origin_y;
            let mut flip = 0u8;
            if (p.flags2 & 0x10) != 0 {
                x += p.extent.0 - r0.0 - r0.2;
                flip |= 2;
            }
            if (p.flags2 & 0x20) != 0 {
                y += p.extent.1 - r0.1 - r0.3;
                flip |= 1;
            }
            if matches!(p.part_type, 45 | 36 | 70) && (p.flags3 & 0x10) != 0 {
                let saved_b = fb.port_bottom;
                let saved_en = fb.port_enabled;
                fb.port_enabled = true;
                fb.port_bottom = (p.span_a[0] - origin_y).min(saved_b).max(fb.port_top + 1);
                fb.draw_anim(anim, bitmaps, frame_idx, x, y, flip, false);
                fb.port_bottom = saved_b;
                fb.port_enabled = saved_en;
            } else {
                fb.draw_anim(anim, bitmaps, frame_idx, x, y, flip, false);
            }
            // Magnifying Glass (`30` — `src/behavior/type30.c:draw_30`): yellow focused light beam.
            if p.part_type == 30 && world.running {
                if let Some(tid) = p.links[4] {
                    if let Some(t) = world.part(tid) {
                        let flipped = (p.flags2 & 0x10) != 0;
                        let x0 = p.pos.0 + (if flipped { -1 } else { 18 }) - origin_x;
                        let y0 = p.pos.1 + 6 - origin_y;
                        let y2 = p.pos.1 + 16 - origin_y;
                        let tx = t.pos.0 + t.contact.0 - origin_x;
                        let ty = t.pos.1 + t.contact.1 - origin_y;
                        fb.video_line(x0, y0, tx, ty, 14);
                        fb.video_line(x0, y2, tx, ty, 14);
                        fb.video_line(x0, (y0 + y2) / 2, tx, ty, 14);
                    }
                }
            }
        }
    }
}

/// Ported from `src/behavior/type121.c:draw_121` (also used for 111..113, 122..124).
fn draw_tiled_backdrop(
    fb: &mut Framebuffer,
    p: &Part,
    anims: &HashMap<u16, AnimAsset>,
    bitmaps: &HashMap<String, BitmapAsset>,
    origin_x: i32,
    origin_y: i32,
) {
    let anim = match anims.get(&p.part_type) {
        Some(a) if a.count() > 0 => a,
        _ => return,
    };
    let (_, _, tw, th) = anim.anim_bounds(0).unwrap_or((0, 0, 32, 32));
    if tw <= 0 || th <= 0 {
        return;
    }
    let sx = p.pos.0 - origin_x;
    let sy = p.pos.1 - origin_y;
    let sw = p.size.0.max(16);
    let sh = p.size.1.max(16);
    let (sl, st, sr, sb, sen) = (
        fb.port_left,
        fb.port_top,
        fb.port_right,
        fb.port_bottom,
        fb.port_enabled,
    );
    let cl = if sen { sx.max(sl) } else { sx };
    let ct = if sen { sy.max(st) } else { sy };
    let cr = if sen { (sx + sw - 1).min(sr) } else { sx + sw - 1 };
    let cb = if sen { (sy + sh - 1).min(sb) } else { sy + sh - 1 };
    if cl <= cr && ct <= cb {
        fb.set_clip(cl, ct, cr, cb);
        let mut yy = sy;
        while yy < sy + sh {
            let mut xx = sx;
            while xx < sx + sw {
                fb.draw_anim(anim, bitmaps, 0, xx, yy, 0, false);
                xx += tw;
            }
            yy += th;
        }
    }
    fb.port_left = sl;
    fb.port_top = st;
    fb.port_right = sr;
    fb.port_bottom = sb;
    fb.port_enabled = sen;
}

/// Ported from `src/sprites.c:draw_tiled_part`.
fn draw_tiled_part(
    fb: &mut Framebuffer,
    p: &Part,
    anims: &HashMap<u16, AnimAsset>,
    bitmaps: &HashMap<String, BitmapAsset>,
    origin_x: i32,
    origin_y: i32,
) {
    let anim = match anims.get(&p.part_type) {
        Some(a) if a.count() > 0 => a,
        _ => return,
    };
    let mut x = p.pos.0 - origin_x;
    let y = p.pos.1 - origin_y;
    let mut flip = 0u8;
    if (p.flags2 & 0x30) != 0 {
        flip = if p.size.0 >= p.size.1 { 1 } else { 2 };
    }

    let (start, frames, dx, dy, count) = if p.size.0 >= p.size.1 {
        let mut fc = 1usize;
        while fc < anim.count() && anim.frame_end(fc as i32) == 0 {
            fc += 1;
        }
        let r = anim.anim_bounds(0).unwrap_or((0, 0, 16, 16));
        if r.2 <= 0 {
            return;
        }
        let cnt = (p.size.0 / r.2).max(1) as usize;
        (0usize, fc.max(1), r.2, 0i32, cnt)
    } else {
        let mut st = 1usize;
        while st < anim.count() && anim.frame_end(st as i32) == 0 {
            st += 1;
        }
        if st >= anim.count() {
            st = 0;
        }
        let mut fc = 1usize;
        while st + fc < anim.count() && anim.frame_end((st + fc) as i32) == 0 {
            fc += 1;
        }
        let r = anim.anim_bounds(st).unwrap_or((0, 0, 16, 16));
        if r.3 <= 0 {
            return;
        }
        if p.part_type == 118 && flip != 0 {
            x += r.2 - 16;
        }
        let cnt = (p.size.1 / r.3).max(1) as usize;
        (st, fc.max(1), 0i32, r.3, cnt)
    };

    let mut cx = x;
    let mut cy = y;
    for i in 0..count {
        let fi = if i == 0 {
            start
        } else if i == count - 1 {
            start + frames - 1
        } else if frames > 2 {
            start + ((i - 1) % (frames - 2)) + 1
        } else {
            start
        };
        let fi = fi.min(anim.count() - 1);
        fb.draw_anim(anim, bitmaps, fi, cx, cy, flip, false);
        cx += dx;
        cy += dy;
    }
}
