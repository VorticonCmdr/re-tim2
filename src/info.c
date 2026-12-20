/* Overlay 59. Part information, paged description and animated preview. */
#include "iface.h"

#define INFO_BOX 22000
#define DONE 22005
#define TEXT_AREA 22007
#define PREVIEW 22010
#define PAGE_DOWN 22012
#define PAGE_UP 22013
#define DESCRIPTION 22014
#define INFO_STRINGS 7001

extern int scroll_widget, scroll_lines, visible_lines, total_lines;
extern int info_step, description_index, info_done;
extern int info_anim, info_x, info_y, info_frame, info_wait;
extern char info_title[30];

void select_default_cursor(void);
int sprintf(char *, const char *, ...);
int load_animation(char *);
void free_animation(int);
Text far_find(Text, char);
Text far_copy_n(Text, const char far *, unsigned);
void release_strings(unsigned);
void set_delay(int);
void close_dialog(int, int, WidgetPtr);

void show_part_info(void);
void info_event(int);
void draw_info_preview(WidgetPtr);
int update_info_preview(WidgetPtr, int);

void show_part_info(void)
{
    WidgetPtr preview;
    Text end, title;
    Rect bounds;
    int order[] = {PAGE_UP, PAGE_DOWN, DONE, 0};
    char name[13];

    if (!current_part) return;
    select_default_cursor();
    if (!load_interface("INFO.ITF", 0)) return;
    string_table(INFO_STRINGS, "INFO.RES", 0);
    select_font(-1);
    preview = find_widget(PREVIEW);
    sprintf(name, "INFO%d.ANM", current_part->type);
    info_anim = load_animation(name);
    anim_bounds(info_anim, 0, &bounds);
    info_x = preview->bounds.x + (preview->bounds.w - bounds.w) / 2;
    info_y = preview->bounds.y + (preview->bounds.h - bounds.h) / 2;
    info_frame = 0;
    info_wait = 1;

    /* Keep the leading tab in the title. The description renderer
       reads the rest of the same string after the second tab. */
    description_index = current_part->type;
    info_title[0] = 0;
    title = far_find(get_string(INFO_STRINGS + description_index), '\t');
    if (title) {
        end = far_find(title + 1, '\t');
        *end = 0;
        far_copy_n(info_title, title, 29);
        *end = '\t';
    }
    bind_widget(PREVIEW, update_info_preview, draw_info_preview);
    enable_widget(PREVIEW, ALWAYS_CALL);
    enable_widget(22008, DISABLED);
    scroll_widget = DESCRIPTION;
    scroll_lines = 0;
    draw_widgets(DESCRIPTION);
    if (total_lines <= visible_lines) {
        enable_widget(PAGE_UP, DISABLED);
        enable_widget(PAGE_DOWN, DISABLED);
    } else {
        find_widget(DESCRIPTION)->bounds.w -= 27;
        find_widget(TEXT_AREA)->bounds.w -= 27;
    }
    if (find_widget(PAGE_UP)->flags & DISABLED)
        widget_order(PAGE_DOWN, DONE, order);
    else
        widget_order(DONE, DONE, 0);
    draw_field(INFO_BOX);
    info_done = 0;
    while (!info_done) {
        poll_input();
        dispatch_events(level_number, info_event);
        present_frame();
        finish_frame(1);
        set_delay(3);
    }
    free_animation(info_anim);
    select_font(-1);
    release_strings(INFO_STRINGS);
    close_dialog(INFO_BOX, 1, 0);
    unload_interface(0, level_number);
    current_part = 0;
}

void info_event(int id)
{
    switch ((unsigned)id) {
    case DONE: case 65124U:
        info_done = 1;
        return;
    case PAGE_UP:
        if (scroll_lines) scroll_lines -= info_step;
        if (scroll_lines < 0) scroll_lines = 0;
        break;
    case PAGE_DOWN:
        if (total_lines - visible_lines > scroll_lines) {
            scroll_lines += visible_lines;
            info_step = visible_lines;
        }
        break;
    default:
        return;
    }
    set_widget_dirty(DESCRIPTION, 0, 2);
    set_widget_dirty(TEXT_AREA, 0, 2);
}

void draw_info_preview(WidgetPtr w)
{
    if (!w || (w->flags & DISABLED)) return;
    port_left = w->bounds.x;
    port_left &= ~7;
    port_right = w->bounds.x + w->bounds.w - 1;
    port_right |= 7;
    port_top = w->bounds.y;
    port_bottom = w->bounds.y + w->bounds.h - 1;
    draw_anim(info_anim, info_frame, info_x, info_y, 0);
    reset_clip();
}

int update_info_preview(WidgetPtr w, int event)
{
    (void)event;
    if (!info_frame && info_wait)
        info_wait = w->dirty;
    else if (frame_end(info_anim, ++info_frame) != -1)
        w->dirty = 2;
    else {
        if (info_frame != 1) w->dirty = 2;
        info_frame = 0;
    }
    return 0;
}
