/* 1A31:0007. Placement constraints and polygon intersection tests. */
#include "sim.h"

int part_angle(PartPtr a, PartPtr b)
{
    int x1, y1, x2, y2, angle;
    long dx, dy;
    x1 = a->position.x + (a->default_size.x >> 1);
    if (a->type == 79)
        y1 = a->position.y + 19;
    else if (a->type == 11)
        y1 = a->position.y + 16;
    else
        y1 = a->position.y + (a->default_size.y >> 1);
    x2 = b->position.x + (b->default_size.x >> 1);
    if (b->type == 79)
        y2 = b->position.y + 19;
    else if (b->type == 11)
        y2 = b->position.y + 16;
    else
        y2 = b->position.y + (b->default_size.y >> 1);
    dx = x1 - x2;
    dy = y2 - y1;
    angle = vector_angle(dx, dy);
    return angle;
}

int allow_overlap(int a, int b)
{
    int tmp;
    if (a > b) {
        tmp = a;
        a = b;
        b = tmp;
    }
    if ((a == 12 && (b == 42 || b == 52)) ||
        (a == 42 && (b == 52 || b == 42)) ||
        (a == 54 && (b == 54 || b == 58)))
        return 1;
    return 0;
}

int overlaps_part(PartPtr p)
{
    int left, top, right, bottom;
    int x1, y1, x2, y2;
    PartPtr q;
    if (p->flags3 & 0x1000)
        return 0;
    left = p->position.x;
    top = p->position.y;
    right = left + p->default_size.x;
    bottom = top + p->default_size.y;
    for (q = first_candidate(0x3000); q; q = next_candidate(q, 0x1000)) {
        if (allow_overlap(p->type, q->type))
            continue;
        if (q != p && !(q->flags2 & 0x2000) && !(q->flags3 & 0x5000)) {
            x1 = q->position.x;
            y1 = q->position.y;
            x2 = x1 + q->default_size.x;
            y2 = y1 + q->default_size.y;
            if (x1 < right && x2 > left && y1 < bottom && y2 > top &&
                (edges_cross(p, q) || contains_center(p, q) || contains_center(q, p)))
                return 1;
        }
    }
    return 0;
}

int edges_cross(PartPtr a, PartPtr b)
{
    int i, ax, ax2, ax0, ay, ay2, ay0, x1, y1;
    int j, bx, bx2, bx0, by, by2, by0, x2, y2;
    Edge ea, eb;
    Point hit;
    Vertex *va, *vb;

    x1 = a->position.x;
    y1 = a->position.y;
    x2 = b->position.x;
    y2 = b->position.y;
    i = 1;
    if ((va = a->storage) != 0) {
        ax0 = ax = x1 + va->x;
        ay0 = ay = y1 + va->y;
        ax2 = x1 + va[1].x;
        ay2 = y1 + va[1].y;
    }
    while (va) {
        /* Use the start of the first edge as the local origin. */
        ea.x1 = ax - ax;
        ea.y1 = ay - ay;
        ea.x2 = ax2 - ax;
        ea.y2 = ay2 - ay;
        j = 1;
        if ((vb = b->storage) != 0) {
            bx0 = bx = x2 + vb->x;
            by0 = by = y2 + vb->y;
            bx2 = x2 + vb[1].x;
            by2 = y2 + vb[1].y;
        }
        while (vb) {
            eb.x1 = bx - ax;
            eb.y1 = by - ay;
            eb.x2 = bx2 - ax;
            eb.y2 = by2 - ay;
            if (intersect_edges(&ea, &eb, &hit) && (hit.y != ea.y2 || hit.x != ea.x2))
                return 1;
            j++;
            if (j > b->vertex_count)
                vb = 0;
            else {
                vb++;
                bx = bx2;
                by = by2;
                if (j == b->vertex_count) {
                    bx2 = bx0;
                    by2 = by0;
                } else {
                    bx2 = x2 + vb[1].x;
                    by2 = y2 + vb[1].y;
                }
            }
        }
        i++;
        if (i > a->vertex_count)
            va = 0;
        else {
            va++;
            ax = ax2;
            ay = ay2;
            if (i == a->vertex_count) {
                ax2 = ax0;
                ay2 = ay0;
            } else {
                ax2 = x1 + va[1].x;
                ay2 = y1 + va[1].y;
            }
        }
    }
    return 0;
}

