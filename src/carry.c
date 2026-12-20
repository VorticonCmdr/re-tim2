/* 1A31:54F1. Collect and move the contents of a container. */
#include "sim.h"

void collect_contents(PartPtr p)
{
    int left, right, top, bottom, surface, x, inside, y;
    PartPtr q;
    if (p->type == 17 || p->type == 108) {
        p->effect_next = 0;
        left = p->prev_position.x + 4;
        right = left + 28;
        top = p->prev_position.y;
        bottom = top + p->size.y;
        surface = p->position.y + 20;
        for (q = head_b; q; q = q->next) {
            if (p == q || (q->flags2 & 0x2000) || (q->flags3 & 0x4000)) continue;
            if (q->type == 11) continue;
            if (q->type == 36) {
                x = q->prev_position.x + 42;
                y = q->prev_position.y + 61;
            } else if (q->type == 70) {
                x = q->prev_position.x + 47;
                y = q->prev_position.y + 74;
            } else {
                x = q->prev_position.x + (q->size.x >> 1);
                y = q->prev_position.y + q->size.y;
            }
            inside = 0;
            if (q->neighbor && q->neighbor == p && q->velocity.y > 0 &&
                    x > left && x < right)
                inside = 1;
            if (!inside && x > left && x < right && top + 20 < y && y - 4 < bottom)
                inside = 1;
            if (inside) {
                q->effect_next = p->effect_next;
                p->effect_next = q;
                q->flags3 |= 0x10;
                q->velocity = p->velocity;
                q->span_a[0] = surface;
            }
        }
    }
}

int carries_part(PartPtr p, PartPtr part)
{
    PartPtr q;
    if (p->type == 17 || p->type == 108)
        for (q = p->effect_next; q; q = q->effect_next)
            if (q == part) return 1;
    return 0;
}

void move_contents(PartPtr p)
{
    int dx, dy;
    PartPtr q;
    if (p->type == 17 || p->type == 108) {
        dx = p->position.x - p->prev_position.x;
        dy = p->position.y - p->prev_position.y;
        if (dx || dy) {
            for (q = p->effect_next; q; q = q->effect_next) {
                q->position.x += dx;
                q->position.y += dy;
                finish_part(q);
                q->fixed_x = q->position.x;
                q->fixed_x <<= 9;
                q->fixed_y = q->position.y;
                q->fixed_y <<= 9;
            }
        }
    }
}
