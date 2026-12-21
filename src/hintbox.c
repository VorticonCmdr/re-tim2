/* Overlay 65. Saved hints, their playfield markers and the hint dialog. */
#include "hints.h"
#include "hintdata.h"
#include "iface.h"
#include "panel.h"
#include "help.h"
#include "profesor.h"
#include "sound.h"

#define FIRST_HINT 21000
#define TEMP_HINT 21010
#define HINT_BOX 21100
#define DONE 21105
#define REPLAY 21106
#define EDIT_TEXT 21107
#define CLOSE_BOX 21108
#define NEW_HINT 21112
#define DISPLAY 21113
#define HELP 21114
#define HINT_WIDTH 44
#define HINT_HEIGHT 43
#define HANDLE_SIZE 36
#define EDITING (mode == 1 || mode == 6)
#define INDEX(w) ((unsigned)(w)->id - FIRST_HINT)

extern int far hint_count;
extern Hint far hints[MAX_HINTS];
extern Widget far hint_widgets[MAX_HINTS];
extern char hint_text[HINT_LENGTH];
extern int level_state, state_6716, turn, video_rows, active_handle;
extern int mouse_x, mouse_y;

unsigned read_u16(int);
int read_i16(int);
unsigned read_string(int, Text, unsigned);
int write_u16(int, unsigned);
int write_i16(int, int);
unsigned write_string(int, const char far *, unsigned);
Text far_copy(Text, const char far *);
Text far_append(Text, const char far *);
unsigned find_section(unsigned, char, int);
void draw_widget_handle(WidgetPtr);
void draw_border(Rect far *, int);
void draw_handles(int, Rect far *);
void select_default_cursor(void);
void run_dialog(int *, void (*)(unsigned), int);
void close_dialog(int, int, WidgetPtr);
void refresh_screen(int);
void update_mouse_bounds(int);
void mark_screen(int);
void disable_group(int);
void enable_group(int);
int in_playfield(void);
void set_delay(int);

void register_hint(int);
int hint_input(WidgetPtr, int);
void hint_event(unsigned);
int save_hint(void);
void move_hint(void);
int hint_voice_event(WidgetPtr, int);
int confirm_delete_hint(void);
int hint_handle(void);

int hint_result = 0, hint_display = 0, hint_x = 0, hint_y = 0;
int hint_moved = 0, hint_new = 0, hint_voice = 0, hint_dragging = 0;
Widget temp_hint = {
    0, 0, 0, TEMP_HINT, 0, 4000, 0, {0, 0, HINT_WIDTH, HINT_HEIGHT},
    draw_widget_handle, 0, DISABLED, 0
};

void read_hints(int file, int version)
{
    register unsigned i;
    clear_hints();
    /* Rebuild the count from occupied slots, regardless of the file count. */
    hint_count = read_u16(file);
    hint_count = 0;
    for (i = 0; i < MAX_HINTS; i++) {
        hints[i].x = read_i16(file);
        hints[i].y = read_i16(file);
        if (version >= 274) hints[i].direction = read_i16(file);
        else hints[i].direction = 0;
        read_string(file, hints[i].text, 0);
        if (hints[i].text[0]) register_hint(i);
    }
    hide_hints();
}

void register_hint(register int i)
{
    hint_widgets[i].prev = 0;
    hint_widgets[i].bounds.x = hints[i].x;
    hint_widgets[i].bounds.y = hints[i].y;
    hint_widgets[i].bounds.w = HINT_WIDTH;
    hint_widgets[i].bounds.h = HINT_HEIGHT;
    hint_widgets[i].id = FIRST_HINT + i;
    hint_widgets[i].cursor = -3;
    hint_widgets[i].group = 4000;
    hint_widgets[i].draw = draw_widget_handle;
    hint_widgets[i].callback = hint_input;
    hint_widgets[i].flags = ALWAYS_CALL;
    hint_widgets[i].dirty = 0;
    hint_widgets[i].type = hints[i].direction;
    add_widget(&hint_widgets[i]);
    hint_count++;
    if (mode == 6 || mode == 1) level_state = 1;
}

void write_hints(int file)
{
    register int i;
    write_u16(file, hint_count);
    for (i = 0; i < MAX_HINTS; i++) {
        write_i16(file, hints[i].x);
        write_i16(file, hints[i].y);
        write_i16(file, hints[i].direction);
        write_string(file, hints[i].text, 0);
    }
}

