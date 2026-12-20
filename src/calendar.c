/* 1A31:4D93. Playfield mouse controls and seasonal flags. */
#include "sim.h"

extern int restrict_mouse, mouse_hidden;
extern int holiday, valentines, st_patricks, halloween, christmas;
struct date { int year; unsigned char day, month; };
void getdate(struct date *);
void hide_cursor(void);
int show_cursor(int);

int in_playfield(void)
{
    if (!restrict_mouse && pointer_x >= field_left && pointer_x <= field_right &&
            pointer_y >= field_top && pointer_y <= field_bottom)
        return 1;
    return 0;
}

void show_pointer(void)
{
    mouse_hidden = 0;
    hide_cursor();
}

void hide_pointer(void)
{
    mouse_hidden = 1;
    show_cursor(-1);
}

void init_holidays(void)
{
    struct date today;
    valentines = st_patricks = halloween = christmas = holiday;
    getdate(&today);
    if (today.month == 2 && today.day == 14) valentines = 1;
    if (today.month == 3 && today.day == 17) st_patricks = 1;
    if (today.month == 10 && today.day == 31) halloween = 1;
    if (today.month == 12 && today.day == 25) christmas = 1;
}
