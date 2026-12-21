#ifndef TIM2_PUZZDISP_H
#define TIM2_PUZZDISP_H
#include "field.h"

/* BCC -Y allocates the public stubs in reverse declaration order. */
void show_puzzle_title(void);
void draw_puzzle_title(WidgetPtr);
void puzzle_title_event(unsigned);

#endif
