/* 1562:1A33. Subdivide lines and curved ropes into dirty rectangles. */
#include "field.h"

extern int line_depth;

void mark_screen(int flags)
{
    Rect r;
    r.x = r.y = 0;
    r.w = screen_width;
    r.h = screen_height;
    reset_clip();
    if (flags & 1)
        redraw_rect(&r, 1);
    if (flags & 2)
        redraw_rect(&r, 2);
}

void mark_line(Point *a, Point *b, int delay)
{
    Point lo, hi, mid, size;
    int dx, dy;

    if (a->x < b->x) {
        lo.x = a->x;
        hi.x = b->x;
    } else {
        lo.x = b->x;
        hi.x = a->x;
    }
    if (a->y < b->y) {
        lo.y = a->y;
        hi.y = b->y;
    } else {
        lo.y = b->y;
        hi.y = a->y;
    }
    dx = hi.x - lo.x < hi.y - lo.y;
    dy = !dx;
    lo.x -= dx;
    hi.x += dx;
    lo.y -= dy;
    hi.y += dy;
    size.x = hi.x - lo.x + 1;
    size.y = hi.y - lo.y + 1;
    if (size.x <= 16 || size.y <= 16 || line_depth >= 2)
        mark_area(&lo, &size, delay);
    else {
        line_depth++;
        lo = *a;
        hi = *b;
        mid.x = lo.x + (hi.x - lo.x) / 2;
        mid.y = lo.y + (hi.y - lo.y) / 2;
        mark_line(&lo, &mid, delay);
        mark_line(&mid, &hi, delay);
        lo.x = mid.x + (lo.x - mid.x) / 4;
        lo.y = mid.y + (lo.y - mid.y) / 4;
        mid.x = mid.x + (hi.x - mid.x) / 4;
        mid.y = mid.y + (hi.y - mid.y) / 4;
        mark_line(&lo, &mid, delay);
        line_depth--;
    }
}

void mark_rope_span(Point *a, Point *b, int delay, int slack)
{
    Point prev, next;
    int bits;
    long ax, ay, bx, by, x, y;
    long x0, x1, x2, y0, y1, y2, i, steps, shift;

    if (slack <= 4) {
        mark_line(a, b, delay);
        return;
    }
    bits = 4;
    x0 = a->x;
    x2 = b->x;
    x1 = (x0 + x2) >> 1;
    y0 = a->y;
    y2 = b->y;
    y1 = ((y0 + y2) >> 1) + slack;
    ax = x2 + x0 - 2 * x1;
    ay = y2 + y0 - 2 * y1;
    bx = (x1 - x0) << (bits + 1);
    by = (y1 - y0) << (bits + 1);
    shift = bits * 2;
    x = x0 << shift;
    y = y0 << shift;
    steps = 1 << bits;
    prev.x = x >> shift;
    prev.y = y >> shift;
    for (i = 0; i <= steps; i++) {
        next.x = x >> shift;
        next.y = y >> shift;
        if (prev.x != next.x || prev.y != next.y) {
            mark_line(&prev, &next, delay);
            prev.x = next.x;
            prev.y = next.y;
        }
        x += ax * (2 * i + 1) + bx;
        y += ay * (2 * i + 1) + by;
    }
}

void mark_area(Point *pos, Point *size, int delay)
{
    Rect r;
    int x1, y1, x2, y2;

    x1 = pos->x;
    y1 = pos->y;
    x2 = x1 + size->x - 1;
    y2 = y1 + size->y - 1;
    r.x = x1;
    r.y = y1;
    r.w = x2 - x1 + 1;
    r.h = y2 - y1 + 1;
    redraw_rect(&r, delay);
}

void redraw_rect(Rect far *rect, int delay)
{
    Region *r, *p, *next, *end, *stop, *prev;
    unsigned separate, combined;
    int left, right, top, bottom;

    if (!free_regions && !init_regions(50))
        return;
    if (delay <= 0)
        return;
    if (rect->w < 0) {
        rect->x += rect->w;
        rect->w = -rect->w;
    }
    if (rect->h < 0) {
        rect->y += rect->h;
        rect->h = -rect->h;
    }
    r = free_regions;
    free_regions = free_regions->next;
    r->delay = delay;
    r->left = rect->x;
    r->top = rect->y;
    r->right = rect->x + rect->w - 1;
    r->bottom = rect->y + rect->h - 1;
    if (port_enabled) {
        if (r->left < port_left) r->left = port_left;
        if (r->right > port_right) r->right = port_right;
        if (r->top < port_top) r->top = port_top;
        if (r->bottom > port_bottom) r->bottom = port_bottom;
    }
    r->left &= ~7;
    r->right |= 7;
    if (r->left > r->right || r->top > r->bottom) {
        r->next = free_regions;
        free_regions = r;
        return;
    }
    regions_changed = 1;
    r->area = ((r->right - r->left) / 8) * (r->bottom - r->top);
    p = regions;
    stop = end = 0;
    prev = 0;
    while (p != end) {
        end = stop;
        next = p->next;
        if (p->delay == r->delay) {
            separate = p->area + r->area;
            left = p->left < r->left ? p->left : r->left;
            right = p->right > r->right ? p->right : r->right;
            top = p->top < r->top ? p->top : r->top;
            bottom = p->bottom > r->bottom ? p->bottom : r->bottom;
            combined = ((right - left) / 8) * (bottom - top);
            if (separate + 20 >= combined) {
                r->left = left;
                r->top = top;
                r->right = right;
                r->bottom = bottom;
                r->area = combined;
                if (prev)
                    prev->next = next;
                else
                    regions = next;
                p->next = free_regions;
                free_regions = p;
                p = end = prev;
                stop = next;
            }
        }
        prev = p;
        p = next;
        if (!p && end) {
            p = regions;
            prev = 0;
        }
    }
    r->next = regions;
    regions = r;
}
