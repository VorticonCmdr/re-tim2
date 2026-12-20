/* 4441:0000. Click timeout in timer ticks and keypad motion in pixels. */
#define DEFINE_MOUSE_STATE
#include "mstate.h"

int ms_delay = 4;
int ms_step = 4;

/* 0004 and 0028. The two display pages and two mouse buttons have
   independent state. */
CursorPage ms_page[2] = {{0}, {0}};
ButtonState ms_button[2] = {{0}, {0}};

/* 0038. The frame list is a near pointer. Hotspots and the palette
   are far pointers. */
Bitmap ** ms_frames = 0;
unsigned ms_count = 0;
Point far * ms_hotspots = 0;
unsigned ms_capacity = 0;
int ms_selected = 0;
int ms_hidden = 0;
void far * ms_palette = 0;
int ms_lock = 0;
int ms_from_mouse = 0;
int ms_left = 0;
int ms_right = 0;
int ms_flags = 0;
int ms_flipping = 0;
int ms_replace = 0;
char ms_reserved[8] = {0};

/* 0060. Each tag occupies five bytes. iff_write emits only the first
   four. The three capture parameters start at odd offset 0079. */
char ms_form[5] = "FORM";
char ms_ilbm[5] = "ILBM";
char ms_bmhd[5] = "BMHD";
char ms_cmap[5] = "CMAP";
char ms_body[5] = "BODY";
unsigned ms_colors = 0;
unsigned ms_planes = 0;
unsigned ms_height = 0;
