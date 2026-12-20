/* 1A31:1CB6. Pulley angles, belt tangents and rope endpoints. */
#include "sim.h"

unsigned anchor_angle(PartPtr p, PartPtr q)
{
    int slot;
    unsigned angle;
    long x, y;
    if (!q) {
        x = p->position.x - (pointer_x + origin_x);
        y = p->position.y - (pointer_y + origin_y);
    } else if (q->type == 7) {
        x = p->position.x - q->position.x;
        y = p->position.y - q->position.y;
    } else {
        slot = link_slot(p, q);
        x = p->position.x - (q->position.x + q->anchor[slot].x);
        y = p->position.y - (q->position.y + q->anchor[slot].y);
    }
    angle = vector_angle(x, y);
    return angle;
}

void update_pulleys(PartPtr p)
{
    PartPtr a, b;
    a = p->connection.links[0];
    b = p->connection.links[1];
    if (p->type == 7)
        orient_pulley(p);
    if (a && a->type == 7) {
        orient_pulley(a);
        mark_part(a, 3);
        flag_part(a, 2);
    }
    if (b && b->type == 7) {
        orient_pulley(b);
        mark_part(b, 3);
        flag_part(b, 2);
    }
}

void orient_pulley(PartPtr p)
{
    int quadrant;
    unsigned a, b, mid, delta;
    int frame;
    PartPtr first, last;

    if ((first = p->connection.links[1]) != 0) {
        last = p->connection.links[0];
        a = anchor_angle(p, first);
        a += 0x2000;
        b = anchor_angle(p, last);
        b += 0x2000;
        if ((delta = b - a) < 0x8000)
            mid = a + (delta >> 1);
        else
            mid = b + ((0 - delta) >> 1);
        switch (quadrant = (mid >> 14) & 3) {
        case 0: case 2:
            if (quadrant == 0)
                p->anchor[0].y = p->anchor[1].y = 4;
            else
                p->anchor[0].y = p->anchor[1].y = 17;
            if ((quadrant == 0 && delta < 0x8000) ||
                (quadrant == 2 && delta >= 0x8000)) {
                p->anchor[0].x = 0;
                p->anchor[1].x = 17;
            } else {
                p->anchor[1].x = 0;
                p->anchor[0].x = 17;
            }
            break;
        case 1: case 3:
            if (quadrant == 1)
                p->anchor[0].x = p->anchor[1].x = 17;
            else
                p->anchor[0].x = p->anchor[1].x = 4;
            if ((quadrant == 1 && delta < 0x8000) ||
                (quadrant == 3 && delta >= 0x8000)) {
                p->anchor[0].y = 4;
                p->anchor[1].y = 21;
            } else {
                p->anchor[1].y = 4;
                p->anchor[0].y = 21;
            }
            break;
        }
        frame = quadrant;
        p->saved_frame = p->frame = frame;
    }
}

void update_belt(Belt *belt)
{
    int ax1, ay1, ax2, ay2, bx1, by1, bx2, by2;
    PartPtr a, b;
    int dx, dy;
    a = belt->first;
    b = belt->last;
    if (!b)
        b = a;
    belt->ends[0].x = a->position.x + a->hub.x - a->radius;
    belt->ends[0].y = a->position.y + a->hub.y - a->radius;
    belt->ends[1].x = b->position.x + b->hub.x - b->radius;
    belt->ends[1].y = b->position.y + b->hub.y - b->radius;
    dx = __abs__(belt->ends[0].x - belt->ends[1].x) <
         __abs__(belt->ends[0].y - belt->ends[1].y);
    dy = !dx;
    if (dx) {
        ax1 = bx1 = 0;
        ax2 = a->radius * 2;
        ay1 = ay2 = ax2 >> 1;
        bx2 = b->radius * 2;
        by1 = by2 = bx2 >> 1;
    } else {
        ay1 = by1 = 0;
        ay2 = a->radius * 2;
        ax1 = ax2 = ay2 >> 1;
        by2 = b->radius * 2;
        bx1 = bx2 = by2 >> 1;
    }
    belt->ends[2].x = belt->ends[0].x + ax2 + dx;
    belt->ends[2].y = belt->ends[0].y + ay2 + dy;
    belt->ends[3].x = belt->ends[1].x + bx2 + dx;
    belt->ends[3].y = belt->ends[1].y + by2 + dy;
    belt->ends[0].x += ax1 - dx;
    belt->ends[0].y += ay1 - dy;
    belt->ends[1].x += bx1 - dx;
    belt->ends[1].y += by1 - dy;
}

