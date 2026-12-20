/* 226E:0004. Goal strip and two-player scoreboard. */
#include "turns.h"

typedef struct WidgetClass {
    char unknown00[8];
    void (*draw)(WidgetPtr);
    void (*callback)(WidgetPtr, int);
    int size;
} WidgetClass;

typedef char check_class_size[sizeof(WidgetClass) == 18 ? 1 : -1];

extern WidgetClass far widget_types[];
extern int widget_group, level_dirty, video_rows, player, timed_ticks, bar_hidden;
void set_widget_frame(int, int);
void draw_goal_widget(WidgetPtr);

void init_goal_bar(void)
{
    WidgetPtr w;
    unsigned saved;

    if (!widget_group) {
        saved = level_number;
        level_number = 4000;
        if (mode != 2)
            widget_group = load_interface("GOALBAR.ITF", 0);
        else
            widget_group = load_interface("GOALHBAR.ITF", 0);
        level_number = saved;
        if (widget_group) {
            if (mode == 1 || mode == 6)
                widget_order(9002, 0, 0);
            for (w = find_group(find_widget(0), widget_group, 0); w; w = w->sibling) {
                w->draw = draw_goal_widget;
                w->dirty = 1;
            }
            if (mode == 2)
                set_player_banner();
            event_101c(0, widget_group, 0);
            level_dirty = 1;
        }
    }
}

void close_goal_bar(void)
{
    if (widget_group) {
        unload_interface(0, widget_group);
        widget_group = 0;
    }
}

void draw_goal_widget(WidgetPtr w)
{
    int page, enabled, left, right, top, bottom;

    if (video_rows && widget_types[w->type].draw) {
        page = draw_page;
        draw_page = 0xa000;
        enabled = port_enabled;
        port_enabled = 1;
        left = port_left;
        port_left = 0;
        right = port_right;
        port_right = screen_width - 1;
        top = port_top;
        port_top = 0;
        bottom = port_bottom;
        port_bottom = video_rows - 1;
        widget_types[w->type].draw(w);
        draw_page = page;
        port_enabled = enabled;
        port_left = left;
        port_right = right;
        port_top = top;
        port_bottom = bottom;
    }
}

/* The countdown is in 60 Hz ticks. Only the five numeric widgets
   below use this callback. */
int update_digit(WidgetPtr w, int event)
{
    Digit far *data;
    int value;

    (void)event;
    switch (w->id) {
    case 9006: value = score_b; break;
    case 9005: value = score_a; break;
    case 9007: value = (unsigned)timed_ticks / 600; break;
    case 9008: value = (unsigned)timed_ticks / 60 % 10; break;
    case 9009: value = (unsigned)timed_ticks / 6 % 10; break;
    }
    data = (Digit far *)(w + 1);
    if (data->frame != value) {
        data->frame = value;
        if (!bar_hidden)
            w->dirty = 1;
    }
    return 0;
}

void update_scoreboard(void)
{
    if (mode == 2) {
        update_digit(find_widget(9006), 0);
        update_digit(find_widget(9005), 0);
        update_digit(find_widget(9007), 0);
        update_digit(find_widget(9008), 0);
        update_digit(find_widget(9009), 0);
    }
}

void set_player_banner(void)
{
    int anim = ((Digit far *)(find_widget(9002) + 1))->animation;
    set_widget_frame(9002, anim_start(anim, player + 3));
}

void refresh_turn_clock(void)
{
    WidgetPtr w;

    w = find_widget(9008);
    update_digit(w, 0);
    w = find_widget(9007);
    update_digit(w, 0);
}

/* 226E:0336. Temporarily replace the goal text with a type 4 editor. */
typedef struct GoalEditor {
    Widget w;
    int unknown28, unknown2a;
    char unknown2c[8];
    int style, font;
    Rect bounds;
    int colors, spacing;
    char far *text;
    int limit, unknown4a;
    int base_style, base_spacing, base_font;
} GoalEditor;

typedef char check_editor_size[sizeof(GoalEditor) == 82 ? 1 : -1];

extern GoalEditor editor;
extern WidgetPtr capture;
extern Rect edit_damage[2];
extern char level_goal[400];
extern int far edit_update[2];
extern int editing_goal, state_6716, turn, level_state, mode_flag;
extern int work_page, page_base, system_font, mouse_visible, restrict_mouse;

void show_level_text(int);
void add_widget(WidgetPtr);
void remove_widget(int, int);
void position_caret(int, int, int, int);
void dispatch_events(int, void (*)(void));
void mouse_rect(int, int, int, int);
void hide_cursor(void);
int show_cursor(int);
void set_delay(int);
void draw_alt_goal(int);

#define GOAL_EDITOR (-536)
#define OVER_GOAL(w) ((w)->bounds.x <= pointer_x && \
                      (w)->bounds.x + (w)->bounds.w > pointer_x && \
                      (w)->bounds.y <= pointer_y && \
                      (w)->bounds.y + (w)->bounds.h > pointer_y)

