#ifndef TIM2_SIM_H
#define TIM2_SIM_H

#include "field.h"

typedef struct Edge {
    int x1, y1, x2, y2;
} Edge;

extern PartPtr picked_part;
extern int active_handle, handle_x, handle_y;
extern int field_left, field_right, field_top, field_bottom;
extern int render_flags;
extern PartPtr drag_a, drag_b, drag_c;

int link_slot(PartPtr, PartPtr);
int rope_length(Rope *, int, int);
void orient_pulley(PartPtr);
void find_neighbors(PartPtr, unsigned, int, int, int, int);
int trig_x(int);
int trig_y(int);
int angle16(int, int);
int atan_lookup(int);
long signed_product(int, int);
void rotate_vector(int *, int *, int);
int vector_angle(long, long);
void adjust_edge(Edge *);
int intersect_edges(Edge *, Edge *, Point *);
int edges_cross(PartPtr, PartPtr);
int contains_center(PartPtr, PartPtr);
PartPtr front_part(PartPtr, PartPtr);
PartPtr first_candidate(unsigned);
PartPtr next_candidate(PartPtr, unsigned);
void part_bounds(PartPtr, Rect far *);
int belt_active(Belt *);
void flag_part(PartPtr, int);
void finish_part(PartPtr);
void detach_part(PartPtr);
int in_playfield(void);
int __abs__(int);

#endif
