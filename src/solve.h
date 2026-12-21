#ifndef TIM2_SOLVE_H
#define TIM2_SOLVE_H
#include "parts.h"

/* The simulation accesses the same eight records at DS:7898. */
typedef struct Goal {
    PartPtr part;
    int first, last, count;
    int x, y, w, h;
} Goal;
typedef char check_goal_size[sizeof(Goal) == 18 ? 1 : -1];

extern Goal goals[8];
extern unsigned goals_enabled, goal_delay;

/* Declaration order fixes the public entry slots in the resident stub. */
void clear_goals(void);
void read_goals(int, int);
void write_goals(int);
void remove_goal(void);
int has_goals(void);
void remap_goal(PartPtr);
void set_advanced_goals(int);
int advanced_goals(void);
void edit_goals(void);
#endif
