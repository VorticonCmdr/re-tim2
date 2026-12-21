/* Overlay 66. Capture the game page and leave it selected as the work page. */
#include "field.h"

extern int work_page;
void select_default_cursor(void);
void snapshot(char far *);
void restore_cursor(void);

void capture_screen(char *name)
{
    select_default_cursor();
    work_page = game_page;
    snapshot(name);
    restore_cursor();
}
