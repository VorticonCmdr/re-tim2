#ifndef TIM2_HINTS_H
#define TIM2_HINTS_H
#include "field.h"

extern WidgetPtr active_hint;

/* Borland assigns overlay 65's entry slots in reverse declaration order. */
void show_hint_box(void);
void read_hints(int, int);
void write_hints(int);
void clear_hints(void);
int count_hints(void);
void show_hints(int);
void hide_hints(void);
int hints_visible(void);
void draw_hint_handles(void);

#endif
