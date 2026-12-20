/* 1562:263B. Curve rasterization, connections and sprite callbacks. */
#include "field.h"

extern Region *cleared_regions;
extern unsigned render_flags;
extern int part_anims[];
void stroke_line(int, int, int, int);
int rope_slack(PartPtr, Rope *, int);
void draw_anim(int, int, int, int, int);
int frame_end(int, int);
void anim_bounds(int, int, Rect far *);
int __abs__(int);
#define abs __abs__

void stroke_curve(int color, int bits, long x0, long x1, long x2,
                  long y0, long y1, long y2)
{
    int x1p, y1p, x2p, y2p;
    long ax, ay, bx, by, x, y, i, steps, shift;

    pen_color = color;
    ax = x2 + x0 - 2 * x1;
    ay = y2 + y0 - 2 * y1;
    bx = (x1 - x0) << (bits + 1);
    by = (y1 - y0) << (bits + 1);
    shift = bits * 2;
    x = x0 << shift;
    y = y0 << shift;
    steps = 1 << bits;
    x1p = x >> shift;
    y1p = y >> shift;
    for (i = 0; i <= steps; i++) {
        x2p = x >> shift;
        y2p = y >> shift;
        if (x1p != x2p || y1p != y2p) {
            stroke_line(x1p, y1p, x2p, y2p);
            x1p = x2p;
            y1p = y2p;
        }
        x += ax * (2 * i + 1) + bx;
        y += ay * (2 * i + 1) + by;
    }
}

void draw_line(int x1, int y1, int x2, int y2, int slack)
{
    int mx, my;

    if (slack > 4) {
        mx = (x1 + x2) >> 1;
        my = ((y1 + y2) >> 1) + slack;
        stroke_curve(pen_color, 4, x1, mx, x2, y1, my, y2);
    } else
        stroke_line(x1, y1, x2, y2);
}

void stroke_line(int x1, int y1, int x2, int y2)
{
    int saved, light, center, dark;
    saved = pen_color;
    switch (pen_color) {
    case 0x86: light = 6; center = 14; dark = 13; break;
    case 0x85: light = 8; center = 7; dark = 5; break;
    case 0x84: light = 7; center = 8; dark = 5; break;
    case 0x87: light = 4; center = 12; dark = 5; break;
    case 0x88: light = 2; center = 10; dark = 5; break;
    default: light = center = dark = player_color;
    }
    if (abs(x1 - x2) < abs(y1 - y2)) {
        pen_color = light;
        video_line(x1 - 1, y1, x2 - 1, y2);
        pen_color = dark;
        video_line(x1 + 1, y1, x2 + 1, y2);
    } else {
        pen_color = light;
        video_line(x1, y1 - 1, x2, y2 - 1);
        pen_color = dark;
        video_line(x1, y1 + 1, x2, y2 + 1);
    }
    pen_color = center;
    video_line(x1, y1, x2, y2);
    pen_color = saved;
}

void draw_clipped(PartPtr p, int layer)
{
    Region *r;
    int left, top, right, bottom, x, y, w, h;

    if (p->type == 10 || p->type == 76 || p->type == 8) {
        draw_part(p, layer);
        return;
    }
    x = p->draw_pos.x - origin_x;
    y = p->draw_pos.y - origin_y;
    w = p->size.x;
    h = p->size.y;
    for (r = cleared_regions; r; r = r->next) {
        left = r->left;
        top = r->top;
        right = r->right;
        bottom = r->bottom;
        if (x >= left && x + w <= right && y >= top && y + h <= bottom) {
            use_clip();
            draw_part(p, layer);
            return;
        }
        if (x <= right && x + w >= left && y <= bottom && y + h >= top &&
            right > left && bottom >= top) {
            port_enabled = 1;
            port_left = left;
            port_right = right;
            port_top = top;
            port_bottom = bottom;
            draw_part(p, layer);
        }
    }
    use_clip();
}

void draw_part(PartPtr p, int layer)
{
    if (((render_flags & 2) || !(p->flags3 & 0x1000)) && part_types[p->type]->draw)
        part_types[p->type]->draw(p, layer);
}

void draw_belt(PartPtr p)
{
    Belt *belt = p->buffer;
    int x1, y1, x2, y2;

    if (belt->first && belt->last) {
        x1 = belt->ends[0].x - origin_x;
        y1 = belt->ends[0].y - origin_y;
        x2 = belt->ends[1].x - origin_x;
        y2 = belt->ends[1].y - origin_y;
        pen_color = 0x84;
        stroke_line(x1, y1, x2, y2);
        x1 = belt->ends[2].x - origin_x;
        y1 = belt->ends[2].y - origin_y;
        x2 = belt->ends[3].x - origin_x;
        y2 = belt->ends[3].y - origin_y;
        pen_color = 0x84;
        stroke_line(x1, y1, x2, y2);
    }
}

