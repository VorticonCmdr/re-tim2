#ifndef TIM2_EVENTS_H
#define TIM2_EVENTS_H
#include "field.h"

enum {
    ALWAYS_CALL = 1, WIDGET_NEW = 4, DISABLED = 8,
    DEFAULT_WIDGET = 16, CANCEL_WIDGET = 32
};
enum { STOP_DISPATCH = 1, NOTIFY = 2 };
typedef void (*Notify)(int);

#define TAB_LIMIT 512
extern int far tab_order[TAB_LIMIT];
extern WidgetPtr capture, front_widget, back_widget, current_widget;
extern int caret_limit, widget_removed, widgets_added, focus_id;

int add_widget(WidgetPtr);
WidgetPtr remove_widget(int, unsigned);
unsigned enable_widget(int, unsigned);
unsigned clear_widget_flags(int, unsigned);
int set_widget_dirty(int, unsigned, int);
void dispatch_events(unsigned, Notify);
int draw_widgets(int);
WidgetPtr next_widget(int, unsigned);
int position_caret(int, int, Notify);
int regroup_widgets(int, unsigned, unsigned);
int widget_order(int, int, int far *);
void clear_order(int far *);
int move_focus(int, int, unsigned, int);
int focus_default(unsigned, int);
int cancel_widget(unsigned);
int in_tab_order(int);
int mouse_position(int, int);
void read_input(void);

#endif