void clear_hints(void)
{
    register int i;
    for (i = 0; i < MAX_HINTS; i++) {
        if (hints[i].text[0]) remove_widget(hint_widgets[i].id, 0);
        hints[i].x = 0;
        hints[i].y = 0;
        hints[i].text[0] = 0;
    }
    hint_count = 0;
    hint_display = 0;
    active_hint = 0;
}

static int add_hint(int x, int y)
{
    register int i, slot = -1;
    if (hint_text[0]) {
        for (i = 0; i < MAX_HINTS; i++) {
            if (!hints[i].text[0]) {
                hints[i].x = x;
                hints[i].y = y;
                far_copy(hints[i].text, hint_text);
                register_hint(i);
                slot = i;
                break;
            }
        }
    }
    return slot;
}

static int delete_hint(int id)
{
    int result = 1;
    register int i, slot = id - FIRST_HINT;
    if (hints[slot].text[0]) {
        if (slot < MAX_HINTS - 1) {
            remove_widget(id, 0);
            hint_count--;
            for (i = slot; i < MAX_HINTS - 1; i++) {
                /* The original compares the first character to the slot
                   index and keeps the destination slot's direction. */
                if ((unsigned char)hints[i+1].text[0] <= i) break;
                remove_widget(hint_widgets[i].id, 0);
                hint_count--;
                hints[i].x = hints[i+1].x;
                hints[i].y = hints[i+1].y;
                far_copy(hints[i].text, hints[i+1].text);
                register_hint(i);
            }
            if (hints[i].text[0]) {
                remove_widget(hint_widgets[i].id, 0);
                hints[i].text[0] = 0;
            }
        } else if (slot == MAX_HINTS - 1) {
            remove_widget(id, 0);
            hints[slot].text[0] = 0;
            hint_count--;
        }
        result = 0;
        if (!hint_count) hint_display = 0;
    }
    return result;
}

#define COPY_BOUNDS(r, offset) \
    (r).x = active_hint->bounds.x - (offset); \
    (r).y = active_hint->bounds.y - (offset); \
    (r).w = active_hint->bounds.w; \
    (r).h = active_hint->bounds.h

void draw_hint_handles(void)
{
    int mask, style, saved;
    Rect r;
    if (find_widget(HINT_BOX)) return;
    saved = port_left;
    if (port_left < clip_left) port_left = clip_left;
    if (active_hint && level_number < 5100) {
        COPY_BOUNDS(r, 0);
        style = hint_dragging ? 1 : 0;
        draw_border(&r, style);
        if (!hint_dragging) {
            mask = EDITING ? 0x6c : 0x20;
            draw_handles(mask, &r);
            redraw_rect(&r, 2);
        }
    }
    port_left = saved;
}

void show_hint_box(void)
{
    int line;
    Text text;
    int first, cancel;
    int order[] = {HELP, NEW_HINT, DISPLAY, CLOSE_BOX, DONE, EDIT_TEXT, 0};

    if (!active_hint && !mode) return;
    select_default_cursor();
    if (!load_interface("HINT.ITF", 0)) return;
    hint_moved = hint_new = 0;
    set_edit_text(EDIT_TEXT, hint_text, HINT_LENGTH);
    enable_widget(HELP, 0x8000);
    hint_voice = 0;
    if (active_hint) {
        if (mode == 0 || mode == 2) {
            enable_widget(EDIT_TEXT, DISABLED);
            enable_widget(CLOSE_BOX, DISABLED);
            enable_widget(DISPLAY, DISABLED);
            enable_widget(NEW_HINT, DISABLED);
            clear_widget_flags(DONE, DISABLED);
            first = DONE;
        } else {
            enable_widget(DONE, DISABLED);
            first = DISPLAY;
        }
        cancel = DONE;
        far_copy(hint_text, hints[INDEX(active_hint)].text);
        if (state_6716 != 6) {
            hint_voice = INDEX(active_hint) * 500 + 5500;
            hint_voice += turn;
        }
    } else {
        enable_widget(DONE, DISABLED);
        enable_widget(EDIT_TEXT, DISABLED);
        line = find_section(2000, '*', 1);
        line += 257;
        text = get_string(line);
        far_copy(hint_text, text);
        if (!hint_count) enable_widget(DISPLAY, DISABLED);
        else {
            text = get_string(line + 5);
            far_append(hint_text, text);
        }
        first = hint_count ? DISPLAY : NEW_HINT;
        cancel = CLOSE_BOX;
    }
    widget_order(first, cancel, order);
    bind_widget(REPLAY, hint_voice_event, 0);
    enable_widget(REPLAY, ALWAYS_CALL);
    draw_field(HINT_BOX);
    if (hint_voice) play_voice(hint_voice);
    run_dialog(&hint_result, hint_event, level_number);
    reset_stream();
    active_hint = 0;
    close_dialog(HINT_BOX, 1, 0);
    unload_interface(0, level_number);
    close_professor();
}

