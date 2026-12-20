/* 1562:3809. Find perpendicular neighbors and draw their junctions. */
#include "field.h"

void collect_neighbors(PartPtr, unsigned, int, int, int, int);
void draw_joint(int, int, int, int, int);
int hits_region(Rect far *, Region *);

int update_tile_joints(PartPtr p)
{
    int a = 0, b = 0;
    PartPtr q;

    if (p->size.y != 16) {
        collect_neighbors(p, 0x2000, 0, 16, -16, 0);
        for (q = p->effect_next; q && !a; q = q->effect_next) {
            if (q->size.y == 16 && uses_tile_joints(q)) {
                if (q->position.x == p->position.x)
                    a = 7;
                else if (q->position.x + q->size.x == p->position.x + p->size.x)
                    a = 9;
                else
                    a = 8;
            }
        }
        collect_neighbors(p, 0x2000, 0, 16, p->size.y, p->size.y + 16);
        for (q = p->effect_next; q && !b; q = q->effect_next) {
            if (q->size.y == 16 && uses_tile_joints(q)) {
                if (q->position.x == p->position.x)
                    b = 10;
                else if (q->position.x + q->size.x == p->position.x + p->size.x)
                    b = 12;
                else
                    b = 11;
            }
        }
    } else if (p->size.y == 16) {
        collect_neighbors(p, 0x2000, -16, 0, 0, 16);
        for (q = p->effect_next; q && !a; q = q->effect_next) {
            if (q->size.y != 16 && uses_tile_joints(q)) {
                if (q->position.y == p->position.y)
                    a = 1;
                else if (q->position.y + q->size.y == p->position.y + p->size.y)
                    a = 5;
                else
                    a = 3;
            }
        }
        collect_neighbors(p, 0x2000, p->size.x, p->size.x + 16, 0, 16);
        for (q = p->effect_next; q && !b; q = q->effect_next) {
            if (q->size.y != 16 && uses_tile_joints(q)) {
                if (q->position.y == p->position.y)
                    b = 2;
                else if (q->position.y + q->size.y == p->position.y + p->size.y)
                    b = 6;
                else
                    b = 4;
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

/* The first two animation sequences contain the horizontal and vertical
   tiles. Junction frames follow them, numbered from one. */
#define FIND_JOINTS() \
    anim = part_anims[p->type]; \
    base = 0; \
    for (i = 2; i; i--) \
        while (!frame_end(anim, ++base)) { \
        }

#define OFFSET_A(xpos, ypos) \
    switch (joint) { \
    case 1: case 3: case 5: xpos -= 16; break; \
    case 7: case 8: case 9: ypos -= 16; break; \
    }

#define OFFSET_B(xpos, ypos) \
    switch (joint) { \
    case 2: case 4: case 6: xpos += p->size.x; break; \
    case 10: case 11: case 12: ypos += p->size.y; break; \
    }

void draw_tile_joints(PartPtr p)
{
    Rect r;
    int joint, anim, base, x, y, i;
    FIND_JOINTS()
    if (p->span_a[0]) {
        joint = p->span_a[0];
        x = p->position.x - origin_x;
        y = p->position.y - origin_y;
        OFFSET_A(x, y)
        draw_joint(anim, base + joint - 1, x, y, 0);
        if (level_number > 5000) {
            anim_bounds(anim, base + joint - 1, &r);
            mouse_bounds(x + r.x, y + r.y, r.w, r.h, 0);
        }
    }
    if (p->span_b[0]) {
        joint = p->span_b[0];
        x = p->position.x - origin_x;
        y = p->position.y - origin_y;
        OFFSET_B(x, y)
        draw_joint(anim, base + joint - 1, x, y, 0);
        if (level_number > 5000) {
            anim_bounds(anim, base + joint - 1, &r);
            mouse_bounds(x + r.x, y + r.y, r.w, r.h, 0);
        }
    }
}

void mark_selected_tiles(PartPtr p)
{
    int i, base, joint, anim, x, y;
    Rect r;
    FIND_JOINTS()
    if (p->span_a[0]) {
        joint = p->span_a[0];
        x = p->position.x - origin_x;
        y = p->position.y - origin_y;
        OFFSET_A(x, y)
        anim_bounds(anim, base + joint - 1, &r);
        r.x += x;
        r.y += y;
        redraw_rect(&r, 2);
    }
    if (p->span_b[0]) {
        joint = p->span_b[0];
        x = p->position.x - origin_x;
        y = p->position.y - origin_y;
        OFFSET_B(x, y)
        anim_bounds(anim, base + joint - 1, &r);
        r.x += x;
        r.y += y;
        redraw_rect(&r, 2);
    }
}

int tile_joints_hit(PartPtr p, Region *region)
{
    int i, base, joint, anim;
    Rect r;
    FIND_JOINTS()
    if (p->span_a[0]) {
        joint = p->span_a[0];
        anim_bounds(anim, base + joint - 1, &r);
        r.x += p->position.x - origin_x;
        r.y += p->position.y - origin_y;
        OFFSET_A(r.x, r.y)
        if (hits_region(&r, region))
            return 1;
    }
    if (p->span_b[0]) {
        joint = p->span_b[0];
        anim_bounds(anim, base + joint - 1, &r);
        r.x += p->position.x - origin_x;
        r.y += p->position.y - origin_y;
        OFFSET_B(r.x, r.y)
        if (hits_region(&r, region))
            return 1;
    }
    return 0;
}

void mark_tile_joints(PartPtr p, int delay)
{
    int i, base, joint, anim;
    Rect r;
    FIND_JOINTS()
    if (p->span_a[0]) {
        joint = p->span_a[0];
        anim_bounds(anim, base + joint - 1, &r);
        r.x += p->position.x - origin_x;
        r.y += p->position.y - origin_y;
        OFFSET_A(r.x, r.y)
        redraw_rect(&r, delay);
    }
    if (p->span_b[0]) {
        joint = p->span_b[0];
        anim_bounds(anim, base + joint - 1, &r);
        r.x += p->position.x - origin_x;
        r.y += p->position.y - origin_y;
        OFFSET_B(r.x, r.y)
        redraw_rect(&r, delay);
    }
}

int hits_region(Rect far *r, Region *region)
{
    int left, right, top, bottom;
    if (r->w > 0) {
        left = r->x;
        right = r->x + r->w;
    } else {
        left = r->x + r->w;
        right = r->x;
    }
    if (r->h > 0) {
        top = r->y;
        bottom = r->y + r->h;
    } else {
        top = r->y + r->h;
        bottom = r->y;
    }
    return region->left < right && region->right >= left &&
           region->top < bottom && region->bottom >= top;
}
