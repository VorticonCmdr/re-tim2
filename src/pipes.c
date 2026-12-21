/* Overlay 82. Pipe traversal, elbows and exit velocities. */
#include "behave.h"

#define ELBOW 57
#define POWER_PIPE 88

void turn_type_54(PartPtr, int);
void helper_a8c9(PartPtr, int);
void release_70(PartPtr, int);

/* Follow connected sections by their world-space endpoints. A second
   opposing powered section or a cycle traps the part in the pipe. */
int enter_pipe(PartPtr p, PartPtr start, int incoming)
{
    register int direction = incoming, flow;
    int out;
    PartPtr section, last;
    Point entry, exit;
    int distance = 0, reversals = 0, powered = 0, bend = 0, hops = 0;
    if ((p->flags2 & 4) && p->ropes[0]) return 0;
    section = start;
    if (section->type == POWER_PIPE) {
        powered = 1;
        flow = pipe_direction(section);
        if (flow != direction) {
            direction = flow;
            reversals = 1;
        }
    }
    while (section) {
        last = section;
        if (section->type == ELBOW) bend = 1;
        distance += (section->size.x + section->size.y) / 16;
        direction = pipe_ends(section, direction, &entry, &exit);
        out = direction;
        section = next_pipe(section, &out, &exit);
        /* TIM2 reads the type before testing the far pointer at the loop
           head, even when next_pipe has returned 0000:0000. */
        if (section->type == POWER_PIPE) {
            powered = 1;
            flow = pipe_direction(section);
            if (flow != direction) {
                direction = flow;
                reversals++;
                if (reversals > 1) section = 0;
            }
        }
        if (hops++ > 400) {
            p->flags2 |= 0x2000;
            return 1;
        }
    }
    mark_part(p, 3);
    if (bend && (p->default_size.x > 37 || p->default_size.y > 37)) {
        p->flags2 |= 0x2000;
        return 1;
    }
    if (reversals > 1)
        p->flags2 |= 0x2000;
    else {
        p->span_b[0] = distance;
        p->flags3 |= 0x4000;
        leave_pipe(last, p, out, &exit, powered, bend);
    }
    return 1;
}

/* Directions 0..3 are right, left, down and up. An entry coordinate
   of -100 keeps the wrong side of a section out of the endpoint search. */
int pipe_ends(PartPtr p, int direction, register Point *a, register Point *b)
{
    int out;
    if (p->type == ELBOW) {
        a->x = -100;
        switch (p->frame) {
        case 0:
            if (direction == 0) {
                out = 2;
                a->x = a->y = 0;
                b->x = 32; b->y = 64;
            } else if (direction == 3) {
                out = 1;
                a->x = 32; a->y = 64;
                b->x = b->y = 0;
            }
            break;
        case 1:
            if (direction == 1) {
                out = 2;
                a->x = b->y = 64;
                a->y = b->x = 0;
            } else if (direction == 3) {
                out = 0;
                a->x = b->y = 0;
                a->y = b->x = 64;
            }
            break;
        case 2:
            if (direction == 0) {
                out = 3;
                a->x = b->y = 0;
                a->y = b->x = 32;
            } else if (direction == 2) {
                out = 1;
                a->x = b->y = 32;
                a->y = b->x = 0;
            }
            break;
        case 3:
            if (direction == 1) {
                out = 3;
                a->x = 64; a->y = 32;
                b->x = b->y = 0;
            } else if (direction == 2) {
                out = 0;
                a->x = a->y = 0;
                b->x = 64; b->y = 32;
            }
        }
    } else {
        out = direction;
        if (p->type == 97 || p->type == POWER_PIPE) {
            if (!(p->size.x % 16)) {
                a->x = -100;
                a->y = b->y = 0;
                if (direction == 0) {
                    a->x = 0;
                    b->x = p->size.x;
                } else if (direction == 1) {
                    a->x = p->size.x;
                    b->x = 0;
                }
            } else {
                a->x = b->x = 0;
                a->y = -100;
                if (direction == 2) {
                    a->y = 0;
                    b->y = p->size.y;
                } else if (direction == 3) {
                    a->y = p->size.y;
                    b->y = 0;
                }
            }
        } else {
            switch (direction) {
            case 2: a->y = 0; b->y = 80; a->x = b->x = 16; break;
            case 3: b->y = 0; a->y = 80; a->x = b->x = 16; break;
            case 1: a->x = 80; b->x = 0; a->y = b->y = 16; break;
            case 0: a->x = 0; b->x = 80; a->y = b->y = 16; break;
            }
        }
    }
    a->x += p->position.x;
    a->y += p->position.y;
    b->x += p->position.x;
    b->y += p->position.y;
    return out;
}

int pipe_direction(PartPtr p)
{
    if (p->frame < part_frames[28]) {
        if (p->flags2 & 32) return 3;
        return 2;
    }
    if (p->flags2 & 16) return 1;
    return 0;
}

PartPtr next_pipe(PartPtr p, register int *direction, register Point *exit)
{
    int out;
    PartPtr q;
    Point a, b;
    for (q = head_a; q; q = q->next) {
        if ((q->type == ELBOW || q->type == 97 || q->type == 98 ||
             q->type == POWER_PIPE) && q != p) {
            out = pipe_ends(q, *direction, &a, &b);
            if (exit->x == a.x && exit->y == a.y) {
                *direction = out;
                return q;
            }
        }
    }
    return 0;
}

void leave_pipe(PartPtr section, PartPtr p, int direction, register Point *exit,
                int powered, int bend)
{
    int speed, inset;
    if (p->type == 20) speed = 0x3000;
    else if (powered) speed = 0x2000;
    else {
        speed = __abs__(p->velocity.x) + __abs__(p->velocity.y);
        speed >>= 2;
    }
    if (section->type == ELBOW) inset = 30;
    else if (section->type == 98) inset = 16;
    else inset = 32;
    switch (direction) {
    case 2:
        if (powered || bend) {
            p->velocity.x = 0;
            p->velocity.y = speed;
            if (bend) p->position.x = exit->x + 1;
        }
        if (p->default_size.y < inset) inset = p->default_size.y;
        p->position.y = exit->y - inset;
        break;
    case 3:
        if (powered || bend) {
            p->velocity.x = 0;
            p->velocity.y = -speed;
            if (bend) p->position.x = exit->x + 1;
        }
        if (p->default_size.y < inset) inset = p->default_size.y;
        p->position.y = exit->y - p->default_size.y + inset;
        break;
    case 0:
        if (powered || bend) {
            p->velocity.x = speed;
            p->velocity.y = 0;
            if (bend) p->position.y = exit->y - p->default_size.y + 37;
        }
        if (p->default_size.x < inset) inset = p->default_size.x;
        p->position.x = exit->x - inset;
        break;
    case 1:
        if (powered || bend) {
            p->velocity.x = -speed;
            p->velocity.y = 0;
            if (bend) p->position.y = exit->y - p->default_size.y + 37;
        }
        if (p->default_size.x < inset) inset = p->default_size.x;
        p->position.x = exit->x - p->default_size.x + inset;
        break;
    }
    p->prev_position = p->old_position = p->position;
    finish_part(p);
    p->prev_pos = p->old_pos = p->draw_pos;
    p->fixed_x = p->position.x;
    p->fixed_x <<= 9;
    p->fixed_y = p->position.y;
    p->fixed_y <<= 9;
    switch (p->type) {
    case 54: turn_type_54(p, direction); break;
    case 109: helper_a8c9(p, direction); break;
    case 70: release_70(p, direction); break;
    }
}
