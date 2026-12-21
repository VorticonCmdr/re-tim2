/* Overlay 82. Gear contacts, drive ratios and jam detection. */
#include "behave.h"

#define LARGE_GEAR 14
#define SMALL_GEAR 86

/* The negative directions also compare against the positive limit. */
static void push_right(PartPtr p, int speed)
{
    if ((p->velocity.x += speed) > speed) p->velocity.x = speed;
}

static void push_left(PartPtr p, int speed)
{
    if ((p->velocity.x -= speed) < speed) p->velocity.x = 0 - speed;
}

static void push_down(PartPtr p, int speed)
{
    if ((p->velocity.y += speed) > speed) p->velocity.y = speed;
}

static void push_up(PartPtr p, int speed)
{
    if ((p->velocity.y -= speed) < speed) p->velocity.y = 0 - speed;
}

int collide_gear(PartPtr p)
{
    int spin, edge;
    PartPtr gear = p->neighbor;
    register int half, speed;
    spin = gear->span_b[0];
    if (spin) {
        if (p->type == 4 || p->type == 109) {
            p->state = 1;
            return 1;
        }
        if (p->type == 79) {
            p->state = 2;
            return 1;
        }
        edge = spin > 0 ? p->edge : (p->edge + 4) & 7;
        speed = 0x1000;
        half = speed >> 1;
        switch (edge) {
        case 0: push_right(p, speed); break;
        case 1: push_right(p, half); push_down(p, half); break;
        case 2: push_down(p, speed); break;
        case 3: push_left(p, half); push_down(p, half); break;
        case 4: push_left(p, speed); break;
        case 5: push_left(p, half); push_up(p, half); break;
        case 6: push_up(p, speed); break;
        case 7: push_right(p, half); push_up(p, half); break;
        }
    }
    return 1;
}

/* Four neighboring gears are linked by the saved placement of their hubs. */
void reset_gear(PartPtr p)
{
    int i;
    Point right, left, above, below;
    PartPtr q;
    register int dx, dy;
    if (p->type == LARGE_GEAR) {
        p->hub.x = p->hub.y = 17;
        p->radius = 5;
    } else {
        p->hub.x = p->hub.y = 8;
        p->radius = 3;
    }
    p->storage = part_types[p->type]->shared_storage[0];
    vertex_angles(p);
    for (i = 0; i < 4; i++) p->connection.links[i] = 0;
    for (q = head_a; q; q = q->next) {
        if (q == p) continue;
        if (q->type != LARGE_GEAR && q->type != SMALL_GEAR) continue;
        dx = p->saved_position.x - q->saved_position.x;
        dy = p->saved_position.y - q->saved_position.y;
        if (p->type == LARGE_GEAR) {
            right.x = below.y = -32;
            if (q->type == LARGE_GEAR) {
                left.x = above.y = 32;
                right.y = below.x = left.y = above.x = 0;
            } else {
                left.x = above.y = 16;
                right.y = below.x = left.y = above.x = -8;
            }
        } else {
            right.x = below.y = -16;
            if (q->type == SMALL_GEAR) {
                left.x = above.y = 16;
                right.y = below.x = left.y = above.x = 0;
            } else {
                left.x = above.y = 32;
                right.y = below.x = left.y = above.x = 8;
            }
        }
        if (dx == right.x && dy == right.y) p->connection.links[1] = q;
        else if (dx == left.x && dy == left.y) p->connection.links[0] = q;
        else if (dx == above.x && dy == above.y) p->connection.links[2] = q;
        else if (dx == below.x && dy == below.y) p->connection.links[3] = q;
    }
}

#define IS_GEAR(q) ((q)->type == LARGE_GEAR || (q)->type == SMALL_GEAR)
#define BELT_DRIVE 1
#define MESH 2

void update_gear(PartPtr p)
{
    PartPtr q;
    register int i, jam;
    if (p->state) {
        p->flags2 |= 0x40;
        jam = 0;
        for (i = 0; i < 4; i++) {
            if ((q = p->connection.links[i]) != 0)
                jam = propagate_gear(p, q, MESH, jam);
        }
        if (jam) p->state = 0;
        animate_gear(p, jam);
    }
}

int propagate_gear(PartPtr p, PartPtr q, int drive, register int jam)
{
    int next_drive, spin, faster, slower;
    PartPtr next;
    register int i;
    spin = drive == BELT_DRIVE ? p->state : 0 - p->state;
    if (drive == MESH && IS_GEAR(q)) {
        faster = slower = 0;
        if (q->type != p->type) {
            if (p->type == LARGE_GEAR) faster = 1;
            else slower = 1;
        }
        if (slower && __abs__(spin) != 1) spin >>= 1;
        else if (faster && __abs__(spin) != 4) spin <<= 1;
    }
    if (q->state) {
        if (IS_GEAR(q) && q->state != spin) jam = 1;
    } else q->state = spin;
    if (IS_GEAR(q) && !(q->flags2 & 0x40)) {
        q->flags2 |= 0x40;
        for (i = 0; i < 5; i++) {
            if (i == 4) {
                next = belt_partner(q);
                next_drive = BELT_DRIVE;
            } else {
                next = q->connection.links[i];
                next_drive = MESH;
            }
            if (next && !(next->flags2 & 0x40) && !(next->flags2 & 0x800))
                jam = propagate_gear(q, next, next_drive, jam);
        }
    }
    return jam;
}

void animate_gear(PartPtr p, register int jam)
{
    register int i;
    PartPtr q;
    if (!(render_flags & 1)) {
        if (p->state) {
            if (p->frame == 3) {
first_frame:
                p->frame = 1;
            } else p->frame = 3;
        }
    } else if (p->state > 0) {
        if (!p->frame) p->frame = 2;
        else p->frame++;
        if (p->frame == 5) goto first_frame;
    } else if (p->state < 0) {
        p->frame--;
        if (!p->frame || p->frame == -1) p->frame = 4;
    }
    p->span_b[0] = p->state;
    p->state = 0;
    for (i = 0; i < 5; i++) {
        if (i == 4) q = belt_partner(p);
        else q = p->connection.links[i];
        if (q && q->state && !(q->flags2 & 0x800)) {
            if (jam) q->state = 0;
            if (IS_GEAR(q)) animate_gear(q, jam);
        }
    }
}
