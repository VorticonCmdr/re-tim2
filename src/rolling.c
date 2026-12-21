/* Overlay 82. Programmable material properties, rolling and drag. */
#include "behave.h"
#include "progpart.h"
#include "gameheap.h"

void environment_forces(int *, int *);
int relative_acceleration(int, int, int);

static int idle_delay = 120;

/* Type 87 stores the same near allocation in the live and saved links. */
int init_material(PartPtr p)
{
    register Material *m;
    if (p) {
        if (!p->connection.links[0]) {
            m = game_calloc(1, sizeof(Material));
            p->connection.links[0] = p->connection.links[2] = (PartPtr)m;
            if (!p->connection.links[0]) return 0;
        }
        m = p->connection.aux;
        p->frame = anim_start(part_anims[87], 5);
        p->saved_frame = p->frame;
        m->density = part_types[p->type]->density;
        m->bounce = part_types[p->type]->bounce;
        m->friction = part_types[p->type]->friction;
    }
    return 1;
}

void reset_material(PartPtr p)
{
    int g, air;
    register Material *m = p->connection.aux;
    environment_forces(&g, &air);
    m->acceleration = relative_acceleration(m->density, air, g);
    p->storage = part_types[p->type]->shared_storage[0];
    vertex_angles(p);
    finish_part(p);
    p->span_a[0] = 0;
    p->span_b[0] = 0;
}

/* Accumulate horizontal travel in pixels. Free rolling retains the
   last increment, with twice the rate for the smaller balls. */
#define ROLL(scale) do { \
    if (p->flags & 1) { \
        delta = p->position.x - p->prev_position.x; \
        p->span_b[0] = delta * (scale); \
        p->span_a[0] += delta; \
    } else if (p->flags & 2) { \
        delta = p->velocity.x >> 9; \
        p->span_b[0] = delta / (2 / (scale)); \
        p->span_a[0] += delta; \
    } else p->span_a[0] += p->span_b[0]; \
} while (0)

void roll_material(PartPtr p)
{
    int delta;
    if (p->frame >= 5 && p->frame <= 20) {
        ROLL(2);
        p->frame = p->saved_frame + ((p->span_a[0] / 6) & 7);
    }
}

void reset_ball(PartPtr p)
{
    p->storage = part_types[p->type]->shared_storage[0];
    vertex_angles(p);
    p->span_a[0] = 0;
    p->span_b[0] = 0;
}

void roll_ball(PartPtr p)
{
    int delta;
    ROLL(1);
    p->frame = p->type == 9 ? (p->span_a[0] / 6) & 15 : (p->span_a[0] / 6) & 7;
}

void roll_small_ball(PartPtr p)
{
    int delta;
    ROLL(2);
    p->frame = (p->span_a[0] / 6) & 7;
}

void idle_animation(PartPtr p)
{
    if (render_flags & 1) {
        if (p->frame) {
            p->frame++;
            if (frame_end(part_anims[43], p->frame) == -1) p->frame = 0;
        } else {
            idle_delay--;
            if (idle_delay <= 0) {
                p->frame++;
                idle_delay = random_word() % 200 + 40;
            }
        }
    }
}

#define DAMP(v) do { \
    if (v > 0) { \
        v -= 8; \
        if (v < 0) v = 0; \
    } else if (v < 0) { \
        v += 8; \
        if (v > 0) v = 0; \
    } \
} while (0)

void damp_velocity(PartPtr p)
{
    if (gravity) {
        p->velocity.x -= p->velocity.x >> 8;
        p->velocity.y -= p->velocity.y >> 8;
        DAMP(p->velocity.x);
        DAMP(p->velocity.y);
    }
}

int rolling_frames(PartPtr p)
{
    int bits;
    switch (p->type) {
    case 0: case 9: case 68:
        bits = 4;
        break;
    case 87:
        if (p->frame < 5 || p->frame > 20) {
            bits = 0;
            break;
        }
    case 28: case 44:
        bits = 3;
        break;
    default:
        bits = 0;
    }
    return bits;
}
