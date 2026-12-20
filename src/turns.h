#ifndef TIM2_TURNS_H
#define TIM2_TURNS_H

#include "events.h"

/* The animation fields immediately follow the common widget header. */
typedef struct Digit {
    int animation, unknown02, unknown04, frame;
} Digit;

typedef char check_widget_size[sizeof(Widget) == 40 ? 1 : -1];

extern int score_a, score_b;

int load_interface(char *, int);
void unload_interface(int, int);

#endif
