/* 1A31:3CCE. Redistribute slack, pull a lighter part, or constrain motion. */
#include "sim.h"

int rope_vector(Rope *, PartPtr, int *, int *);
int can_pull(PartPtr, PartPtr);
void resolve_motion(PartPtr);

#define PULL_OTHER(near_span, far_span) do { \
    owner->far_span[0] -= transfer; \
    other_limit = owner->far_span[0]; \
    constrain_rope(other); \
    other->flags &= ~15; \
    resolve_motion(other); \
    other_length = rope_vector(rope, other, &ox, &oy); \
    excess = other_length - other_limit; \
    if (excess) { \
        owner->far_span[0] += excess; \
        transfer -= excess; \
    } \
    if (transfer) { \
        owner->near_span[0] += transfer; \
        limit = owner->near_span[0]; \
        stretch = length - limit; \
    } \
} while (0)

#define UNWIND(far_span, near_span, slot, end) do { \
    owner->far_span[0] -= stretch; \
    if (owner->far_span[0] < 0) { \
        stretch += owner->far_span[0]; \
        saved = action; \
        action = IDLE; \
        mark_rope(owner, 3); \
        action = saved; \
        pulley = other->connection.links[rope->slot]; \
        next = pulley->connection.links[end]; \
        index = link_slot(pulley, next); \
        other->connection.links[rope->slot] = next; \
        next->connection.links[index] = other; \
        for (i = 0; i < 2; i++) pulley->connection.links[i] = 0; \
        rope->owner->far_span[0] = rope_length(rope, 3, end); \
    } \
    owner->near_span[0] += stretch; \
} while (0)

int constrain_rope(PartPtr p)
{
    int limit, length, stretch, excess, other_limit, other_length, index;
    int x, y, new_x, new_y, ox, oy;
    int side, slot, direction, motion, moved, step, saved, transfer, via_pulley;
    register Rope *rope;
    int i;
    long product;
    PartPtr owner, other, pulley, next;

    moved = 0;
    if (p->connection.links[0]->type == 7) via_pulley = 1;
    else via_pulley = 0;
    if (p->position.y < p->prev_position.y) motion = 0;
    else if (p->position.y > p->prev_position.y) motion = 1;
    else motion = -1;
    rope = p->ropes[0];
    owner = rope->owner;
    other = rope_partner(p, rope);
    if (rope->first == p) {
        side = 0;
        slot = rope->last_slot;
        limit = owner->span_a[0];
        other_limit = owner->span_b[0];
    } else {
        side = 1;
        slot = rope->first_slot;
        limit = owner->span_b[0];
        other_limit = owner->span_a[0];
    }
    other_length = rope_vector(rope, other, &ox, &oy);
    length = rope_vector(rope, p, &x, &y);
    stretch = length - limit;
    if (p->type != 49) {
        excess = other_length - other_limit;
        if (stretch > 0 && excess < 0) {
            stretch += excess;
            if (stretch > 0) excess = 0;
            else {
                excess = stretch;
                stretch = 0;
            }
            if (rope->first == p) {
                owner->span_a[0] = limit = length - stretch;
                owner->span_b[0] = other_limit = other_length - excess;
            } else {
                owner->span_b[0] = limit = length - stretch;
                owner->span_a[0] = other_limit = other_length - excess;
            }
        }
    }

    if (stretch > 0 && (other->flags & 0x1000) && other->type != 49 &&
            p->type != 49 && p->mass > other->mass) {
        product = signed_product(__abs__(stretch), p->mass - other->mass);
        transfer = (product + p->mass) / p->mass;
#define AT_LEAST_ONE(n) ((n) > 1 ? (n) : 1)
        transfer = __abs__(other_limit) > AT_LEAST_ONE(transfer)
                 ? AT_LEAST_ONE(transfer) : __abs__(other_limit);
#undef AT_LEAST_ONE
        if (transfer) {
            if (rope->first == p) PULL_OTHER(span_a, span_b);
            else PULL_OTHER(span_b, span_a);
        }
    }

    if (stretch > 0) {
        if (other->type == 49 && p->type != 49) {
            if (via_pulley) {
                if (rope->first == other) UNWIND(span_a, span_b, first_slot, 0);
                else UNWIND(span_b, span_a, last_slot, 1);
            }
        } else {
            moved = 1;
            product = signed_product(x, limit);
            new_x = product / length;
            p->position.x += new_x - x;
            p->fixed_x = p->position.x;
            p->fixed_x <<= 9;
            product = signed_product(y, limit);
            new_y = product / length;
            p->position.y += new_y - y;
            p->fixed_y = p->position.y;
            p->fixed_y <<= 9;
            finish_part(p);
            motion_delta(p, 0, 0, 1);
            if (p->position.x == p->prev_position.x) p->velocity.y = 0;
            if (p->type != 49 && motion != -1) {
                if (motion == 0) direction = rope_direction(rope, side, 0);
                else direction = rope_direction(rope, side, 1);
                if (other->type == 3 || other->type == 139) {
                    step = 0;
                    if (direction & 4) {
                        if (!slot) {
                            if (other->frame > 0) step = -1;
                        } else if (other->frame < 2) step = 1;
                    } else {
                        if (!slot) {
                            if (other->frame < 2) step = 1;
                        } else if (other->frame > 0) step = -1;
                    }
                    if (can_pull(p, other)) {
                        other->state = step;
                        other->force = p->force;
                    }
                } else
                    part_types[other->type]->pull(p, other, 0, direction, p->mass, p->force);
            }
        }
    }
    return moved;
}

#undef UNWIND
#undef PULL_OTHER

int rope_vector(Rope *rope, PartPtr a, int *dx, int *dy)
{
    int i, j, length;
    Point start, end;
    PartPtr b;
    if (rope->first == a) {
        i = rope->first_slot;
        start.x = a->position.x + a->anchor[i].x;
        start.y = a->position.y + a->anchor[i].y;
        b = a->connection.links[i];
        j = link_slot(a, b);
        if (b->type == 7) {
            end.x = b->ropes[0]->ends[1-j].x;
            end.y = b->ropes[0]->ends[1-j].y;
        } else {
            end.x = b->position.x + b->anchor[j].x;
            end.y = b->position.y + b->anchor[j].y;
        }
    } else {
        b = rope->last;
        j = rope->last_slot;
        start.x = b->position.x + b->anchor[j].x;
        start.y = b->position.y + b->anchor[j].y;
        a = b->connection.links[j];
        i = link_slot(b, a);
        if (a->type == 7) {
            end.x = a->ropes[0]->ends[1-i].x;
            end.y = a->ropes[0]->ends[1-i].y;
        } else {
            end.x = a->position.x + a->anchor[i].x;
            end.y = a->position.y + a->anchor[i].y;
        }
    }
    *dx = start.x - end.x;
    *dy = start.y - end.y;
    length = __abs__(*dy) > __abs__(*dx)
           ? (__abs__(*dx) >> 2) + (__abs__(*dx) >> 3) + __abs__(*dy)
           : (__abs__(*dy) >> 2) + (__abs__(*dy) >> 3) + __abs__(*dx);
    return length;
}
