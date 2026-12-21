/* Overlay 82. Lasers, mirrors, color mixing and receivers. */
#include "behave.h"
#include "gameheap.h"

#define MIRROR 94
#define MIXER 95

extern int drawing_laser, laser_frames[5], mixer_frames[8][4], mixer_end;
void draw_clipped(PartPtr, int);
void video_line(int, int, int, int);

/* Incoming direction by mirror frame. A 4 stops the beam. */
static int reflection[4][4] = {
    {4,4,1,3}, {0,4,4,2}, {3,1,4,4}, {4,0,2,4}
};
static int receiver_color[] = {7,3,2,6,1,4,5,0};
static int beam_color[] = {0,9,10,11,12,1,14,15};
static Point laser_port[] = {{51,26},{26,51},{-1,26},{26,-1}};
static Point mixer_port[] = {{39,20},{19,39},{1,20},{19,-1}};
static Point beam_step[] = {{592,0},{0,592},{-592,0},{0,-592}};

/* Types 91..93 share outlines. A beam is stored as a chain of points
   in the same live/saved slots used by programmable parts. */
#define MAX_BEAM 16
#define FULL_BEAM (-4096)

int init_laser(PartPtr p)
{
    Point *path;
    if (!p) {
        SHARE_VERTICES(92, 91);
        SHARE_VERTICES(93, 91);
    } else {
        path = game_calloc(MAX_BEAM, sizeof(Point));
        p->connection.links[0] = p->connection.links[2] = (PartPtr)path;
        if (!p->connection.links[0]) return 0;
    }
    return 1;
}

#define FLASH(end, steps) do { \
    if (p->frame == (end) - 1) p->frame = (end) - (steps); \
    else p->frame = (end) - 1; \
} while (0)

void update_laser(PartPtr p)
{
    if (p->state) {
        if (!(render_flags & 1)) {
            flag_part(p, 2);
            if (!p->saved_frame) FLASH(laser_frames[1], 6);
            else if (p->saved_frame == 1) FLASH(laser_frames[2], 6);
            else if (p->saved_frame == 2) FLASH(laser_frames[3], 6);
            else FLASH(laser_frames[4], 6);
        } else {
            if (p->frame == 0) p->frame = laser_frames[0];
            else if (p->frame == 1) p->frame = laser_frames[1];
            else if (p->frame == 2) p->frame = laser_frames[2];
            else if (p->frame == 3) p->frame = laser_frames[3];
            else {
                p->frame++;
                if (p->frame == laser_frames[1]) p->frame = laser_frames[0];
                else if (p->frame == laser_frames[2]) p->frame = laser_frames[1];
                else if (p->frame == laser_frames[3]) p->frame = laser_frames[2];
                else if (p->frame == laser_frames[4]) p->frame = laser_frames[3];
            }
        }
        finish_part(p);
    } else if (p->prev_frame != p->old_frame) {
        mark_beam(p);
        p->frame = p->saved_frame;
        finish_part(p);
    }
}

void reset_laser(PartPtr p)
{
    if (!laser_frames[1]) {
        laser_frames[0] = anim_start(part_anims[91], 9);
        laser_frames[1] = anim_start(part_anims[91], 4);
        laser_frames[2] = anim_start(part_anims[91], 3);
        laser_frames[3] = anim_start(part_anims[91], 2);
        laser_frames[4] = anim_start(part_anims[91], -1);
    }
    p->storage = part_types[91]->shared_storage[p->frame];
    p->vertex_count = part_types[91]->vertex_count;
    vertex_angles(p);
    trace_beam(p, p->frame);
}

void flip_laser(PartPtr p, int direction)
{
    if (direction == 15) {
        p->frame++;
        if (p->frame > 3) p->frame = 0;
    }
    p->saved_frame = p->frame;
    reset_laser(p);
    finish_part(p);
    mark_part(p, 3);
    flag_part(p, 2);
}

