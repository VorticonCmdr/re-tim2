/* Overlay 54. The left control panel and bulk part locking. */
#include "level.h"
#include "puzzdisp.h"
#include "progress.h"
#include "hints.h"
#include "panel.h"
#include "partbin.h"
#include "iface.h"
#include "help.h"

#define PANEL_ID 10000
#define FIRST_BUTTON 10002
#define TEST_BUTTON 10011
#define LOCKED 0x0040
#define BACKGROUND 0x1000

extern char temp_path[];
extern int panel_group, field_left, bin_mode, pick_background;
extern int turn, level_state, state_67f7;
extern volatile int delay_ticks;

void enable_group(int);
void disable_group(int);
int set_toggle(int, int);
void update_mouse_bounds(int);
void mark_screen(int);
void reset_level(void);
void set_delay(int);
int file_dialog(int);
void show_music_box(void);
void show_gravity_box(void);
void show_hint_lock_box(void);
int choose_load_save(void);

int menu_edit = 1;
int panel_controls[] = {10008, 10011, 10006, 10005, 10004, 10003, 10002,
                        10009, 10010, 10012};

void show_panel(void)
{
    int i;
    unsigned saved;
    int order[] = {10002, 10003, 10004, 10005, 10006, 10008, 10010,
                   10009, 10011, 10012, 0};

    if (mode == 7) return;
    if (!panel_group) {
        saved = level_number;
        level_number = 4100;
        panel_group = load_interface("CNTRLPNL.ITF", 0);
        level_number = saved;
        widget_order(0, 0, order);
        if (!panel_group) return;
    }
    enable_group(panel_group);
    set_widget_dirty(0, panel_group, 2);
    for (i = 0; i < 10; i++)
        enable_widget(panel_controls[i], 0x8000);
    find_widget(10010)->cursor = hints_visible() ? 33 : 26;
    find_widget(TEST_BUTTON)->cursor = mode == 8 ? 37 : 36;
    if (mode != 1)
        find_widget(10002)->cursor = 39;
    else
        find_widget(10002)->cursor = 13;
    switch (mode) {
    case 6:
        enable_widget(10008, DISABLED);
        enable_widget(10010, DISABLED);
        enable_widget(TEST_BUTTON, DISABLED);
        enable_widget(10002, DISABLED);
        find_widget(10005)->cursor = 24;
        break;
    case 1:
        enable_widget(10009, DISABLED);
        enable_widget(10010, DISABLED);
        find_widget(10005)->cursor = 24;
        set_toggle(TEST_BUTTON, 0);
        break;
    case 8:
        enable_widget(10009, DISABLED);
        enable_widget(10010, DISABLED);
        set_toggle(TEST_BUTTON, 1);
        if (pick_background) {
            pick_background = 0;
            reset_view(1);
        }
        break;
    default:
        enable_widget(10009, DISABLED);
        enable_widget(10008, DISABLED);
        enable_widget(TEST_BUTTON, DISABLED);
        break;
    }
    if (mode != 0 || bin_mode == 6 || !puzzle_solved(turn))
        enable_widget(10012, DISABLED);
    set_panel_toggle(-1);
    field_left = clip_left = 48;
}

void hide_panel(void)
{
    Rect bounds;

    if (panel_group) {
        widget_bounds(PANEL_ID, 0, &bounds);
        redraw_rect(&bounds, 1);
        redraw_rect(&bounds, 2);
        disable_group(panel_group);
        field_left = clip_left = 0;
    }
}

void close_panel(void)
{
    Rect bounds;

    if (panel_group) {
        widget_bounds(PANEL_ID, 0, &bounds);
        redraw_rect(&bounds, 1);
        redraw_rect(&bounds, 2);
        unload_interface(0, panel_group);
        panel_group = 0;
        field_left = clip_left = 0;
    }
}

/* Mode 8 tests the edited puzzle. Restore the editor's saved copy
   before opening another panel or replacing the level. */
#define LEAVE_TEST() (set_toggle(TEST_BUTTON, 0), \
                      position_caret(TEST_BUTTON, 0, 0), \
                      load_level(temp_path, 1))

#define PREPARE_DIALOG() do {           \
    if (mode == 8) {                    \
        LEAVE_TEST();                   \
        hide_panel();                   \
        show_panel();                   \
        mark_screen(1);                 \
    } else                              \
        update_mouse_bounds(0);         \
} while (0)