int contains_center(PartPtr p, PartPtr shape)
{
    Vertex *v;
    Point end, start;
    int above, left, below, right, n, x, y, dx, dy, crosses_x, crosses_y;
    int cx, cy;

    if (!p && shape && (!shape->storage || shape->type == 21)) {
        if (shape->position.x - origin_x <= pointer_x &&
            shape->position.x + shape->extent.x - origin_x > pointer_x &&
            shape->position.y - origin_y <= pointer_y &&
            shape->position.y + shape->extent.y - origin_y > pointer_y)
            return front_part(shape, picked_part) == shape;
    }
    if ((p && (!p->storage || !p->vertex_count)) ||
        !shape || !shape->storage || !shape->vertex_count)
        return 0;
    if (p) {
        cx = p->position.x + p->extent.x / 2;
        cy = p->position.y + p->extent.y / 2;
    } else {
        cx = pointer_x + origin_x;
        cy = pointer_y + origin_y;
    }
    above = left = below = right = 0;
    x = shape->position.x;
    y = shape->position.y;
    v = shape->storage;
    n = shape->vertex_count;
    end.x = x + v[n-1].x;
    end.y = y + v[n-1].y;
    while (n--) {
        start.x = end.x;
        start.y = end.y;
        end.x = x + v->x;
        end.y = y + v->y;
        v++;
        crosses_x = (start.x <= cx && end.x >= cx) || (end.x <= cx && start.x >= cx);
        crosses_y = (start.y <= cy && end.y >= cy) || (end.y <= cy && start.y >= cy);
        if (crosses_y || crosses_x) {
            if (crosses_x && !crosses_y) {
                if (cy >= start.y) above = 1;
                else below = 1;
            }
            if (crosses_y && !crosses_x) {
                if (cx >= start.x) left = 1;
                else right = 1;
            }
            if (crosses_y && crosses_x) {
                dx = start.x - end.x;
                dy = start.y - end.y;
                if (dx) {
                    if ((long)(dy * cx) / dx + start.y - (long)(dy * start.x) / dx < cy)
                        above = 1;
                    else
                        below = 1;
                }
                if (dy) {
                    if ((long)(dx * cy) / dy + start.x - (long)(dx * start.y) / dy < cx)
                        left = 1;
                    else
                        right = 1;
                }
            }
        }
        if (left && right && above && below)
            return 1;
    }
    return 0;
}

PartPtr front_part(PartPtr a, PartPtr b)
{
    int ta, tb, front;

    if (!a) return b;
    if (!b) return a;
    ta = a->type;
    tb = b->type;
    if ((a->flags & 0x4000) != (b->flags & 0x4000)) {
        front = (a->flags & 0x4000) == 0;
        switch (a->type) {
        case 57: case 88: case 97: case 98: front = 1;
        }
        switch (b->type) {
        case 57: case 88: case 97: case 98: front = 0;
        }
    } else if (part_types[ta]->layers[0] != part_types[tb]->layers[0])
        front = part_types[ta]->layers[0] < part_types[tb]->layers[0];
    else if (part_types[ta]->value38 != part_types[tb]->value38)
        front = part_types[ta]->value38 < part_types[tb]->value38;
    else if (ta == 11 && tb == 11) {
        if (a->position.y != b->position.y)
            front = a->position.y < b->position.y;
        else
            front = a->position.x > b->position.x;
    } else if (a->position.y != b->position.y)
        front = a->position.y > b->position.y;
    else
        front = a->position.x > b->position.x;
    return front ? a : b;
}
