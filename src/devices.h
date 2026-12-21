#ifndef TIM2_DEVICES_H
#define TIM2_DEVICES_H
#include "parts.h"

#define SHARE_VERTICES(to, from) do { \
    part_types[to]->shared_storage = part_types[from]->shared_storage; \
    part_types[to]->vertex_count = part_types[from]->vertex_count; \
} while (0)

/* Overlay 82. BCC -Y allocates the public stubs in reverse declaration order. */
void rectangle_vertices(PartPtr);
void inset_vertices(PartPtr);
void resize_rectangle(PartPtr);
int init_wall(PartPtr);
void wall_vertices(PartPtr);
void resize_wall(PartPtr);
void flip_wall(PartPtr, int);
int init_rope(PartPtr);
int init_two_anchors(PartPtr);
int init_anchor(PartPtr);

int enter_pipe(PartPtr, PartPtr, int);
int pipe_direction(PartPtr);
int pipe_ends(PartPtr, int, Point *, Point *);
PartPtr next_pipe(PartPtr, int *, Point *);
void leave_pipe(PartPtr, PartPtr, int, Point *, int, int);
void activate_nearby(PartPtr, int, int, int, int);

int collide_gear(PartPtr);
void reset_gear(PartPtr);
void update_gear(PartPtr);
int propagate_gear(PartPtr, PartPtr, int, int);
void animate_gear(PartPtr, int);

int init_laser(PartPtr);
void reset_laser(PartPtr);
void flip_laser(PartPtr, int);
void update_laser(PartPtr);
void reset_mixer(PartPtr);
void flip_mixer(PartPtr, int);
void update_mixer(PartPtr);
void check_laser(PartPtr);
void draw_laser(PartPtr, int);
int laser_color(PartPtr);
void mark_beam(PartPtr);
void trace_beam(PartPtr, int);
int beam_contact(PartPtr, Point *, int *);
int clip_beam(PartPtr, Point *, Point *, int *);
int laser_hit(PartPtr, PartPtr, int);
void heat_parts(PartPtr);

int init_material(PartPtr);
void reset_material(PartPtr);
void roll_material(PartPtr);
void idle_animation(PartPtr);
void reset_ball(PartPtr);
void roll_ball(PartPtr);
void roll_small_ball(PartPtr);
void damp_velocity(PartPtr);
int rolling_frames(PartPtr);

#endif