void update_rope(Rope *rope)
{
    int i, start, end;
    PartPtr a, b;
    if (rope && (a = rope->first) != 0) {
        start = rope->first_slot;
        rope->ends[0].x = a->position.x + a->anchor[start].x;
        rope->ends[0].y = a->position.y + a->anchor[start].y;
        if ((b = rope->last) != 0) {
            end = rope->last_slot;
            rope->ends[1].x = b->position.x + b->anchor[end].x;
            rope->ends[1].y = b->position.y + b->anchor[end].y;
        }
        a = a->connection.links[start];
        while (a && a->type == 7) {
            for (i = 0; i < 2; i++) {
                a->ropes[0]->ends[i].x = a->position.x + a->anchor[i].x;
                a->ropes[0]->ends[i].y = a->position.y + a->anchor[i].y;
            }
            a = a->connection.links[0];
        }
        if (action != 0x2000) {
            rope->owner->span_a[0] = rope_length(rope, 3, 0);
            rope->owner->span_b[0] = rope_length(rope, 3, 1);
        }
    }
}

/* Links 4 and 5 are independent of the two rope slots and their backups. */
void attach_socket(void)
{
    unsigned char old_slot, slot;
    PartPtr p, old, target;
    target = 0;
    old = current_part->connection.paths.sockets[0];
    old_slot = current_part->socket;
    current_part->connection.paths.sockets[0] = 0;
    find_neighbors(current_part, 0x2000, -8, 8, -8, 8);
    p = current_part->effect_next;
    while (p) {
        if (p == old) {
            target = old;
            slot = old_slot;
            p = 0;
        } else if (p->flags3 & 2) {
            if (!p->connection.paths.sockets[0]) {
                target = p;
                slot = 0;
                p = 0;
            } else if (!p->connection.paths.sockets[1]) {
                target = p;
                slot = 1;
                p = 0;
            }
        }
        if (p)
            p = p->effect_next;
    }
    if (old && target != old) {
        old->connection.paths.sockets[current_part->socket] = 0;
        current_part->connection.paths.sockets[0] = 0;
        part_types[old->type]->reset(old);
        old->saved_frame = old->frame;
        mark_part(old, 3);
    }
    if (target) {
        target->connection.paths.sockets[slot] = current_part;
        current_part->connection.paths.sockets[0] = target;
        current_part->socket = slot;
        part_types[target->type]->reset(target);
        target->saved_frame = target->frame;
        mark_part(target, 3);
    }
}

void detach_socket(PartPtr p)
{
    int i;
    PartPtr q;
    if (p->flags3 & 2) {
        for (i = 4; i < 6; i++)
            if ((q = p->connection.links[i]) != 0) {
                p->connection.links[i] = 0;
                q->connection.paths.sockets[0] = 0;
                part_types[q->type]->reset(q);
            }
        part_types[p->type]->reset(p);
        p->saved_frame = p->frame;
    } else if ((q = p->connection.paths.sockets[0]) != 0) {
        q->connection.paths.sockets[p->socket] = 0;
        p->connection.paths.sockets[0] = 0;
        part_types[p->type]->reset(p);
        part_types[q->type]->reset(q);
        q->saved_frame = q->frame;
        mark_part(q, 3);
    }
}
