#ifndef TIM2_HINTDATA_H
#define TIM2_HINTDATA_H

/* 422B:0672. Both the definitions and the editor use byte alignment. */
#define MAX_HINTS 8
#define HINT_LENGTH 255
typedef struct Hint {
    int x, y, direction;
    char text[HINT_LENGTH];
} Hint;
typedef char check_hint[sizeof(Hint) == 261 ? 1 : -1];

#endif