/* The mixer accumulates incoming color bits in the radius word. Each
   orientation has one idle frame sequence and seven active sequences. */
#define MIXER_SIDE(frame, side) do { \
    if ((frame) == mixer_frames[0][0]) side = 0; \
    else if ((frame) == mixer_frames[0][1]) side = 1; \
    else if ((frame) == mixer_frames[0][2]) side = 2; \
    else side = 3; \
} while (0)

void update_mixer(PartPtr p)
{
    register int side, end;
    int start;
    p->state = p->radius;
    p->radius = 0;
    if (p->state) {
        MIXER_SIDE(p->saved_frame, side);
        _AX = p->state;
        switch (_AX -= 1) {
        case 0: start = mixer_frames[4][side]; end = mixer_frames[5][side]; break;
        case 1: start = mixer_frames[3][side]; end = mixer_frames[4][side]; break;
        case 2:
            start = mixer_frames[7][side];
            if (side == 3) end = mixer_end;
            else end = mixer_frames[0][side + 1];
            break;
        case 3: start = mixer_frames[2][side]; end = mixer_frames[3][side]; break;
        case 4: start = mixer_frames[5][side]; end = mixer_frames[6][side]; break;
        case 5: start = mixer_frames[6][side]; end = mixer_frames[7][side]; break;
        case 6: start = mixer_frames[1][side]; end = mixer_frames[2][side]; break;
        }
        if (!(render_flags & 1)) {
            flag_part(p, 2);
            FLASH(end, 4);
        } else {
            if (p->frame >= start && p->frame < end) {
                p->frame++;
                if (p->frame == end) p->frame = start;
            } else p->frame = start;
        }
        finish_part(p);
    } else if (p->prev_frame != p->old_frame) {
        mark_beam(p);
        p->frame = p->saved_frame;
        finish_part(p);
    }
}

#define MIXER_SEQUENCE(n) do { \
    mixer_frames[n][side] = frame; \
    while (++frame && !frame_end(part_anims[MIXER], frame)) {} \
} while (0)

void reset_mixer(PartPtr p)
{
    register int frame, side;
    int direction;
    if (!mixer_frames[1][0]) {
        frame = 0;
        for (side = 0; side <= 3; side++) {
            MIXER_SEQUENCE(0);
            MIXER_SEQUENCE(1);
            MIXER_SEQUENCE(2);
            MIXER_SEQUENCE(3);
            MIXER_SEQUENCE(4);
            MIXER_SEQUENCE(5);
            MIXER_SEQUENCE(6);
            MIXER_SEQUENCE(7);
        }
        mixer_end = frame;
    }
    p->state = 0;
    p->radius = 0;
    MIXER_SIDE(p->frame, direction);
    p->storage = part_types[MIXER]->shared_storage[direction];
    vertex_angles(p);
    trace_beam(p, direction);
}

void flip_mixer(PartPtr p, int direction)
{
    if (direction == 15) {
        if (p->frame == mixer_frames[0][0]) p->frame = mixer_frames[0][1];
        else if (p->frame == mixer_frames[0][1]) p->frame = mixer_frames[0][2];
        else if (p->frame == mixer_frames[0][2]) p->frame = mixer_frames[0][3];
        else p->frame = mixer_frames[0][0];
    }
    p->saved_frame = p->frame;
    reset_mixer(p);
    finish_part(p);
    mark_part(p, 3);
    flag_part(p, 2);
}

void draw_laser(PartPtr p, int layer)
{
    register Point *v;
    register int i;
    int count;
    if (drawing_laser || (render_flags & 1)) {
        if (p->frame != p->old_frame || drawing_laser || !p->state)
            draw_sprite(p, layer);
        if (drawing_laser) return;
    } else {
        drawing_laser = 1;
        draw_clipped(p, layer);
        drawing_laser = 0;
    }
    if (p->state) {
        count = p->span_a[0];
        pen_color = fill_color = laser_color(p);
        v = p->connection.aux;
        for (i = 0; i < count; i++, v++) {
            if (count - 1 == i && p->velocity.x != FULL_BEAM)
                video_line(v->x, v->y, p->velocity.x, p->velocity.y);
            else video_line(v->x, v->y, v[1].x, v[1].y);
        }
    }
}

