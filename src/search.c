/* 1A31:4F3C. Build temporary chains for proximity and intersection queries. */
#include "sim.h"

int use_default_bounds(PartPtr);
int bounds_type_6(PartPtr);
int bounds_type_12(PartPtr);
int bounds_type_42(PartPtr);

#define GET_LIMITS(p, l, r, t, b) \
    if (use_default_bounds(p)) { \
        l = p->position.x; r = l + p->default_size.x; \
        t = p->position.y; b = t + p->default_size.y; \
    } else { \
        l = p->draw_pos.x; r = l + p->size.x; \
        t = p->draw_pos.y; b = t + p->size.y; \
    }

#define ADD_NEIGHBOR(p, q) \
    q->effect_next = p->effect_next; \
    p->effect_next = q

void find_neighbors(PartPtr p, unsigned mask, int left, int right, int top, int bottom)
{
    int l, r, t, b, ql, qr, qt, qb;
    int dx, dy, distance, low, high;
    PartPtr q;
    p->effect_next = 0;
    GET_LIMITS(p, l, r, t, b)
    for (q = first_candidate(mask); q; q = next_candidate(q, mask & 0x1000)) {
        if (p == q || (q->flags2 & 0x2000) || (q->flags3 & 0x4000)) continue;
        GET_LIMITS(q, ql, qr, qt, qb)
        dx = qr - l;
        if (dx < left) continue;
        if (dx >= 0) low = -1;
        else low = dx;
        distance = ql - r;
        if (distance > right) continue;
        if (distance <= 0) high = 1;
        else high = distance;
        if (__abs__(distance) < __abs__(dx)) dx = high;
        else dx = low;
        dy = qb - t;
        if (dy < top) continue;
        if (dy >= 0) low = -1;
        else low = dy;
        distance = qt - b;
        if (distance > bottom) continue;
        if (distance <= 0) high = 1;
        else high = distance;
        if (__abs__(distance) < __abs__(dy)) dy = high;
        else dy = low;
        ADD_NEIGHBOR(p, q);
        q->separation.x = dx;
        q->separation.y = dy;
    }
}

#undef GET_LIMITS

int use_default_bounds(PartPtr p)
{
    int result;
    switch (p->type) {
    case 6: result = bounds_type_6(p); break;
    case 12: result = bounds_type_12(p); break;
    case 42: result = bounds_type_42(p); break;
    default: result = 0;
    }
    return result;
}

void find_in_box(PartPtr p, unsigned mask, int left, int right, int top, int bottom)
{
    int l, r, t, b;
    PartPtr q;
    p->effect_next = 0;
    left += p->position.x;
    right += p->position.x;
    top += p->position.y;
    bottom += p->position.y;
    for (q = first_candidate(mask); q; q = next_candidate(q, mask & 0x1000)) {
        if (p == q || (q->flags2 & 0x2000) || (q->flags3 & 0x4000)) continue;
        l = q->position.x;
        r = l + q->default_size.x;
        t = q->position.y;
        b = t + q->default_size.y;
        if (l < right && r > left && t < bottom && b > top) {
            ADD_NEIGHBOR(p, q);
        }
    }
}

void find_on_line(PartPtr p, unsigned mask, Edge *line)
{
    int i, x, nx, first_x, y, ny, first_y;
    Edge edge;
    Point intersection;
    PartPtr q;
    Vertex *v;
    p->effect_next = 0;
    for (q = first_candidate(mask); q; q = next_candidate(q, mask & 0x1000)) {
        i = 1;
        if (q->storage) {
            v = q->storage;
            first_x = x = q->position.x + v->x;
            first_y = y = q->position.y + v->y;
            nx = q->position.x + v[1].x;
            ny = q->position.y + v[1].y;
        }
        /* The original tests SI even if the first candidate has no
           vertices. Subsequent iterations leave this loop with SI zero. */
        while (v) {
            edge.x1 = x - p->position.x;
            edge.y1 = y - p->position.y;
            edge.x2 = nx - p->position.x;
            edge.y2 = ny - p->position.y;
            if (intersect_edges(line, &edge, &intersection)) {
                ADD_NEIGHBOR(p, q);
                i = q->vertex_count;
            }
            i++;
            if (i > q->vertex_count) v = 0;
            else {
                v++;
                x = nx;
                y = ny;
                if (i == q->vertex_count) {
                    nx = first_x;
                    ny = first_y;
                } else {
                    nx = q->position.x + v[1].x;
                    ny = q->position.y + v[1].y;
                }
            }
        }
    }
}

void find_contacts(PartPtr p, int left, int right, int top, int bottom)
{
    int x, y;
    PartPtr q;
    p->effect_next = 0;
    left += p->position.x;
    right += p->position.x;
    top += p->position.y;
    bottom += p->position.y;
    for (q = first_candidate(0x3000); q; q = next_candidate(q, 0x1000)) {
        if (p == q || (q->flags2 & 0x2000) || (q->flags3 & 0x4000)) continue;
        if (q->flags3 & 4) {
            x = q->position.x + q->contact.x;
            y = q->position.y + q->contact.y;
            if (x >= left && x <= right && ((y >= top) & (y <= bottom))) {
                ADD_NEIGHBOR(p, q);
            }
        }
    }
}

#undef ADD_NEIGHBOR