int confirm_delete_hint(void)
{
    register int result = 0;
    if (show_dialog(0, 31122, 31253, 31108, 0)) {
        if (active_hint) delete_hint(active_hint->id);
        result = 0;
        level_state = 1;
        active_hint = 0;
        remove_widget(TEMP_HINT, 0);
        temp_hint.flags = DISABLED;
    }
    draw_field(0);
    return result;
}

#define EMPTY_HINT() show_dialog(0, 31263, 31107, 0, 0)
#define FULL_HINTS() show_dialog(0, 31265, 31107, 0, 0)
#define FOCUS_TEXT() position_caret(EDIT_TEXT, 0, 0)

void hint_event(unsigned id)
{
    switch (id) {
    case REPLAY:
        if (hint_voice) play_voice(hint_voice);
        break;
    case EDIT_TEXT:
        if (!hint_text[0]) {
            refresh_screen(HINT_BOX);
            EMPTY_HINT();
            draw_field(HINT_BOX);
            goto focus;
        } else {
            far_copy(hints[INDEX(active_hint)].text, hint_text);
            if (hint_new) {
                hint_new = 0;
                hint_moved = 0;
                show_hints(0);
                if (!(buttons & 6)) hint_result = 1;
            }
        }
        break;
    case CLOSE_BOX:
        if (active_hint && EDITING && hint_moved) {
            save_hint();
            level_state = 1;
            active_hint = 0;
            hint_moved = 0;
            hint_result = 1;
            remove_widget(TEMP_HINT, 0);
            temp_hint.flags = DISABLED;
            hide_hints();
        } else {
            if (!active_hint && EDITING && hint_moved) {
                if (hint_text[0]) {
                    add_hint(hint_x, hint_y);
                    level_state = 1;
                    hint_x = hint_y = 0;
                    remove_widget(TEMP_HINT, 0);
                    temp_hint.flags |= DISABLED;
                } else {
                    /* Keep this call separate. BCC otherwise folds it
                       into the DISPLAY and NEW_HINT error paths. */
                    asm push 0
                    asm push 0
                    asm push 31107
                    asm push 31263
                    asm push 0
                    asm call far ptr show_dialog
                    asm add sp,10
                    goto redraw;
                }
            } else active_hint = 0;
            hide_hints();
            hint_result = 1;
        }
        draw_field(HINT_BOX);
        break;
    case DISPLAY:
        if (active_hint && EDITING && hint_moved) {
            save_hint();
            level_state = 1;
            hint_moved = 0;
            active_hint = 0;
            hint_result = 1;
            remove_widget(TEMP_HINT, 0);
            temp_hint.flags = DISABLED;
            show_hints(0);
        } else if (!active_hint && mode == 1 && hint_moved) {
            if (hint_text[0]) {
                add_hint(hint_x, hint_y);
                level_state = 1;
                hint_x = hint_y = 0;
                hint_result = 1;
                remove_widget(TEMP_HINT, 0);
                temp_hint.flags = DISABLED;
                show_hints(0);
            } else goto empty_hint;
        } else {
            active_hint = 0;
            hint_result = 1;
            show_hints(0);
        }
        break;
    case NEW_HINT:
        if (active_hint && EDITING && hint_moved) {
            save_hint();
            level_state = 1;
            hint_moved = 0;
            active_hint = 0;
            remove_widget(TEMP_HINT, 0);
            temp_hint.flags = DISABLED;
            clear_widget_flags(EDIT_TEXT, DISABLED);
            hint_text[0] = 0;
            hide_panel();
            move_hint();
            goto focus;
        } else if (!active_hint && EDITING && hint_moved) {
            if (hint_text[0] && hint_count < MAX_HINTS - 1) {
                add_hint(hint_x, hint_y);
                remove_widget(TEMP_HINT, 0);
                temp_hint.flags = DISABLED;
                level_state = 1;
                hint_x = hint_y = 0;
                hint_moved = 0;
                clear_widget_flags(EDIT_TEXT, DISABLED);
                hint_text[0] = 0;
                hide_panel();
                move_hint();
                if (menu_edit) show_panel();
focus:
                FOCUS_TEXT();
            } else {
                if (!hint_text[0]) {
empty_hint:
                    EMPTY_HINT();
                } else FULL_HINTS();
                goto redraw;
            }
        } else if (hint_count < MAX_HINTS) {
            if (active_hint) active_hint->flags &= ~DISABLED;
            active_hint = &hint_widgets[add_hint(pointer_x - HINT_WIDTH/2,
                                                 pointer_y - HINT_HEIGHT/2)];
            clear_widget_flags(EDIT_TEXT, DISABLED);
            hint_text[0] = 0;
            move_hint();
            buttons = 0;
            if (menu_edit) show_panel();
            FOCUS_TEXT();
            draw_field(HINT_BOX);
            level_state = 1;
            hint_moved = 0;
            hint_new = 1;
        } else {
            FULL_HINTS();
            goto redraw;
        }
        break;
    case 65124U: case DONE:
        hint_result = 1;
        break;
    case HELP:
        update_mouse_bounds(HINT_BOX);
        show_help(HINT_BOX);
redraw:
        draw_field(HINT_BOX);
        break;
    }
}

