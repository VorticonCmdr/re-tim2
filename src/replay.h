#ifndef TIM2_REPLAY_H
#define TIM2_REPLAY_H
#include "events.h"

typedef struct InputState {
    int buttons, other_buttons, pointer_x, pointer_y;
    int mouse_x, mouse_y, key_down, modifiers;
} InputState;

extern char replay_name[80], record_name[80];
extern InputState replay_state, record_state;
extern int replay_file, record_file, first_record;
extern int mouse_x, mouse_y, restrict_mouse, input_active;
int open_output(char *, char *);
int close_output(int);
int resource_eof(int);
char far *far_copy(char far *, const char far *);
unsigned read_u16(int);
int write_u16(int, unsigned);
int set_replay(char *, int);
int set_recording(char *, int);
void replay_input(void);
void record_input(void);

#define INPUT_FIELDS(F) \
    F(1, buttons) F(2, other_buttons) F(4, pointer_x) F(8, pointer_y) \
    F(16, mouse_x) F(32, mouse_y) F(64, key_down) F(128, modifiers)

#endif
