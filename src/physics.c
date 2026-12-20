/* 1A31:366F. Collision normals, connections and fixed-point motion. */
#include "sim.h"

void adjust_edge(Edge *);
int trig_x(int);
int trig_y(int);
long signed_product(int, int);
void limit_velocity(PartPtr);

void vertex_angles(PartPtr p)
{
    int i, dx, dy;
    Edge e;
    Vertex *v;
    if (p->storage) {
        for (i = 1, v = p->storage; i < p->vertex_count; i++, v++) {
            e.x1 = v->x;
            e.y1 = v->y;
            e.x2 = v[1].x;
            e.y2 = v[1].y;
            adjust_edge(&e);
            dx = e.x2 - e.x1;
            dy = e.y2 - e.y1;
            v->angle = 0xc000 - vector_angle(dx, dy);
        }
        e.x1 = v->x;
        e.y1 = v->y;
        e.x2 = p->storage->x;
        e.y2 = p->storage->y;
        adjust_edge(&e);
        dx = e.x2 - e.x1;
        dy = e.y2 - e.y1;
        v->angle = 0xc000 - vector_angle(dx, dy);
    }
}

void mark_moving_part(PartPtr p)
{
    flag_part(p, 1);
    mark_connections(p, 1);
    if (p->type != 49)
        mark_part(p, 1);
}

PartPtr belt_partner(PartPtr p)
{
    Belt *belt;
    if ((belt = p->buffer) != 0) {
        if (belt->first == p) return belt->last;
        return belt->first;
    }
    return 0;
}

int rope_direction(Rope *rope, int side, int reverse)
{
    int other, slot_a, slot_b, i, j, direction;
    Rope *left, *right;
    PartPtr a, b, near_a, near_b;

    other = 1 - side;
    if (side) {
        a = rope->last;
        slot_a = rope->last_slot;
        b = rope->first;
        slot_b = rope->first_slot;
    } else {
        a = rope->first;
        slot_a = rope->first_slot;
        b = rope->last;
        slot_b = rope->last_slot;
    }
    near_a = a->connection.links[slot_a];
    near_b = b->connection.links[slot_b];
    if (b == near_a) {
        left = right = rope;
        i = other;
        j = side;
    } else {
        left = near_a->ropes[0];
        right = near_b->ropes[0];
        i = 1 - side;
        j = 1 - other;
    }
    if (rope->ends[other].x > right->ends[j].x) direction = 8;
    else direction = 16;
    if (!reverse) {
        if (rope->ends[side].y > left->ends[i].y) return 1;
        if (rope->ends[other].y >= right->ends[j].y) return 2 | direction;
        return 4 | direction;
    } else {
        if (rope->ends[side].y < left->ends[i].y) return 1;
        if (rope->ends[other].y <= right->ends[j].y) return 4 | direction;
        return 2 | direction;
    }
}

int link_slot(PartPtr p, PartPtr q)
{
    if (q->connection.links[0] == p) return 0;
    if (q->connection.links[1] == p) return 1;
    return -1;
}

PartPtr rope_partner(PartPtr p, Rope *rope)
{
    if (rope) {
        if (rope->first == p) return rope->last;
        return rope->first;
    }
    return 0;
}

int rope_length(Rope *rope, int pass, int side)
{
    int dx, dy, length, i, j;
    PartPtr link;
    Rope *a, *b;
    a = rope;
    if (!side || !rope->last) {
        i = 0;
        link = rope->first->connection.links[rope->first_slot];
        if (link == rope->last) {
            b = rope;
            j = 1;
        } else {
            b = link->ropes[0];
            j = 0;
        }
    } else {
        i = 1;
        link = rope->last->connection.links[rope->last_slot];
        if (link == rope->first) {
            b = rope;
            j = 0;
        } else {
            b = link->ropes[0];
            j = 1;
        }
    }
    if (!b) return 0;
    if (pass == 1) {
        dx = __abs__(a->old[i].x - b->old[j].x);
        dy = __abs__(a->old[i].y - b->old[j].y);
    } else if (pass == 2) {
        dx = __abs__(a->previous[i].x - b->previous[j].x);
        dy = __abs__(a->previous[i].y - b->previous[j].y);
    } else {
        dx = __abs__(a->ends[i].x - b->ends[j].x);
        dy = __abs__(a->ends[i].y - b->ends[j].y);
    }
    length = dy > dx ? (dx >> 2) + (dx >> 3) + dy : (dy >> 2) + (dy >> 3) + dx;
    return length;
}

int rope_slack(PartPtr p, Rope *rope, int pass)
{
    int length, slack;
    PartPtr link, owner;
    if (p->type == 7) link = p->connection.links[0];
    else link = p->connection.links[rope->first_slot];
    owner = rope->owner;
    if (rope->first == p) {
        if (pass == 1) length = owner->span_a[2];
        else if (pass == 2) length = owner->span_a[1];
        else length = owner->span_a[0];
        slack = length - rope_length(rope, pass, 0);
    } else if (link && link == rope->last) {
        if (pass == 1) length = owner->span_b[2];
        else if (pass == 2) length = owner->span_b[1];
        else length = owner->span_b[0];
        slack = length - rope_length(rope, pass, 1);
    } else slack = 0;
    return slack;
}

void set_velocity(PartPtr p, int angle, int speed)
{
    long x, y;
    x = signed_product(speed, trig_x(angle));
    y = signed_product(speed, trig_y(angle));
    p->velocity.x = x >> 14;
    p->velocity.y = y >> 14;
}

void motion_delta(PartPtr p, int shift_x, int shift_y, int mask)
{
    if (mask & 1) {
        p->velocity.x = p->position.x - p->prev_position.x;
        p->velocity.x <<= 9 - shift_x;
    }
    if (mask & 2) {
        p->velocity.y = p->position.y - p->prev_position.y;
        p->velocity.y <<= 9 - shift_y;
    }
    limit_velocity(p);
}