#define OVER_HANDLE(x,y) (pointer_x > (x) && pointer_x < (x) + HANDLE_SIZE && \
                          pointer_y > (y) && pointer_y < (y) + HANDLE_SIZE)

int hint_handle(void)
{
    register int handle = 0, left;
    int top, right, bottom;

    if (active_hint && in_playfield()) {
        left = active_hint->bounds.x - HANDLE_SIZE;
        top = active_hint->bounds.y - HANDLE_SIZE;
        right = active_hint->bounds.x + active_hint->bounds.w;
        bottom = active_hint->bounds.y + active_hint->bounds.h;
        if (EDITING) {
            active_handle = 14;
            if (OVER_HANDLE(left, top)) {
                active_handle = 7;
                handle = 0x40;
            }
            if (OVER_HANDLE(left, bottom)) {
                active_handle = 4;
                handle = 4;
                level_state = 1;
            }
        }
        if (OVER_HANDLE(right, bottom)) {
            active_handle = 9;
            handle = 0x20;
        }
        if (!handle && pointer_x > left && pointer_x < left + HINT_WIDTH + 2*HANDLE_SIZE &&
            pointer_y > top && pointer_y < top + HINT_HEIGHT + 2*HANDLE_SIZE) {
            handle = 1;
            active_handle = 14;
        }
    }
    if (!handle) active_hint = 0;
    return handle;
}

int hint_input(WidgetPtr w, int active)
{
    register int handled;
    int handle;
    Rect r;

    if (!in_playfield()) active = 0;
    handled = 0;
    if (buttons & 6) {
        if (active && w == active_hint) {
            if (EDITING) {
                move_hint();
                handled = 1;
            } else {
                active_hint = w;
                mark_screen(1);
                show_hint_box();
                draw_field(0);
                handled = 1;
            }
        } else if (!active && w == active_hint) {
            COPY_BOUNDS(r, 0);
            use_clip();
            redraw_rect(&r, 2);
            handle = hint_handle();
            if (handle && w == active_hint) {
                switch (handle) {
                case 0x40:
                    if (active_hint) {
                        COPY_BOUNDS(r, 0);
                        use_clip();
                        redraw_rect(&r, 2);
                    }
                    confirm_delete_hint();
                    active_hint = 0;
                    reset_clip();
                    /* The original fetches the bounds after clearing the pointer. */
                    COPY_BOUNDS(r, HANDLE_SIZE);
                    redraw_rect(&r, 2);
                    handled = 1;
                    break;
                case 0x20:
                    update_mouse_bounds(0);
                    show_hint_box();
                    draw_field(0);
                    handled = 1;
                    break;
                case 4:
                    switch (w->type) {
                    case 0: w->type = hints[INDEX(w)].direction = 1; break;
                    case 1: w->type = hints[INDEX(w)].direction = 3; break;
                    case 2: w->type = hints[INDEX(w)].direction = 0; break;
                    case 3: w->type = hints[INDEX(w)].direction = 2; break;
                    }
                    handled = 1;
                    break;
                }
            }
        }
    } else if (active && !current_part) {
        if (active_hint != w && !hint_handle()) {
            active_hint = w;
            /* The original leaves the left edge unset on first hover. */
            r.y = active_hint->bounds.y;
            r.w = active_hint->bounds.w;
            r.h = active_hint->bounds.h;
            use_clip();
            redraw_rect(&r, 2);
        } else {
            COPY_BOUNDS(r, HANDLE_SIZE);
            use_clip();
            redraw_rect(&r, 1);
            active_handle = 14;
        }
        handled = 1;
    } else if (active_hint == w) {
        COPY_BOUNDS(r, HANDLE_SIZE);
        redraw_rect(&r, 2);
        hint_handle();
    }
    return handled;
}

