/* 1A31:08BD. Select a part or one of its attached belts or ropes. */
#include "sim.h"

extern int pick_background, pick_filter;

#define SWAP_COORD(a, b) { tmp = (a); (a) = (b); (b) = tmp; }

void reverse_rope(Rope *r)
{
    unsigned char slot;
    int tmp;
    Anchor anchor;
    PartPtr p, other;
    Rope *pulley;

    p = r->first->connection.links[r->first_slot];
    while (p && p->type == 7) {
        other = p->connection.links[0];
        p->connection.links[0] = p->connection.links[1];
        p->connection.links[1] = other;
        p->connection.paths.saved[0] = p->connection.links[0];
        p->connection.paths.saved[1] = p->connection.links[1];
        anchor = p->anchor[0];
        p->anchor[0] = p->anchor[1];
        p->anchor[1] = anchor;
        pulley = p->ropes[0];
        SWAP_COORD(pulley->ends[0].x, pulley->ends[1].x)
        SWAP_COORD(pulley->ends[0].y, pulley->ends[1].y)
        SWAP_COORD(pulley->previous[0].x, pulley->previous[1].x)
        SWAP_COORD(pulley->previous[0].y, pulley->previous[1].y)
        SWAP_COORD(pulley->old[0].x, pulley->old[1].x)
        SWAP_COORD(pulley->old[0].y, pulley->old[1].y)
        p = p->connection.links[1];
    }
    other = r->first;
    r->saved_first = r->first = r->last;
    r->saved_last = r->last = other;
    slot = r->first_slot;
    r->saved_first_slot = r->first_slot = r->last_slot;
    r->saved_last_slot = r->last_slot = slot;
    mark_part(r->owner, 3);
}

PartPtr hit_part(PartPtr selected, PartPtr p)
{
    int x1, y1, x2, y2, left, top, right, bottom, i;
    Rope *r;
    Point pos;
    Belt *belt;
    Rope *first, *second;
    PartPtr belt_part, rope_a, rope_b;
    Rect box;

    if (!pick_background && (p->flags3 & 0x1000)) return 0;
    if (pick_background && !(p->flags3 & 0x1000)) return 0;
    if (pick_background && !(render_flags & 4) && (p->flags3 & 0x80)) return 0;
    if (pick_filter == 1 && !(p->flags2 & 4)) return 0;
    if (pick_filter == 2 && !(p->flags2 & 1)) return 0;
    x2 = x1 = pointer_x;
    y2 = y1 = pointer_y;
    part_bounds(p, &box);
    pos.x = box.x;
    pos.y = box.y;
    left = pos.x;
    top = pos.y;
    right = left + box.w;
    bottom = top + box.h;
    if ((belt = p->buffer) != 0) belt_part = belt->owner;
    else belt_part = 0;
    if ((first = p->ropes[0]) != 0) rope_a = first->owner;
    else rope_a = 0;
    if ((second = p->ropes[1]) != 0) rope_b = second->owner;
    else rope_b = 0;
    if (selected && (selected == p || selected == belt_part ||
                     selected == rope_a || selected == rope_b)) {
        left -= 35;
        top -= 35;
        right += 35;
        bottom += 35;
    }
    if (x2 >= left && x1 < right && y2 >= top && y1 < bottom) {
        if (belt && tool != 9) {
            left = pos.x + p->hub.x - p->radius;
            top = pos.y + p->hub.y - p->radius;
            right = left + p->radius * 2;
            bottom = top + p->radius * 2;
            if (belt->owner == selected) {
                left -= 35;
                top -= 35;
                right += 35;
            }
            if (x2 >= left && x1 < right && y2 >= top && y1 < bottom) {
                if (belt->first == p) {
                    belt->first = belt->last;
                    belt->last = p;
                }
                return belt->owner;
            }
        }
        r = first;
        for (i = 0; i < 2; i++) {
            if (r && tool != 9 && p->type != 7) {
                left = pos.x + p->anchor[i].x - 8;
                top = pos.y + p->anchor[i].y - 4;
                right = left + 16;
                bottom = top + 8;
                if (r->owner == selected) {
                    left -= 35;
                    top -= 35;
                    right += 35;
                }
                if (x2 >= left && x1 < right && y2 >= top && y1 < bottom) {
                    if (r->first == p)
                        reverse_rope(r);
                    return r->owner;
                }
            }
            r = second;
        }
        return p;
    }
    return 0;
}

long pointer_distance_sq(PartPtr p)
{
    int x, y;
    x = p->position.x + p->default_size.x / 2 - pointer_x;
    y = p->position.y + p->default_size.y / 2 - pointer_y;
    return (long)x * x + (long)y * y;
}

PartPtr pick_part(PartPtr selected)
{
    PartPtr p, hit, best;
    best = 0;
    picked_part = 0;
    for (p = first_candidate(0x3000); p; p = next_candidate(p, 0x1000)) {
        hit = hit_part(selected, p);
        if (hit && (hit->flags & 0x8000) && mode != 3 && selected && selected != hit)
            hit = 0;
        if (hit && !hit->storage && best && !best->storage) {
            if (best && best == current_part) {
                if (pointer_distance_sq(hit) < pointer_distance_sq(best))
                    picked_part = hit;
            } else if (hit && hit == current_part) {
                if (pointer_distance_sq(hit) < pointer_distance_sq(best))
                    picked_part = hit;
                best = hit;
            } else if (pointer_distance_sq(hit) < pointer_distance_sq(best))
                best = picked_part = hit;
        } else if (hit) {
            if (best && best == current_part) {
                if (contains_center(0, hit))
                    picked_part = front_part(picked_part, hit);
            } else if (hit == current_part) {
                if (!contains_center(0, best))
                    picked_part = hit;
                best = hit;
            } else if (best && !(hit->flags & 0x8000)) {
                if (!hit->storage || contains_center(0, hit)) {
                    best = hit;
                    picked_part = best;
                } else if (best->storage && !contains_center(0, best)) {
                    best = front_part(best, hit);
                    picked_part = best;
                }
            } else {
                picked_part = hit;
                if (!(hit->flags & 0x8000) || mode == 3 ||
                    (current_part && current_part->type == 10) ||
                    (current_part && current_part->type == 76) ||
                    (current_part && current_part->type == 8))
                    best = front_part(best, hit);
            }
        }
    }
    if (best)
        return best;
    if (current_part)
        return 0;
    return 0;
}

PartPtr pick_anchor(int *slot, PartPtr selected)
{
    int x1, x2, y1, y2;
    PartPtr p;
    pick_filter = 1;
    if ((p = pick_part(selected)) != 0) {
        if (p->flags2 & 4) {
            if (p->flags2 & 8) {
                x1 = x2 = p->position.x - origin_x;
                x1 += p->anchor[0].x;
                x2 += p->anchor[1].x;
                y1 = y2 = p->position.y - origin_y;
                y1 += p->anchor[0].y;
                y2 += p->anchor[1].y;
                if (__abs__(pointer_x - x1) + __abs__(pointer_y - y1) <
                    __abs__(pointer_x - x2) + __abs__(pointer_y - y2))
                    *slot = 0;
                else
                    *slot = 1;
            } else
                *slot = 0;
            if (p->type == 7) {
                if (p->connection.links[0])
                    p = 0;
            } else if (p->ropes[*slot])
                p = 0;
        } else
            p = 0;
    }
    pick_filter = 0;
    return p;
}
