/* 1436:0CDE. Reset the level and the 281 part descriptors. */
#include "hints.h"
#include "solve.h"
#include "parts.h"
#include "help.h"

extern int action, level_state, level_dirty;
extern char level_name[], level_goal[], status_color;
extern unsigned char player_color;
int show_cursor(int);

void reset_level(void)
{
    origin_x = 0;
    origin_y = 0;
    clear_goals();
    clear_parts();
    clear_hints();
    reset_tutorial();
    level_state = 0;
    head_a = tail_a = 0;
    head_b = tail_b = 0;
    head_c = tail_c = 0;
    reset_parts();
    level_name[0] = 0;
    level_goal[0] = 0;
    status_color = 0;
    player_color = 3;
    level_dirty = 1;
    saved_x = origin_x;
    saved_y = origin_y;
    action = IDLE;
    show_cursor(-1);
}

/* 1436:0D7A. Two operations supplied by overlay 68. */
void prepare_entry(int index);
void clear_entry(int index);
void overlay_prepare(int index);
void overlay_clear(int index);

void prepare_all(void)
{
    int i;
    for (i = 0; i < PART_TYPE_COUNT; i++)
        prepare_entry(i);
}

void prepare_entry(int index)
{
    clear_entry(index);
    overlay_prepare(index);
}

void clear_all(void)
{
    int i;
    for (i = 0; i < PART_TYPE_COUNT; i++)
        clear_entry(i);
}

void clear_entry(int index)
{
    overlay_clear(index);
}
