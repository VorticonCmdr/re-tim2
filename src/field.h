#ifndef TIM2_FIELD_H
#define TIM2_FIELD_H

#include "parts.h"

#define CURSOR_COUNT 50

typedef struct Rect {
    int x, y, w, h;
} Rect;

typedef struct Widget far *WidgetPtr;
typedef struct Widget {
    WidgetPtr prev, next, sibling;
    int id;
    unsigned type;
    unsigned group;
    int cursor;
    Rect bounds;
    void (*draw)(WidgetPtr);
    int (*callback)(WidgetPtr, int);
    unsigned flags;
    int dirty;
} Widget;

typedef struct Bitmap {
    unsigned segment, pixels, mask;
    int width, height;
} Bitmap;

typedef struct Region {
    struct Region *next;
    int left, top, right, bottom;
    unsigned area;
    int delay;
} Region;

typedef char check_point_size[sizeof(Point) == 4 ? 1 : -1];
typedef char check_region_size[sizeof(Region) == 14 ? 1 : -1];

extern int screen_width, screen_height, game_page, draw_page;
extern int clip_left, clip_right, clip_top, clip_bottom;
extern int full_left, full_right, full_top, full_bottom;
extern int port_left, port_right, port_top, port_bottom;
extern unsigned char port_enabled, fill_style, fill_color, pen_color, player_color;
extern int pointer_x, pointer_y, mode, action, sound_id;
extern unsigned level_number, tool;
extern int outline_style, line_color;
extern Point line_start, line_end;
extern Region *regions, *free_regions, *region_pool, *cleared_regions;
extern int part_anims[];

extern int buttons, other_buttons, key_code, scan_code, key_down, modifiers;
extern void (*modal_a)(void), (*modal_b)(void);

int cursor_mode(int, int);
WidgetPtr find_widget(int);
void mouse_update(int, int);
WidgetPtr find_group(WidgetPtr, int, int);
Bitmap far *get_bitmap(int, int);
void blit_bitmap(Bitmap far *, int, int, int);
void fill_box(int, int, int, int);
void stipple_rect(int, int, int, int, int);
int draw_anim(int, int, int, int, int);
int anim_start(int, int);
int frame_end(int, int);
int anim_bounds(int, int, Rect far *);
int rope_slack(PartPtr, Rope *, int);

int show_dialog(int, unsigned, unsigned, unsigned, int);
void init_goal_bar(void);
void close_goal_bar(void);
void update_scoreboard(void);
void set_player_banner(void);
void refresh_turn_clock(void);
int edit_goal(int);
void paint_goal_bar(void);

void far *load_palette(char *);
void far *set_palette(void far *);
void free_palette(void far *);
void mouse_palette(void far *);
void ensure_split_screen(void);
void refresh_mouse(void);
void wait_release(void);
void poll_input(void);
void use_clip(void);
void use_full_clip(void);
void reset_clip(void);
void paint_field(void);
void present_frame(void);
void finish_frame(int);
void capture_screen(char *);
void draw_field(int);
void draw_preview(void);

int init_regions(int);
void close_regions(void);
void recycle_regions(void);
void flag_damaged_parts(void);
void clear_dirty_regions(void);
void draw_parts(int);
void draw_layer(int);
void draw_outline(PartPtr, int, int);
void draw_line(int, int, int, int, int);
void mark_connections(PartPtr, int);
void mark_part(PartPtr, int);
void mark_area(Point *, Point *, int);
void mark_line(Point *, Point *, int);
void refresh_cleared_regions(void);
void release_cleared_regions(void);
void redraw_rect(Rect far *, int);

int update_joints(PartPtr);
void draw_joints(PartPtr);
void mark_selected_joints(PartPtr);
int joints_hit_region(PartPtr, Region *);

#endif
