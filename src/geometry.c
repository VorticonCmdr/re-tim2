/* 1FAD:12A6. Fixed-point rotation, vector angles and segment crossings. */
#include "sim.h"

int atan_lookup(int);

void rotate_vector(int *x, int *y, int angle)
{
    int cosine, sine;
    long rx, ry;
    cosine = trig_y(angle);
    sine = trig_x(angle);
    rx = signed_product(*x, cosine) - signed_product(*y, sine);
    ry = signed_product(*x, sine) + signed_product(*y, cosine);
    *x = rx >> 14;
    *y = ry >> 14;
}

int vector_angle(long x, long y)
{
    char negative_x, negative_y;
    int angle;
    negative_x = x < 0;
    if (negative_x) x = -x;
    negative_y = y < 0;
    if (negative_y) y = -y;

    /* One turn is 4096 table steps. Zero points along positive y. */
    if (!x) angle = 1024;
    else if (!y) angle = 0;
    else if (x == y) angle = 512;
    else if (x < y) angle = 1024 - atan_lookup((x << 9) / y);
    else angle = atan_lookup((y << 9) / x);

    if (negative_x) angle = 2048 - angle;
    if (negative_y) angle = 4096 - angle;
    angle -= 1024;
    return angle << 4;
}

int between(int value, int a, int b)
{
    if (a > b) return (unsigned)(value - b) <= (unsigned)(a - b);
    return (unsigned)(value - a) <= (unsigned)(b - a);
}

int intersect_edges(Edge *a, Edge *b, Point *hit)
{
    long ay, ax, ac, by, bx, bc, det;
    int x, y;
    long numerator;

    ay = a->y1 - a->y2;
    ax = a->x1 - a->x2;
    ac = a->x2 * ay - a->y2 * ax;
    by = b->y2 - b->y1;
    bx = b->x2 - b->x1;
    bc = b->x1 * by - b->y1 * bx;
    det = by * ax - ay * bx;
    if (det) {
        numerator = bc * ax - ac * bx;
        x = numerator / det;
        numerator = ay * bc - by * ac;
        y = numerator / det;
    } else if (a->x1 * by + a->y1 * bx) {
        /* Parallel case in the original. Both paths still test bounds. */
        x = 0;
        y = 0;
    } else {
        x = a->x2;
        y = a->y2;
    }
    hit->x = x;
    hit->y = y;
    if (!between(x, a->x1, a->x2) || !between(x, b->x1, b->x2) ||
            !between(y, a->y1, a->y2) || !between(y, b->y1, b->y2))
        return 0;
    return 1;
}

void adjust_edge(Edge *edge)
{
    int delta;
    delta = edge->x2 - edge->x1;
    if (delta > 0) edge->x2++;
    else if (delta < 0) edge->x2--;
    delta = edge->y2 - edge->y1;
    if (delta > 0) edge->y2++;
    else if (delta < 0) edge->y2--;
}