int edit_goal(int force)
{
    WidgetPtr w;
    Rect r;
    int i;

    w = find_widget(9001);
    if (!force && w && state_6716 != 6 && (buttons & 2) && OVER_GOAL(w) &&
        level_number <= 5000 && mode != 1 && mode != 6 && mode != 8 &&
        !(tool & 0x8000) && !capture) {
        show_level_text(turn + 5000);
        buttons = 0;
    }
    if ((mode != 1 && mode != 6) || (tool & 0x8000))
        return 0;
    w = find_widget(9001);
    /* poll_input can re-enter while the editor owns the mouse. */
    if (!force && (editing_goal || !(buttons & 2) || (mode != 1 && mode != 6) ||
                   !OVER_GOAL(w) || level_number > 5000 || capture == &editor.w))
        return capture == &editor.w;

    draw_page = game_page;
    work_page = 0xa000;
    hide_cursor();
    mouse_rect(0, 0, screen_width, video_rows);
    show_cursor(0);
    work_page = page_base;

    editor.w.prev = 0;
    editor.w.next = 0;
    editor.w.id = GOAL_EDITOR;
    editor.w.type = 4;
    editor.w.group = GOAL_EDITOR;
    editor.w.unknown12 = -3;
    editor.w.bounds.x = w->bounds.x;
    editor.w.bounds.y = w->bounds.y + 1;
    editor.w.bounds.w = w->bounds.w;
    editor.w.bounds.h = w->bounds.h;
    editor.w.draw = widget_types[4].draw;
    editor.w.callback = widget_types[4].callback;
    editor.w.flags = 0;
    editor.w.dirty = 2;
    editor.unknown28 = 0;
    editor.unknown2a = 3;
    editor.base_style = 0;
    editor.base_spacing = 5;
    editor.base_font = system_font;
    editor.style = editor.base_style;
    editor.font = editor.base_font;
    editor.spacing = editor.base_spacing;
    editor.bounds.x = editor.w.bounds.x;
    editor.bounds.y = editor.w.bounds.y;
    editor.bounds.w = editor.w.bounds.w;
    editor.bounds.h = editor.w.bounds.h;
    editor.colors = 0x702;
    editor.text = level_goal;
    editor.limit = sizeof(level_goal);
    w = &editor.w;
    add_widget(w);
    key_down = scan_code = key_code = 0;
    if (force)
        position_caret(editor.w.id, sizeof(level_goal), 0, 0);
    do {
        editing_goal = 1;
        dispatch_events(GOAL_EDITOR, 0);
        if (key_down)
            level_state = 1;
        draw_page = game_page;
        w->draw(w);
        if (edit_update[0] || edit_update[1]) {
            work_page = game_page;
            draw_page = 0xa000;
            if (mouse_visible)
                hide_cursor();
            mouse_rect(w->bounds.x, w->bounds.y, w->bounds.w, w->bounds.h);
            show_cursor(0);
        } else {
            work_page = game_page;
            draw_page = 0xa000;
            for (i = 0; i < 2; i++) {
                if (edit_damage[i].h) {
                    if (mouse_visible)
                        hide_cursor();
                    mouse_rect(edit_damage[i].x - 2, edit_damage[i].y - 1,
                               edit_damage[i].w + 4, edit_damage[i].h + 2);
                    edit_damage[i].h = 0;
                }
            }
            show_cursor(-1);
        }
        work_page = page_base;
        set_delay(3);
        poll_input();
        if (!restrict_mouse)
            pointer_y = screen_height;
    } while (capture);

    r.x = r.y = 0;
    r.w = screen_width;
    r.h = video_rows;
    redraw_rect(&r, 1);
    remove_widget(w->id, 0);
    draw_page = game_page;
    wait_release();
    editing_goal = 0;
    level_dirty = 1;
    return 1;
}

/* 226E:074C. Draw the group back to front and copy the strip to VGA. */
void paint_goal_bar(void)
{
    WidgetPtr w, reversed, next;
    Rect r;
    int hidden, cursor;

    if (!widget_group)
        return;
    hidden = (mode_flag ? 5100 : 5000) < level_number;
    if (hidden != bar_hidden) {
        bar_hidden = hidden;
        if (!level_dirty && bar_hidden) {
            cursor = mouse_visible;
            if (cursor)
                hide_cursor();
            draw_page = 0xa000;
            stipple_rect(0, 0, screen_width, video_rows, 0);
            draw_page = game_page;
            if (cursor)
                show_cursor(0);
            return;
        }
        level_dirty = 1;
    }
    if (!level_dirty || !video_rows)
        return;
    level_dirty = 0;
    w = find_group(find_widget(0), widget_group, 0);
    reversed = 0;
    while (w) {
        next = w->sibling;
        w->sibling = reversed;
        reversed = w;
        w = next;
    }
    port_top = 0;
    port_bottom = video_rows - 1;
    port_left = 0;
    port_right = screen_width - 1;
    draw_page = game_page;
    if (mode_flag)
        draw_alt_goal(0);
    else {
        for (w = reversed; w; w = w->sibling)
            if (widget_types[w->type].draw)
                widget_types[w->type].draw(w);
    }
    if (hidden)
        stipple_rect(0, 0, screen_width, video_rows, 0);
    work_page = game_page;
    draw_page = 0xa000;
    if (mouse_visible)
        hide_cursor();
    mouse_rect(0, 0, screen_width, video_rows);
    show_cursor(0);
    work_page = page_base;
    draw_page = game_page;
    r.x = r.y = 0;
    r.w = screen_width;
    r.h = video_rows;
    redraw_rect(&r, 1);
    reset_clip();
}