void panel_event(int id)
{
    register int choice, saved;

    /* BCC must subtract the first control ID in AX before indexing with BX. */
    _AX = id;
    switch (_AX -= FIRST_BUTTON) {
    case 10002 - FIRST_BUTTON:
        if (mode == 8) {
            LEAVE_TEST();
            mark_screen(1);
        }
        if (mode != 1 && mode != 6 && mode != 8) {
            choice = 1;
            level_state = 0;
        } else {
            update_mouse_bounds(0);
            choice = choose_load_save();
        }
        if (choice == 1 && level_state && (head_a || head_b) &&
            !show_dialog(0, 31134, 31114, 31115, 0))
            choice = 0;
        if (choice == 2 && !head_a && !head_b) {
            show_dialog(0, 31209, 31186, 0, 0);
            choice = 0;
        }
        if (choice) {
            update_mouse_bounds(0);
            if (file_dialog(choice)) {
                mark_screen(1);
                show_puzzle_title();
            }
        }
        show_panel();
        break;
    case 10003 - FIRST_BUTTON:
        PREPARE_DIALOG();
        show_music_box();
        break;
    case 10004 - FIRST_BUTTON:
        PREPARE_DIALOG();
        show_gravity_box();
        break;
    case 10005 - FIRST_BUTTON:
        if (mode == 8) {
            saved = level_state;
            LEAVE_TEST();
            level_state = saved;
            mark_screen(1);
        }
        if (mode != 1 && mode != 6) {
            load_level(0, mode);
            level_state = 0;
            set_panel_toggle(0);
            hide_panel();
            show_panel();
        } else if (!level_state || show_dialog(11135, 31134, 31114, 31115, 0)) {
            reset_level();
            bin_mode = 6;
        }
        break;
    case 10006 - FIRST_BUTTON:
        update_mouse_bounds(0);
        show_help(23100);
        break;
    case 10008 - FIRST_BUTTON:
        PREPARE_DIALOG();
        show_hint_lock_box();
        break;
    case 10010 - FIRST_BUTTON:
        if (hints_visible()) hide_hints();
        else show_hints(2);
        find_widget(10010)->cursor = hints_visible() ? 33 : 26;
        return;
    case TEST_BUTTON - FIRST_BUTTON:
        switch (mode) {
        case 8:
            saved = level_state;
            load_level(temp_path, 1);
            find_widget(TEST_BUTTON)->cursor = 36;
            level_state = saved;
            break;
        case 1:
            saved = level_state;
            if (save_level(temp_path) != 1) {
                set_toggle(TEST_BUTTON, 0);
                show_dialog(0, 31216, 31107, 0, 0);
                draw_field(0);
            } else {
                if (!state_67f7) {
                    show_dialog(0, 31143, 31107, 0, 0);
                    draw_field(0);
                    state_67f7 = 1;
                }
                load_level(temp_path, 8);
                hide_panel();
                show_panel();
            }
            level_state = saved;
            return;
        default:
            return;
        }
        break;
    case 10009 - FIRST_BUTTON:
        mark_screen(1);
        show_help(0);
        break;
    case 10012 - FIRST_BUTTON:
        if (show_dialog(0, 31125, 31114, 31115, 0)) {
            load_level(0, 9);
            mode = 0;
            set_panel_toggle(0);
            set_panel_toggle(1);
        } else
            set_panel_toggle(-1);
        break;
    default:
        return;
    }
    draw_field(0);
}

/* Present the part once on either side of the flag change. */
#define LOCK_FRAME() do {   \
    delay_ticks = 2;        \
    present_frame();        \
    finish_frame(1);        \
    set_delay(2);           \
} while (0)

void lock_parts(int notify)
{
    PartPtr p;
    unsigned saved = level_number;
    register int frame, list;

    if (level_number > 5000) {
        level_number = 5000;
        draw_field(0);
    }
    outline_style = 0;
    /* Treat each head pointer as a sentinel with next at offset zero.
       Both passes through the lists start with head_b. */
    for (list = 0; list < 2; list++) {
        p = (PartPtr)(list ? &head_a : &head_b);
        mark_tutorial_step(STEP_LOCK);
        while ((p = p->next) != 0) {
            if (p->flags3 & (LOCKED | BACKGROUND)) continue;
            level_state = 1;
            current_part = p;
            for (frame = 0; frame < 2; frame++) {
                if (frame) current_part->flags3 |= LOCKED;
                LOCK_FRAME();
            }
        }
    }
    current_part = 0;
    outline_style = -1;
    level_number = saved;
    mark_screen(1);
    if (notify) show_dialog(0, 31132, 31107, 0, 600);
    draw_field(level_number > 5000);
}

void unlock_parts(int notify)
{
    unsigned saved = level_number;
    register int frame, list;

    if (level_number > 5000) {
        level_number = 5000;
        draw_field(0);
    }
    outline_style = 0;
    for (list = 0; list < 2; list++) {
        current_part = (PartPtr)(list ? &head_a : &head_b);
        while ((current_part = current_part->next) != 0) {
            if (!(current_part->flags3 & LOCKED)) continue;
            mark_tutorial_step(STEP_UNLOCK);
            level_state = 1;
            for (frame = 0; frame < 2; frame++) {
                if (frame) current_part->flags3 &= ~LOCKED;
                LOCK_FRAME();
            }
        }
    }
    current_part = 0;
    outline_style = -1;
    level_number = saved;
    mark_screen(1);
    if (notify) show_dialog(0, 31133, 31107, 0, 600);
    draw_field(level_number > 5000);
}

/* Passing -1 refreshes the widget without replacing the saved state. */
void set_panel_toggle(register int state)
{
    static int value = 0;
    WidgetPtr w;

    if (value != state) {
        if (state != -1) value = state;
        w = find_widget(10012);
        if (w && !(w->flags & DISABLED))
            set_toggle(10012, value);
    }
}