int laser_color(PartPtr p)
{
    if (p->type == MIXER) return beam_color[p->state];
    if (p->type == 91) return 12;
    if (p->type == 92) return 10;
    return 9;
}

void mark_beam(PartPtr p)
{
    register Point *v = p->connection.aux;
    register int i;
    for (i = 0; p->span_b[0] > i; i++, v++) {
        mark_line(v, v+1, 1);
        mark_line(v, v+1, 2);
    }
}

/* Build the static path first. Both coordinates use origin_x in TIM2. */
void trace_beam(PartPtr p, int direction)
{
    int count, reflected, edge;
    Point end;
    PartPtr q, hit;
    register Point *v = p->connection.aux;
    v->x = p->position.x - origin_x;
    v->y = p->position.y - origin_x;
    if (p->type == MIXER) {
        v->x += mixer_port[direction].x;
        v->y += mixer_port[direction].y;
    } else {
        v->x += laser_port[direction].x;
        v->y += laser_port[direction].y;
    }
    v[1].x = beam_step[direction].x + v->x;
    v[1].y = beam_step[direction].y + v->y;
    count = 1;
    do {
        end.x = v[1].x;
        end.y = v[1].y;
        reflected = 0;
        hit = 0;
        for (q = head_a; q; q = q->next) {
            if (q->type != 1 && q->type != 48 && q->type != 60 &&
                q->type != 83 && q->type != 85 && q->type != 125 &&
                q->type != 3 && q->type != 15 && q->type != 16 &&
                q->type != 37 && q->type != 55 && q->type != 73 &&
                q->type != 77 && q->type != 139 &&
                clip_beam(q, v, &end, &edge)) hit = q;
        }
        if (hit) {
            v++;
            v->x = end.x;
            v->y = end.y;
            if (hit->type == MIRROR) {
                if ((direction = reflection[direction][hit->frame]) != 4 && !edge) {
                    count++;
                    reflected = 1;
                    v[1].x = beam_step[direction].x + v->x;
                    v[1].y = beam_step[direction].y + v->y;
                }
            }
        }
    } while (count < MAX_BEAM && reflected);
    p->span_b[0] = count;
}

/* The velocity words hold the moving endpoint for the current tick. */
void check_laser(PartPtr p)
{
    int moved;
    Point end;
    if (p->state) {
        if ((p->span_a[0] = beam_contact(p, &end, &moved)) != 0) {
            p->velocity = end;
            if (moved) mark_beam(p);
        } else {
            p->span_a[0] = p->span_b[0];
            p->velocity.x = FULL_BEAM;
        }
        heat_parts(p);
    }
}

int beam_contact(PartPtr p, register Point *end, int *moved)
{
    register Point *v = p->connection.aux;
    int i, count = p->span_b[0], edge = 0;
    PartPtr q, hit = 0;
    for (i = 0; i < count; v++, i++) {
        end->x = v[1].x;
        end->y = v[1].y;
        for (q = head_a; q; q = q->next)
            if (!(q->flags2 & 0x2000) && clip_beam(q, v, end, &edge)) hit = q;
        for (q = head_b; q; q = q->next)
            if (!(q->flags2 & 0x2000) && clip_beam(q, v, end, &edge)) hit = q;
        if (hit) {
            *moved = laser_hit(p, hit, edge);
            return i + 1;
        }
        *moved = 0;
    }
    return 0;
}

/* Shorten the ray each time an edge intersects it. Receivers also
   accept a hit exactly at the far endpoint of a precomputed segment. */
