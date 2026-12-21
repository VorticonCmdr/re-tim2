#ifndef TIM2_PROGDATA_H
#define TIM2_PROGDATA_H

/* 422B:0FE0. Both modules use byte alignment for the two trailing words. */
#define MAX_PUZZLES 250
#define NAME_SIZE 20
#define BIN_COUNT 6

typedef struct Progress {
    char name[NAME_SIZE], second_name[NAME_SIZE];
    long id;
    unsigned count, current, group_start[BIN_COUNT + 1];
    unsigned char volume, music, effects;
    unsigned char status[MAX_PUZZLES];
    unsigned option, render_flags;
} Progress;
typedef char check_progress[sizeof(Progress) == 319 ? 1 : -1];

#endif
