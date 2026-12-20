#ifndef TIM2_HELP_H
#define TIM2_HELP_H

/* The tutorial walks these bits from low to high. */
enum {
    STEP_INTRO = 1, STEP_PARTS = 2, STEP_SOUND = 4, STEP_GOAL_TEXT = 8,
    STEP_NAME = 16, STEP_CONDITIONS = 32, STEP_HINTS = 64,
    STEP_LOCK = 128, STEP_UNLOCK = 256, STEP_SAVE = 512, STEP_FINISH = 1024
};

void show_help(int);
void mark_tutorial_step(int);
void reset_tutorial(void);

#endif
