#ifndef TIM2_MSTATE_H
#define TIM2_MSTATE_H
#include "field.h"

typedef struct CursorPage {
    int requested, drawn;
    int x, y, w, h, lower;
    void far *background;
} CursorPage;

typedef struct ButtonState {
    int event, down, clicks, ticks;
} ButtonState;

/* 4441:0000. These must remain separate far objects. BCC can reuse a
   segment load for repeated accesses to the same object. */
typedef char check_cursor_page[sizeof(CursorPage) == 18 ? 1 : -1];
typedef char check_button_state[sizeof(ButtonState) == 8 ? 1 : -1];
#ifndef DEFINE_MOUSE_STATE
extern int far ms_delay;
extern int far ms_step;
extern CursorPage far ms_page[2];
extern ButtonState far ms_button[2];
extern Bitmap ** far ms_frames;
extern unsigned far ms_count;
extern Point far * far ms_hotspots;
extern unsigned far ms_capacity;
extern int far ms_selected;
extern int far ms_hidden;
extern void far * far ms_palette;
extern int far ms_lock;
extern int far ms_from_mouse;
extern int far ms_left;
extern int far ms_right;
extern int far ms_flags;
extern int far ms_flipping;
extern int far ms_replace;
extern char far ms_reserved[8];
extern char far ms_form[5];
extern char far ms_ilbm[5];
extern char far ms_bmhd[5];
extern char far ms_cmap[5];
extern char far ms_body[5];
extern unsigned far ms_colors;
extern unsigned far ms_planes;
extern unsigned far ms_height;
#endif
extern int video_rows, split_rows, work_page, page_base, mouse_visible, restrict_mouse;
extern signed char video_mode;
int mouse_position(int, int);
int show_cursor(int);
void hide_cursor(void);
void present_page(int);
#endif
