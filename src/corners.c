/* 1562:4157. Type 118 uses 32-pixel corners with flipped artwork. */
#include "field.h"

int update_corners(PartPtr p)
{
    PartPtr q;
    int a = 0, b = 0, flip, other;

    flip = (p->flags2 & 0x30) != 0;
    if (p->size.x == 32) {
        collect_neighbors(p, 0x2000, 0, 16, -16, 0);
        for (q = p->effect_next; q && !a; q = q->effect_next) {
            if (q->type == 118 && q->size.y == 32 && q->position.y == p->position.y - 32) {
                other = (q->flags2 & 0x30) != 0;
                if (!flip && !other && q->position.x == p->position.x)
                    a = 7;
                else if (flip && !other &&
                         q->position.x + q->size.x == p->position.x + p->size.x)
                    a = 9;
            }
        }
        collect_neighbors(p, 0x2000, 0, 16, p->size.y, p->size.y + 16);
        for (q = p->effect_next; q && !b; q = q->effect_next) {
            if (q->type == 118 && q->size.y == 32 && q->position.y == p->position.y + p->size.y) {
                other = (q->flags2 & 0x30) != 0;
                if (!flip && other && q->position.x == p->position.x)
                    b = 10;
                else if (flip && other &&
                         q->position.x + q->size.x == p->position.x + p->size.x)
                    b = 12;
            }
        }
    } else if (p->size.y == 32) {
        collect_neighbors(p, 0x2000, -16, 0, 0, 16);
        for (q = p->effect_next; q && !a; q = q->effect_next) {
            if (q->type == 118 && q->size.x == 32 && q->position.x == p->position.x - 32) {
                other = (q->flags2 & 0x30) != 0;
                if (!flip && !other && q->position.y == p->position.y)
                    a = 1;
                else if (flip && !other &&
                         q->position.y + q->size.y == p->position.y + p->size.y)
                    a = 5;
            }
        }
        collect_neighbors(p, 0x2000, p->size.x, p->size.x + 16, 0, 16);
        for (q = p->effect_next; q && !b; q = q->effect_next) {
            if (q->type == 118 && q->size.x == 32 && q->position.x == p->position.x + p->size.x) {
                other = (q->flags2 & 0x30) != 0;
                if (!flip && other && q->position.y == p->position.y)
                    b = 2;
                else if (flip && other &&
                         q->position.y + q->size.y == p->position.y + p->size.y)
                    b = 6;
            }
        }
    }
    if (p->span_a[0] != a || p->span_b[0] != b) {
        mark_joints(p, 1);
        mark_joints(p, 2);
        p->span_a[0] = a;
        p->span_b[0] = b;
        mark_joints(p, 1);
        mark_joints(p, 2);
    }
    p->span_a[0] = a;
    p->span_b[0] = b;
    return a || b;
}

void draw_corners(PartPtr p)
{
    Rect r;
    int joint, anim, frame, x, y, flip;
    anim = part_anims[p->type];
    frame = anim_start(anim, 3);
    if (p->span_a[0]) {
        joint = p->span_a[0];
        x = p->position.x - origin_x;
        y = p->position.y - origin_y;
        switch (joint) {
        case 1: x -= 32; flip = 0; break;
        case 5: x -= 32; flip = 1; break;
        case 7: y -= 32; flip = 0; break;
        case 9: y -= 32; x += 16; flip = 2; break;
        }
        draw_joint(anim, frame, x, y, flip);
        if (level_number > 5000) {
            anim_bounds(anim, frame, &r);
            mouse_bounds(x + r.x, y + r.y, r.w, r.h, 0);
        }
    }
    if (p->span_b[0]) {
        joint = p->span_b[0];
        x = p->position.x - origin_x;
        y = p->position.y - origin_y;
        switch (joint) {
        case 2: x += p->size.x + 16; flip = 2; break;
        case 6: x += p->size.x + 16; flip = 3; break;
        case 10: y += p->size.y; flip = 1; break;
        case 12: y += p->size.y; x += 16; flip = 3; break;
        }
        draw_joint(anim, frame, x, y, flip);
        if (level_number > 5000) {
            anim_bounds(anim, frame, &r);
            mouse_bounds(x + r.x, y + r.y, r.w, r.h, 0);
        }
    }
}

#define CORNER_A(xpos, ypos) \
    switch (joint) { \
    case 1: case 5: xpos -= 32; break; \
    case 7: case 9: ypos -= 32; break; \
    }

#define CORNER_B(xpos, ypos) \
    switch (joint) { \
    case 2: case 6: xpos += p->size.x; break; \
    case 10: case 12: ypos += p->size.y; break; \
    }

void mark_selected_corners(PartPtr p)
{
    int joint, anim, frame, x, y;
    Rect r;
    anim = part_anims[p->type];
    frame = anim_start(anim, 3);
    if (p->span_a[0]) {
        joint = p->span_a[0];
        x = p->position.x - origin_x;
        y = p->position.y - origin_y;
        CORNER_A(x, y)
        anim_bounds(anim, frame, &r);
        r.x += x;
        r.y += y;
        redraw_rect(&r, 2);
    }
    if (p->span_b[0]) {
        joint = p->span_b[0];
        x = p->position.x - origin_x;
        y = p->position.y - origin_y;
        CORNER_B(x, y)
        anim_bounds(anim, frame, &r);
        r.x += x;
        r.y += y;
        redraw_rect(&r, 2);
    }
}

int corners_hit(PartPtr p, Region *region)
{
    int joint, anim;
    Rect r;
    int frame;
    anim = part_anims[p->type];
    frame = anim_start(anim, 3);
    if (p->span_a[0]) {
        joint = p->span_a[0];
        anim_bounds(anim, frame, &r);
        r.x += p->position.x - origin_x;
        r.y += p->position.y - origin_y;
        CORNER_A(r.x, r.y)
        if (hits_region(&r, region))
            return 1;
    }
    if (p->span_b[0]) {
        joint = p->span_b[0];
        anim_bounds(anim, frame, &r);
        r.x += p->position.x - origin_x;
        r.y += p->position.y - origin_y;
        CORNER_B(r.x, r.y)
        if (hits_region(&r, region))
            return 1;
    }
    return 0;
}

void mark_corners(PartPtr p, int delay)
{
    int joint, anim;
    Rect r;
    int frame;
    anim = part_anims[p->type];
    frame = anim_start(anim, 3);
    if (p->span_a[0]) {
        joint = p->span_a[0];
        anim_bounds(anim, frame, &r);
        r.x += p->position.x - origin_x;
        r.y += p->position.y - origin_y;
        CORNER_A(r.x, r.y)
        redraw_rect(&r, delay);
    }
    if (p->span_b[0]) {
        joint = p->span_b[0];
        anim_bounds(anim, frame, &r);
        r.x += p->position.x - origin_x;
        r.y += p->position.y - origin_y;
        CORNER_B(r.x, r.y)
        redraw_rect(&r, delay);
    }
}
