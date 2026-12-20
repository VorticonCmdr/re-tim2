#ifndef TIM2_FIELD_H
#define TIM2_FIELD_H

#include "parts.h"

typedef struct Rect {
    int x, y, w, h;
} Rect;

typedef struct Widget far *WidgetPtr;
typedef struct Widget {
    WidgetPtr prev, next, sibling;
    int id, unknown0e;
    unsigned group;
    int unknown12;
    Rect bounds;
    void (*draw)(WidgetPtr);
    void (*callback)(WidgetPtr, int);
    int unknown24, dirty;
} Widget;

typedef struct Region {
    struct Region *next;
    int left, top, right, bottom;
    unsigned area;
    int delay;
} Region;

extern int screen_width, screen_height, game_page, draw_page;
extern int clip_left, clip_right, clip_top, clip_bottom;
extern int full_left, full_right, full_top, full_bottom;
extern int port_left, port_right, port_top, port_bottom;
extern unsigned char port_enabled, fill_style, fill_color, pen_color, player_color;
extern int pointer_x, pointer_y, mode, action, sound_id;
extern unsigned level_number, tool;
extern int outline_style, line_color;
extern Point line_start, line_end;
extern Region *regions, *free_regions, *region_pool;

extern int buttons, other_buttons, key_code, scan_code, key_down, modifiers;
extern WidgetPtr modal_a, modal_b;

int cursor_mode(int, int);
WidgetPtr find_widget(int);
void mouse_update(int, int);
void sound_0ac9(void);
void turn_074c(void);
void wait_release(void);
void poll_input(void);
void use_clip(void);
void use_full_clip(void);
void reset_clip(void);
void paint_field(void);
void present_frame(void);
void finish_frame(int);
void recycle_regions(void);
void draw_selection(void);
void draw_changes(void);
void draw_parts(int);
void draw_layer(int);
void draw_outline(PartPtr, int, int);
void draw_line(int, int, int, int, int);
void mark_area(Point *, Point *, int);
void mark_line(Point *, Point *, int);
void frame_19ec(void);
void frame_16cf(void);
void redraw_rect(Rect far *, int);

#endif