int save_hint(void)
{
    int result;
    Rect r;
    int i;

    if (active_hint) {
        i = INDEX(active_hint);
        far_copy(hints[i].text, hint_text);
        if (hint_x || hint_y) {
            r.x = active_hint->bounds.x;
            r.y = active_hint->bounds.y;
            r.w = HINT_WIDTH;
            r.h = HINT_HEIGHT;
            port_enabled = 0;
            redraw_rect(&r, 2);
            port_enabled = 1;
            active_hint->bounds.x = hint_x;
            active_hint->bounds.y = hint_y;
            hint_x = hint_y = 0;
        }
        hints[i].x = active_hint->bounds.x;
        hints[i].y = active_hint->bounds.y;
        active_hint->flags &= ~DISABLED;
        result = 0;
    } else result = 1;
    return result;
}

int count_hints(void)
{
    return hint_count;
}

void show_hints(int dirty)
{
    register int i;
    for (i = 0; hints[i].text[0]; i++) {
        hint_widgets[i].flags &= ~DISABLED;
        hint_widgets[i].dirty = dirty;
    }
    if (!i) {
        hint_display = 0;
        show_dialog(0, 31112, 31107, 0, 0);
        draw_field(0);
    } else hint_display = 1;
}

void hide_hints(void)
{
    register int i;
    for (i = 0; hints[i].text[0]; i++)
        hint_widgets[i].flags |= DISABLED;
    if (i) close_dialog(FIRST_HINT, 1, 0);
    hint_display = 0;
}

int hints_visible(void)
{
    return hint_display;
}

#define LIMIT_X(x) ((x) > clip_right - HINT_WIDTH ? clip_right - HINT_WIDTH : (x))
#define LIMIT_Y(y) ((y) > clip_bottom - HINT_HEIGHT ? clip_bottom - HINT_HEIGHT : (y))

void move_hint(void)
{
    register unsigned group = 0;
    int rows;
    Rect r;

    hint_moved = 1;
    if (!active_hint) return;
    hint_dragging = 1;
    if (find_widget(HINT_BOX)) {
        disable_group(level_number);
        group = level_number;
        level_number = 5000;
        hide_panel();
        reset_clip();
        draw_field(0);
    }
    level_state = 1;
    hide_panel();
    reset_clip();
    rows = video_rows;
    video_rows = 0;
    wait_release();
    r.x = active_hint->bounds.x;
    r.y = active_hint->bounds.y;
    r.w = HINT_WIDTH;
    r.h = HINT_HEIGHT;
    redraw_rect(&r, 2);
    redraw_rect(&r, 1);
    r.x = pointer_x - HINT_WIDTH/2;
    r.y = pointer_y - HINT_HEIGHT/2;
    active_hint->bounds.x = r.x;
    active_hint->bounds.y = r.y;
    while (!(buttons & 2) && !(buttons & 4)) {
        reset_clip();
        poll_input();
        r.x = pointer_x - HINT_WIDTH/2;
        r.y = pointer_y - HINT_HEIGHT/2;
        r.x = LIMIT_X(r.x);
        r.y = LIMIT_Y(r.y);
        active_hint->bounds.x = r.x;
        active_hint->bounds.y = r.y;
        redraw_rect(&r, 1);
        redraw_rect(&r, 3);
        present_frame();
        finish_frame(1);
        set_delay(3);
    }
    hint_x = mouse_x - HINT_WIDTH/2;
    hint_y = mouse_y - HINT_HEIGHT/2;
    hint_x = LIMIT_X(hint_x);
    hint_y = LIMIT_Y(hint_y);
    active_hint->bounds.x = hints[INDEX(active_hint)].x = hint_x;
    active_hint->bounds.y = hints[INDEX(active_hint)].y = hint_y;
    level_state = 1;
    wait_release();
    if (menu_edit) show_panel();
    if (group) {
        draw_field(0);
        level_number = group;
        enable_group(level_number);
        /* The original tests the pointer but disables DONE either way. */
        if (active_hint) {}
        enable_widget(DONE, DISABLED);
        update_mouse_bounds(0);
        draw_field(HINT_BOX);
    }
    video_rows = rows;
    hint_dragging = 0;
}

int hint_voice_event(WidgetPtr w, int active)
{
    WidgetAnim far *anim = ANIM(w);
    register int result = 0;
    if (active && (buttons & 2)) result |= NOTIFY;
    if (anim->count > 1) {
        if (++anim->frame >= anim->count || !sound_state(1000, -2))
            anim->frame = 0;
        w->dirty = 2;
    }
    return result;
}
