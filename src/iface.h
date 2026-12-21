#ifndef TIM2_IFACE_H
#define TIM2_IFACE_H
#include "events.h"
#include "text.h"

typedef void (*WidgetDraw)(WidgetPtr);
typedef int (*WidgetEvent)(WidgetPtr, int);
typedef struct WidgetClass {
    void (*load)(WidgetPtr, int);
    void (*release)(WidgetPtr);
    WidgetDraw draw;
    WidgetEvent callback;
    unsigned size;
} WidgetClass;

/* Variable-length records have a 40-byte Widget header. The class
   determines the size of the data immediately following it. */
typedef struct WidgetAnim {
    int animation, start;
    unsigned count, frame;
    int x, y;
} WidgetAnim;
typedef struct ToggleWidget {
    WidgetAnim anim;
    int selected;
} ToggleWidget;
typedef struct CustomWidget {
    WidgetAnim anim;
    WidgetDraw draw;
    WidgetEvent callback;
} CustomWidget;
typedef struct EditWidget {
    WidgetAnim anim;
    TextBox box;
    int active_style, active_color, active_font;
} EditWidget;

/* 44D4:0000. The captured editor saves the inactive appearance and
   both text positions. The goal bar also checks the redraw counters. */
typedef struct EditState {
    int saved_font, saved_style, saved_color;
    Text pos, old_pos;
    int focus_update, text_update, caret_update;
    int caret_x, caret_y, caret_height;
} EditState;

#ifndef DEFINE_EDIT_STATE
extern EditState far edit_state;
#endif

typedef char check_widget_size[sizeof(Widget) == 40 ? 1 : -1];
typedef char check_edit_state_size[sizeof(EditState) == 26 ? 1 : -1];
typedef char check_class_size[sizeof(WidgetClass) == 18 ? 1 : -1];
typedef char check_anim_size[sizeof(WidgetAnim) == 12 ? 1 : -1];
typedef char check_toggle_size[sizeof(ToggleWidget) == 14 ? 1 : -1];
typedef char check_custom_size[sizeof(CustomWidget) == 20 ? 1 : -1];
typedef char check_edit_size[sizeof(EditWidget) == 42 ? 1 : -1];

#define TOGGLE_WIDGET 3
#define EDIT_WIDGET 4
#define ANIM(w) ((WidgetAnim far *)((w) + 1))
#define TOGGLE(w) ((ToggleWidget far *)((w) + 1))
#define EDIT(w) ((EditWidget far *)((w) + 1))

int load_interface(char *, int);
int unload_interface(int, unsigned);
int widget_bounds(int, int, Rect far *);
int set_widget_frame(int, int);
void draw_widget_frame(WidgetPtr);
int bind_widget(int, WidgetEvent, WidgetDraw);
int custom_event(WidgetPtr, int);
void draw_custom(WidgetPtr);
void init_button(WidgetPtr, int);
int toggle_event(WidgetPtr, int);
int set_toggle(int, int);
int button_event_handler(WidgetPtr, int);
void init_edit(WidgetPtr, int);
int edit_event(WidgetPtr, int);
void draw_edit(WidgetPtr);
Text get_edit_text(int);
int set_edit_text(int, Text, unsigned);
int set_edit_font(int, int);
void move_interface(int, int, int);

typedef struct WidgetAdjustment {
    int id;
    unsigned flags;
} WidgetAdjustment;
void adjust_widgets(WidgetAdjustment far *, int, int);
#endif