void draw_rope(PartPtr p)
{
    Rope *rope = p->extra;
    int x1, y1, x2, y2, curved, slack;
    PartPtr a, b;

    a = rope->first;
    if (a) {
        if ((b = a->connection.links[rope->first_slot]) == 0)
            b = rope->last;
    }
    while (a && b) {
        curved = 0;
        if (a->type == 7) {
            x1 = a->extra->ends[1].x - origin_x;
            y1 = a->extra->ends[1].y - origin_y;
        } else {
            x1 = rope->ends[0].x - origin_x;
            y1 = rope->ends[0].y - origin_y;
            curved = 1;
        }
        if (b->type == 7) {
            x2 = b->extra->ends[0].x - origin_x;
            y2 = b->extra->ends[0].y - origin_y;
        } else {
            x2 = rope->ends[1].x - origin_x;
            y2 = rope->ends[1].y - origin_y;
            curved = 1;
        }
        if (p->type == 10)
            pen_color = 0x86;
        else
            pen_color = 0x85;
        if (curved) {
            slack = rope_slack(a, rope, 3);
            draw_line(x1, y1, x2, y2, slack);
        } else
            stroke_line(x1, y1, x2, y2);
        if (a->type != 49 && a->type != 7)
            draw_anim(part_anims[p->type], 0, x1 - 8, y1 - 7, 0);
        if (b->type != 49 && b->type != 7)
            draw_anim(part_anims[p->type], 0, x2 - 8, y2 - 7, 0);
        a = b;
        if (a->type != 7)
            b = 0;
        else
            b = b->connection.links[0];
    }
}

void draw_tiled_part(PartPtr p)
{
    int frames, start, x, y, dx, dy, count, i, flip;
    Rect r;
    int anim;

    anim = part_anims[p->type];
    if (!anim)
        return;
    x = p->position.x - origin_x;
    y = p->position.y - origin_y;
    dx = dy = 0;
    flip = 0;
    if (p->flags2 & 0x30) {
        if (p->size.x >= p->size.y)
            flip = 1;
        else
            flip = 2;
    }
    if (p->size.x >= p->size.y) {
        start = 0;
        for (frames = 1; !frame_end(anim, frames); frames++) {
        }
        anim_bounds(anim, start, &r);
        dx = r.w;
        if (!dx)
            return;
        count = p->size.x / dx;
    } else {
        for (start = 1; !frame_end(anim, start); start++) {
        }
        for (frames = 1; !frame_end(anim, start + frames); frames++) {
        }
        anim_bounds(anim, start, &r);
        dy = r.h;
        if (!dy)
            return;
        count = p->size.y / dy;
        if (p->type == 118 && flip)
            x += r.w - 16;
    }
    for (i = 0; i < count; i++) {
        if (!i)
            draw_anim(anim, start, x, y, flip);
        else if (i != count - 1)
            draw_anim(anim, start + (i - 1) % (frames - 2) + 1, x, y, flip);
        else
            draw_anim(anim, start + frames - 1, x, y, flip);
        x += dx;
        y += dy;
    }
}

void draw_sprite(PartPtr p, int layer)
{
    int flip, type, x, y, bottom, frame, anim;
    PartType *desc;
    Rect r;

    type = p->type;
    frame = p->frame;
    desc = part_types[type];
    anim = part_anims[type];
    if (!anim)
        return;
    if (desc->layers[0] != layer && desc->layers[1] != layer && p != current_part)
        return;
    anim_bounds(anim, 0, &r);
    x = p->position.x - origin_x;
    y = p->position.y - origin_y;
    flip = 0;
    if (p->flags2 & 0x10) {
        x += p->extent.x - r.x - r.w;
        flip = 2;
    }
    if (p->flags2 & 0x20) {
        y += p->extent.y - r.y - r.h;
        flip |= 1;
    }
    if ((type != 45 && type != 36 && type != 70) || !(p->flags3 & 0x10))
        draw_anim(anim, frame, x, y, flip);
    else {
        bottom = port_bottom;
        port_bottom = p->span_a[0] - origin_y;
        if (port_bottom > bottom)
            port_bottom = bottom;
        else if (port_bottom < port_top)
            port_bottom = port_top + 1;
        draw_anim(anim, frame, x, y, flip);
        port_bottom = bottom;
    }
}