int clip_beam(PartPtr p, register Point *a, register Point *b, int *edge)
{
    int found, i, x, nx, first_x, y, ny, first_y;
    int left, top, right, bottom;
    Point hit;
    Edge side, ray;
    Vertex *v;
    left = p->position.x;
    top = p->position.y;
    right = p->default_size.x + left;
    bottom = p->default_size.y + top;
    if ((a->x < left && b->x < left) || (a->x > right && b->x > right) ||
        (a->y < top && b->y < top) || (a->y > bottom && b->y > bottom)) return 0;
    i = 1;
    if ((v = p->storage) != 0) {
        first_x = x = v->x + left;
        first_y = y = v->y + top;
        nx = v[1].x + left;
        ny = v[1].y + top;
    }
    found = 0;
    while (v) {
        side.x1 = x - x;
        side.y1 = y - y;
        side.x2 = nx - x;
        side.y2 = ny - y;
        ray.x1 = a->x - x;
        ray.y1 = a->y - y;
        ray.x2 = b->x - x;
        ray.y2 = b->y - y;
        if (intersect_edges(&side, &ray, &hit)) {
            hit.x += x;
            hit.y += y;
            if (((p->type == MIXER || p->type == 96 || p->type == 148) &&
                 (a->x != hit.x || a->y != hit.y)) ||
                ((b->x != hit.x || b->y != hit.y) && (a->x != hit.x || a->y != hit.y))) {
                b->x = hit.x;
                b->y = hit.y;
                *edge = i - 1;
                found = 1;
            }
        }
        i++;
        if (p->vertex_count < i) v = 0;
        else {
            v++;
            x = nx;
            y = ny;
            if (p->vertex_count == i) {
                nx = first_x;
                ny = first_y;
            } else {
                nx = v[1].x + left;
                ny = v[1].y + top;
            }
        }
    }
    return found;
}

int laser_hit(PartPtr p, PartPtr q, int edge)
{
    int bits, moved, color;
    _AX = p->type;
    switch (_AX -= 91) {
    case 0: bits = 4; color = 1; break;
    case 1: bits = 2; color = 2; break;
    case 2: bits = 1; color = 3; break;
    case 4:
        bits = p->state;
        color = receiver_color[bits];
        break;
    }
    switch (q->type) {
    case 148:
        /* Keep this store separate from the color test in BCC. */
        ((volatile Part far *)q)->state = 1;
        moved = 0;
        break;
    case 96:
        if (q->frame % 7 == color) q->state = 1;
        moved = 0;
        break;
    case MIXER:
        if (!edge) q->radius |= bits;
        moved = 0;
        break;
    default:
        if (q->type == 4) q->state = 1;
        if (q->position.x != q->old_position.x || q->position.y != q->old_position.y ||
            q->frame != q->old_frame) moved = 1;
        else moved = 0;
    }
    return moved;
}

void heat_parts(PartPtr p)
{
    register Point *v;
    register int left;
    int count, i, top, right, bottom, x, y;
    PartPtr q;
    count = p->span_a[0];
    pen_color = fill_color = laser_color(p);
    v = p->connection.aux;
    for (i = 0; i < count; i++, v++) {
        left = v->x;
        top = v->y;
        if (count - 1 == i && p->velocity.x != FULL_BEAM) {
            right = p->velocity.x;
            bottom = p->velocity.y;
        } else {
            right = v[1].x;
            bottom = v[1].y;
        }
        if (left > right) {
            left = right;
            right = v->x;
        }
        if (top > bottom) {
            top = bottom;
            bottom = v->y;
        }
        for (q = first_candidate(0x3000); q; q = next_candidate(q, IDLE)) {
            if ((q->flags3 & 4) && !q->state) {
                x = q->position.x + q->contact.x;
                y = q->position.y + q->contact.y;
                if (left == right) {
                    if (y >= top && y <= bottom && __abs__(x - left) <= 4)
                        q->span_b[0]++;
                } else if (x >= left && x <= right && __abs__(y - top) <= 4)
                    q->span_b[0]++;
            }
        }
    }
}
