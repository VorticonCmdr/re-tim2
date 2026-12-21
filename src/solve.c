/* Overlay 64. Puzzle solution conditions and their animation preview. */
#include "solve.h"
#include "iface.h"
#include "panel.h"
#include "help.h"

#define SOLVE_BOX 19000
#define FIRST_CONTROL 19002
#define DONE 19005
#define NO_GOAL 19012
#define ABOVE 19013
#define PART_NAME 19020
#define BELOW 19021
#define GONE 19022
#define HELP 19025
#define NEXT 19028
#define PREV 19029
#define ADVANCED 19030
#define PREVIEW 19031
#define DESCRIPTION 19032
#define DELAY 19038
#define AREA 19039
#define COUNT 19040
#define COUNT_EDIT 19044
#define DELAY_EDIT 19045
#define FRAME 19046
#define SOLVE_STRINGS 6000
#define SECTION find_section(SOLVE_STRINGS, '!', solve_type)
/* Slot numbers start at one. The final word of each 18-byte record is
   addressed from DS:7896, the enable word immediately before goals. */
#define SLOT_HEIGHT (*(int *)((char *)&goals_enabled + goal_slot * sizeof(Goal)))
#define SELECTED goals[goal_slot - 1]
#define LINE (section + goal_option * 2 - 1)

extern TextBox solve_box;
extern int video_rows, dialog_fonts[], part_mode;
extern int solve_result, preview_anim, extra_anim, goal_anim;
extern int preview_x, preview_y, preview_frame, preview_wait, preview_end;
extern int goal_end, extra_end, goal_start, preview_override;
extern PartPtr goal_part;
extern int option_count, goal_option, use_delay, use_count, use_none;
extern int use_above, use_below, use_gone, use_area, use_frame;
extern char delay_text[5], first_text[4], last_text[4], count_text[3];
extern char area_x[5], area_y[5], area_w[5], area_h[5];

int atoi(const char *);
int sprintf(char *, const char *, ...);
void select_default_cursor(void);
void run_dialog(int *, void (*)(unsigned), int);
void close_dialog(int, int, WidgetPtr);
void release_strings(unsigned);
unsigned find_section(unsigned, char, int);
Text far_find(Text, char);
int far_number(Text);
void draw_text_box(Box);
void update_mouse_bounds(int);
void enable_group(int);
void disable_group(int);
void set_default_widget(int);
int set_toggle(int, int);
void set_delay(int);
void draw_border(Rect far *, int);
void run_machine(void);
void end_run(void);
int goal_index(PartPtr);
PartPtr numbered_part(int);
int part_number(PartPtr);
int read_i16(int);
unsigned read_u16(int);
int write_i16(int, int);
int write_u16(int, unsigned);

void solve_event(unsigned);
void change_goal(int);
int add_goal(PartPtr);
void select_area(int *, int *, int *, int *);
void draw_goal_label(WidgetPtr);
void setup_goals(void);
void update_goal_controls(int);
int preview_event(WidgetPtr, int);
void draw_goal_preview(WidgetPtr);
void setup_goal_preview(void);
int goal_frame(int, int);
void find_goal_column(PartPtr);
int override_frame(int);

int delay_set = 0, goal_slot = 0, solve_type = 0, goal_column = 0;
int advanced = 0, fast_preview = 0, advanced_changed = 0;

void edit_goals(void)
{
    int saved, first;
    int order[] = {NEXT, PREV, NO_GOAL, ABOVE, BELOW, GONE, COUNT, COUNT_EDIT,
                   DELAY, DELAY_EDIT, AREA, ADVANCED, DONE, HELP, 0};

    select_default_cursor();
    if (!load_interface("SOLVE.ITF", 0)) return;
    goal_part = current_part;
    current_part = 0;
    if (goal_part->type == 22) goal_part = goal_part->connection.links[1];
    advanced_changed = 0;
    saved = advanced;
    setup_goals();
    first = (find_widget(NEXT)->flags & DISABLED) ? ABOVE : NEXT;
    widget_order(first, DONE, order);
    draw_field(SOLVE_BOX);
    run_dialog(&solve_result, solve_event, level_number);
    close_dialog(SOLVE_BOX, 1, 0);
    unload_interface(0, level_number);
    release_strings(SOLVE_STRINGS);
    if (!advanced_changed) advanced = saved;
}

void solve_event(register unsigned id)
{
    /* Both table ranges share AX with the comparisons. Each JA uses
       the flags from the preceding equality test. */
    _AX = id;
    if (_AX == PREVIEW) return;
    asm ja upper
    switch (_AX -= SOLVE_BOX) {
    case 0: case 2: case 20: case 23: case 24:
        return;
    case 1: case NO_GOAL - SOLVE_BOX: goto none;
    case DONE - SOLVE_BOX: goto done;
    case HELP - SOLVE_BOX: goto help;
    default: goto other;
    }
upper:
    if (_AX == DELAY) goto delay;
    asm ja high
    switch (_AX -= DESCRIPTION) {
    case 0: case 3: case 4: case 5: return;
    default: goto other;
high:
        switch (_AX) {
        case 19041: return;
        case AREA: goto area;
        case COUNT: goto count;
        case 65124U: goto done;
        default: goto other;
        }
area:   change_goal(AREA); break;
delay:  change_goal(DELAY); break;
none:   change_goal(NO_GOAL); break;
count:  change_goal(COUNT); break;
done:
        solve_result = 1;
        goal_slot = 0;
        break;
help:
        update_mouse_bounds(SOLVE_BOX);
        show_help(SOLVE_BOX);
        draw_field(SOLVE_BOX);
        break;
other:  change_goal(id);
    }
}

#define CLEAR_AREA() \
    area_x[0] = 0; area_y[0] = 0; area_w[0] = 0; area_h[0] = 0

#define LOAD_RANGE() \
    preview_frame = goal_start = goal_frame(LINE, 0); \
    preview_end = goal_end = goal_frame(LINE, 1)

#define FORMAT_RANGE() \
    sprintf(first_text, "%d", preview_frame); \
    sprintf(last_text, "%d", preview_end)

#define FRAME_BUTTONS() \
    set_toggle(NO_GOAL, 0); set_toggle(AREA, 0); set_toggle(ABOVE, 0); \
    set_toggle(BELOW, 0); set_toggle(GONE, 0); set_toggle(FRAME, 1)

#define SET_FRAME_MODE() \
    use_none = use_area = use_below = use_gone = use_above = 0; \
    use_frame = 1

#define SET_REGION(left, top, width, height) \
    SELECTED.first = 0; SELECTED.last = 0; \
    SELECTED.x = (left); SELECTED.y = (top); \
    SELECTED.w = (width); SLOT_HEIGHT = (height); \
    goal_option = 1; \
    LOAD_RANGE(); \
    preview_override = override_frame(goal_part->type); \
    preview_wait = fast_preview ? 1 : preview_wait; \
    first_text[0] = 0; last_text[0] = 0

void change_goal(int id)
{
    int x, y, width, height, slot, saved, group;
    WidgetPtr w;
    register int section = SECTION;

    _AX = id;
    switch (_AX -= FIRST_CONTROL) {
    case COUNT - FIRST_CONTROL:
        if (goal_slot) {
            if (SELECTED.count) {
                count_text[0] = 0;
                SELECTED.count = 0;
                set_toggle(COUNT, 0);
                set_widget_dirty(COUNT_EDIT, 0, 2);
                use_count = 0;
            } else {
                set_toggle(COUNT, 1);
                use_count = 1;
                position_caret(COUNT_EDIT, 0, 0);
            }
        } else {
            show_dialog(0, 31090, 31107, 0, 0);
            use_count = 0;
            set_toggle(COUNT, 0);
        }
        break;
    case COUNT_EDIT - FIRST_CONTROL:
        if (goal_slot) {
            if (count_text[0]) {
                set_toggle(COUNT, 1);
                use_count = 1;
                SELECTED.count = atoi(count_text);
            } else {
                set_toggle(COUNT, 0);
                use_count = 0;
            }
        } else {
            show_dialog(0, 31090, 31107, 0, 0);
            use_count = 0;
            set_toggle(COUNT, 0);
        }
        set_widget_dirty(COUNT_EDIT, 0, 2);
        break;
    case NO_GOAL - FIRST_CONTROL:
        set_toggle(NO_GOAL, 1);
        set_toggle(COUNT, 0);
        set_toggle(AREA, 0);
        set_toggle(BELOW, 0);
        set_toggle(ABOVE, 0);
        set_toggle(GONE, 0);
        set_toggle(FRAME, 0);
        use_none = 1;
        use_count = use_area = use_below = use_above = use_gone = use_frame = 0;
        goal_option = 1;
        preview_frame = goal_frame(LINE, 0);
        preview_end = goal_end = goal_frame(LINE, 1);
        preview_override = override_frame(goal_part->type);
        preview_wait = 2;
        if (goal_slot) {
            remove_goal();
            if (!goal_delay) {
                set_toggle(DELAY, 0);
                use_delay = 0;
            }
        }
        FORMAT_RANGE();
        CLEAR_AREA();
        delay_text[0] = 0;
        count_text[0] = 0;
        find_widget(PREVIEW)->dirty = 0;
        break;
    case AREA - FIRST_CONTROL:
        update_mouse_bounds(SOLVE_BOX);
        if (show_dialog(0, 31138, 31107, 31108, 600)) {
            set_toggle(NO_GOAL, 0);
            set_toggle(AREA, 1);
            /* The original clears both frames before testing goal_slot. */
            SELECTED.last = 0;
            SELECTED.first = 0;
            use_none = use_count = 0;
            use_area = 1;
            if (goal_slot) {
                x = SELECTED.x;
                y = SELECTED.y;
                width = SELECTED.w;
                height = SELECTED.h;
            } else {
                x = 0;
                y = 0;
                width = 0;
                height = 0;
            }
            first_text[0] = 0;
            last_text[0] = 0;
            select_area(&x, &y, &width, &height);
            if (width && height) {
                remove_goal();
                slot = add_goal(goal_part);
                if (slot) {
                    sprintf(area_x, "%d", x);
                    sprintf(area_y, "%d", y);
                    sprintf(area_w, "%d", width);
                    sprintf(area_h, "%d", height);
                    SELECTED.x = x;
                    SELECTED.y = y;
                    SELECTED.w = width;
                    SLOT_HEIGHT = height;
                }
            }
            goal_option = 1;
            preview_frame = goal_frame(LINE, 0);
            preview_end = goal_end = goal_frame(LINE, 1);
            preview_override = override_frame(goal_part->type);
            set_toggle(AREA, 1);
            set_toggle(NO_GOAL, 0);
            set_toggle(ABOVE, 0);
            set_toggle(BELOW, 0);
            set_toggle(GONE, 0);
            set_toggle(FRAME, 0);
            set_widget_dirty(DESCRIPTION, 0, 2);
            use_none = use_frame = use_below = use_gone = use_above = 0;
            use_area = 1;
        } else {
            set_toggle(AREA, 0);
            use_area = 0;
            draw_field(SOLVE_BOX);
        }
        break;
    case DELAY_EDIT - FIRST_CONTROL:
        if (goals_enabled && delay_text[0]) {
            goal_delay = atoi(delay_text);
            set_toggle(DELAY, 1);
            delay_set = 1;
            use_delay = 1;
        } else if (!delay_text[0]) {
            /* The original treats the delay word as a string pointer here. */
            if (goal_delay) sprintf(delay_text, "%s", (char *)goal_delay);
        } else {
            set_toggle(DELAY, 0);
            show_dialog(0, 31088, 31107, 0, 0);
            use_delay = 0;
        }
        break;
    case DELAY - FIRST_CONTROL:
        if (goal_delay) {
            set_toggle(DELAY, 0);
            use_delay = 0;
            delay_set = 0;
            goal_delay = 0;
            delay_text[0] = 0;
            set_widget_dirty(DELAY, 0, 2);
        } else if (goals_enabled) {
            if (show_dialog(0, 31087, 31107, 31108, 0)) {
                disable_group(level_number);
                hide_panel();
                group = level_number;
                level_number = 4900;
                action = 0x2000;
                wait_release();
                saved = goals_enabled;
                goals_enabled = 0;
                draw_field(0);
                present_frame();
                finish_frame(1);
                run_machine();
                end_run();
                goals_enabled = saved;
                level_number = group;
                enable_group(level_number);
                update_goal_controls(0);
                goal_delay = part_mode;
                sprintf(delay_text, "%d", goal_delay);
                set_toggle(DELAY, 1);
                use_delay = 1;
                delay_set = 1;
                if (menu_edit) show_panel();
                draw_field(0);
            } else {
                set_toggle(DELAY, 0);
                use_delay = 0;
                delay_set = 0;
                goal_delay = 0;
                delay_text[0] = 0;
            }
        } else {
            show_dialog(0, 31088, 31107, 0, 0);
            set_toggle(DELAY, 0);
            use_delay = 0;
        }
        break;
    case ADVANCED - FIRST_CONTROL:
        advanced_changed = 1;
        advanced = 1 - advanced;
        set_default_widget(ADVANCED);
        set_widget_dirty(ADVANCED, level_number, 2);
        if (advanced) {
            set_widget_frame(ADVANCED, 31083);
            clear_widget_flags(19036, DISABLED);
            clear_widget_flags(DELAY_EDIT, DISABLED);
            clear_widget_flags(DELAY, DISABLED);
            clear_widget_flags(COUNT, DISABLED);
            clear_widget_flags(19041, DISABLED);
            clear_widget_flags(COUNT_EDIT, DISABLED);
            clear_widget_flags(19035, DISABLED);
            if (!(goal_part->flags & 0x4000)) {
                clear_widget_flags(19037, DISABLED);
                clear_widget_flags(AREA, DISABLED);
            }
        } else {
            set_widget_frame(ADVANCED, 31082);
            enable_widget(19036, DISABLED);
            enable_widget(DELAY_EDIT, DISABLED);
            enable_widget(DELAY, DISABLED);
            enable_widget(19037, DISABLED);
            enable_widget(AREA, DISABLED);
            enable_widget(COUNT, DISABLED);
            enable_widget(19041, DISABLED);
            enable_widget(COUNT_EDIT, DISABLED);
            enable_widget(19035, DISABLED);
            w = find_widget(19035);
            redraw_rect(&w->bounds, 1);
            redraw_rect(&w->bounds, 2);
        }
        draw_field(SOLVE_BOX);
        break;
    case NEXT - FIRST_CONTROL:
        if (goal_slot) remove_goal();
        if (++goal_option > option_count) goal_option = 1;
        LOAD_RANGE();
        CLEAR_AREA();
        FORMAT_RANGE();
        FRAME_BUTTONS();
        set_widget_dirty(DESCRIPTION, 0, 2);
        SET_FRAME_MODE();
        add_goal(goal_part);
        preview_override = override_frame(goal_part->type);
        preview_wait = 2;
        find_widget(PREVIEW)->dirty = 0;
        break;
    case PREV - FIRST_CONTROL:
        if (goal_slot) remove_goal();
        goal_option--;
        if (goal_option < 1) goal_option = option_count;
        LOAD_RANGE();
        FORMAT_RANGE();
        CLEAR_AREA();
        FRAME_BUTTONS();
        SET_FRAME_MODE();
        add_goal(goal_part);
        set_widget_dirty(DESCRIPTION, 0, 2);
        preview_override = override_frame(goal_part->type);
        preview_wait = 2;
        find_widget(PREVIEW)->dirty = 0;
        break;
    case 0: case ABOVE - FIRST_CONTROL:
        remove_goal();
        add_goal(goal_part);
        if (goal_slot) {
            if (use_above) set_toggle(ABOVE, 1);
            set_toggle(NO_GOAL, 0);
            set_toggle(AREA, 0);
            set_toggle(BELOW, 0);
            set_toggle(GONE, 0);
            set_toggle(FRAME, 0);
            use_none = use_area = use_below = use_gone = use_frame = 0;
            use_above = 1;
            SET_REGION(-500, -2000, 1640, 2000);
        } else {
            show_dialog(0, 31089, 31107, 0, 0);
            use_above = 0;
            set_toggle(ABOVE, 0);
        }
        preview_override = override_frame(goal_part->type);
        break;
    case 19023 - FIRST_CONTROL: case BELOW - FIRST_CONTROL:
        remove_goal();
        add_goal(goal_part);
        if (goal_slot) {
            if (use_below) set_toggle(BELOW, 1);
            set_toggle(NO_GOAL, 0);
            set_toggle(AREA, 0);
            set_toggle(ABOVE, 0);
            set_toggle(GONE, 0);
            set_toggle(FRAME, 0);
            use_none = use_area = use_above = use_gone = use_frame = 0;
            use_below = 1;
            SET_REGION(-500, 400, 1640, 3000);
        } else {
            show_dialog(0, 31089, 31107, 0, 0);
            use_below = 0;
            /* The BELOW error path also resets the ABOVE button. */
            set_toggle(ABOVE, 0);
        }
        preview_override = override_frame(goal_part->type);
        break;
    case 19024 - FIRST_CONTROL: case GONE - FIRST_CONTROL:
        remove_goal();
        add_goal(goal_part);
        if (goal_slot) {
            if (use_gone) set_toggle(GONE, 1);
            set_toggle(NO_GOAL, 0);
            set_toggle(AREA, 0);
            set_toggle(ABOVE, 0);
            set_toggle(BELOW, 0);
            set_toggle(FRAME, 0);
            use_none = use_area = use_above = use_gone = use_frame = 0;
            use_gone = 1;
            SET_REGION(-1, -1, -1, -1);
        } else {
            /* Keep this error path separate from the ABOVE and BELOW
               calls and clean up both sets of arguments together. */
            asm push 0
            asm push 0
            asm push 31107
            asm push 31089
            asm push 0
            asm call far ptr show_dialog
            use_gone = 0;
            asm push 0
            asm push GONE
            asm call far ptr set_toggle
            asm add sp,14
        }
        preview_override = override_frame(goal_part->type);
        break;
    case FRAME - FIRST_CONTROL:
        if (goal_slot) remove_goal();
        goal_option = 1;
        LOAD_RANGE();
        CLEAR_AREA();
        FORMAT_RANGE();
        FRAME_BUTTONS();
        set_widget_dirty(DESCRIPTION, 0, 2);
        SET_FRAME_MODE();
        add_goal(goal_part);
        preview_override = override_frame(goal_part->type);
        preview_wait = 2;
        find_widget(PREVIEW)->dirty = 0;
        break;
    }
    if (goal_slot) {
        if (first_text[0]) {
            preview_frame = atoi(first_text);
            SELECTED.first = atoi(first_text);
        }
        if (last_text[0]) SELECTED.last = atoi(last_text);
    }
    set_widget_dirty(19023, 0, 2);
    set_widget_dirty(19002, 0, 2);
    set_widget_dirty(DELAY_EDIT, 0, 2);
    set_widget_dirty(19024, 0, 2);
    set_widget_dirty(DESCRIPTION, 0, 2);
    set_widget_dirty(COUNT_EDIT, 0, 2);
}

int add_goal(PartPtr part)
{
    /* Preserve the stack copy and the original read before the limit
       check. A full table reads the next four bytes of DGROUP. */
    volatile PartPtr used;
    register int i;
    for (i = 0; (used = goals[i].part, used) && i < 8; i++)
        ;
    if (i < 8) {
        goal_slot = i + 1;
        SELECTED.part = part;
        goals_enabled = 1;
        if (count_text[0]) SELECTED.count = atoi(count_text);
    } else goal_slot = 0;
    return goal_slot;
}

#define CLEAR_SLOT(i) \
    goals[i].part = 0; \
    goals[i].first = 0; goals[i].last = 0; goals[i].count = 0; \
    goals[i].x = 0; goals[i].y = 0; goals[i].w = 0; goals[i].h = 0

void remove_goal(void)
{
    register int i;

    if (current_part) goal_part = current_part;
    if (mode == 1 || mode == 6) {
        goal_slot = goal_index(goal_part);
        if (goal_slot) {
            for (i = goal_slot - 1; i < 7; i++) {
                goals[i].part = goals[i+1].part;
                goals[i].first = goals[i+1].first;
                goals[i].last = goals[i+1].last;
                goals[i].count = goals[i+1].count;
                goals[i].x = goals[i+1].x;
                goals[i].y = goals[i+1].y;
                goals[i].w = goals[i+1].w;
                goals[i].h = goals[i+1].h;
            }
            if (!goals[0].part) {
                goals_enabled = 0;
                goal_delay = 0;
            }
            goal_slot = 0;
            CLEAR_SLOT(i);
        }
    }
}

void clear_goals(void)
{
    int i;
    goals_enabled = 0;
    goal_delay = 0;
    for (i = 0; i < 8; i++) {
        CLEAR_SLOT(i);
    }
}

void read_goals(int file, int version)
{
    register int i;
    int number;

    /* Through version 265 the file only stores one frame per goal. */
    goals_enabled = read_u16(file);
    for (i = 0; i < 8; i++) {
        number = read_i16(file);
        goals[i].part = numbered_part(number);
        goals[i].first = read_i16(file);
        goals[i].last = version > 265 ? read_i16(file) : goals[i].first;
        goals[i].count = read_i16(file);
        goals[i].x = read_i16(file);
        goals[i].y = read_i16(file);
        goals[i].w = read_i16(file);
        goals[i].h = read_i16(file);
    }
    goal_delay = read_u16(file);
}

void write_goals(int file)
{
    register int i;
    int number;

    write_u16(file, goals_enabled);
    for (i = 0; i < 8;) {
        number = part_number(goals[i].part);
        if (number != -1 || !goals[i].part) {
            write_i16(file, number);
            write_i16(file, goals[i].first);
            write_i16(file, goals[i].last);
            write_i16(file, goals[i].count);
            write_i16(file, goals[i].x);
            write_i16(file, goals[i].y);
            write_i16(file, goals[i].w);
            write_i16(file, goals[i].h);
            i++;
        } else {
            /* A removed part leaves a gap. Compact and retry this slot. */
            goal_part = goals[i].part;
            remove_goal();
        }
    }
    write_u16(file, goal_delay);
}

void select_area(register int *x, register int *y, int *width, int *height)
{
    int done, rows;
    WidgetPtr w;
    Rect drag, old;
    unsigned group;

    for (w = find_group(find_widget(0), level_number, 0); w; w = w->sibling)
        w->flags |= DISABLED;
    done = 0;
    rows = video_rows;
    video_rows = 0;
    hide_panel();
    group = level_number;
    level_number = 5000;
    draw_field(0);
    wait_release();
    old.x = *x;
    old.y = *y;
    old.w = *width;
    old.h = *height;
    while (!done) {
        while (!(buttons & 1)) {
            redraw_rect(&old, 2);
            poll_input();
            present_frame();
            draw_border(&old, 0);
            finish_frame(1);
            set_delay(3);
        }
        drag.x = pointer_x;
        drag.y = pointer_y;
        drag.w = 0;
        drag.h = 0;
        while (buttons & 1) {
            reset_clip();
            redraw_rect(&drag, 2);
            redraw_rect(&old, 2);
            poll_input();
            drag.w = pointer_x - drag.x;
            drag.h = pointer_y - drag.y;
            present_frame();
            draw_border(&drag, 1);
            draw_border(&old, 0);
            finish_frame(1);
            set_delay(3);
        }
        if (drag.w < 0) {
            drag.x += drag.w;
            drag.w = -drag.w;
        }
        if (drag.h < 0) {
            drag.y += drag.h;
            drag.h = -drag.h;
        }
        if (drag.w > 3 && drag.h > 3) {
            *x = drag.x;
            *y = drag.y;
            *width = drag.w;
            *height = drag.h;
        } else {
            *x = old.x;
            *y = old.y;
            *width = old.w;
            *height = old.h;
        }
        done = 1;
    }
    wait_release();
    level_number = group;
    for (w = find_group(find_widget(0), level_number, 0); w; w = w->sibling)
        w->flags &= ~DISABLED;
    update_goal_controls(0);
    video_rows = rows;
    if (menu_edit) show_panel();
    draw_field(0);
}

#define CENTER_PREVIEW(w, r) \
    preview_x = (w)->bounds.x + ((w)->bounds.w - (r).w) / 2 - (r).x; \
    preview_y = (w)->bounds.y + ((w)->bounds.h - (r).h) / 2 - (r).y

void setup_goals(void)
{
    register int section;
    Rect bounds;
    WidgetPtr w;

    string_table(SOLVE_STRINGS, "solve.res", 0);
    solve_type = goal_part->type + 1;
    bind_widget(PART_NAME, 0, draw_goal_label);
    bind_widget(DESCRIPTION, 0, draw_goal_label);
    set_edit_text(COUNT_EDIT, count_text, 3);
    set_edit_text(DELAY_EDIT, delay_text, 5);
    set_toggle(AREA, 0);
    set_toggle(ABOVE, 0);
    set_toggle(BELOW, 0);
    set_toggle(GONE, 0);
    set_toggle(NO_GOAL, 1);
    set_toggle(COUNT, 0);
    set_toggle(DELAY, 0);
    set_toggle(FRAME, 0);
    enable_widget(HELP, 0x8000);
    use_delay = use_count = use_area = use_above = use_below = use_gone = use_frame = 0;
    use_none = 1;
    setup_goal_preview();
    goal_slot = goal_index(goal_part);
    section = SECTION;
    if (goal_slot) {
        if (SELECTED.first || SELECTED.last ||
            (!SELECTED.x && !SELECTED.y && !SELECTED.w && !SLOT_HEIGHT)) {
            if ((preview_frame = goal_frame(section + 1, 0)) == SELECTED.first) {
                goal_start = preview_frame;
                preview_end = goal_end = goal_frame(section + 1, 1);
                goal_option = 1;
            } else {
                if ((preview_frame = goal_frame(section + 3, 0)) == SELECTED.first) {
                    goal_start = preview_frame;
                    goal_option = 2;
                    preview_end = goal_end = goal_frame(section + 3, 1);
                } else {
                    if ((preview_frame = goal_frame(section + 5, 0)) == SELECTED.first) {
                        preview_end = goal_end = goal_frame(section + 5, 1);
                        goal_option = 3;
                        goal_start = preview_frame;
                    }
                }
            }
            sprintf(first_text, "%d", SELECTED.first);
            sprintf(last_text, "%d", SELECTED.last);
            set_toggle(NO_GOAL, 0);
            set_toggle(FRAME, 1);
            use_none = 0;
            use_frame = 1;
        } else {
            sprintf(area_x, "%d", SELECTED.x);
            sprintf(area_y, "%d", SELECTED.y);
            sprintf(area_w, "%d", SELECTED.w);
            sprintf(area_h, "%d", SELECTED.h);
            SELECTED.last = 0;
            SELECTED.first = 0;
            preview_frame = goal_start = goal_frame(section + 1, 0);
            preview_end = goal_end = goal_frame(section + 1, 1);
            goal_option = 1;
            use_area = 1;
            use_frame = 0;
            use_none = use_gone = use_above = use_below = 0;
            set_toggle(NO_GOAL, 0);
            if (SELECTED.w == -1) {
                set_toggle(GONE, 1);
                use_gone = 1;
            } else if (SELECTED.y == -2000) {
                set_toggle(ABOVE, 1);
                use_above = 1;
            } else if (SELECTED.y == 400) {
                set_toggle(BELOW, 1);
                use_below = 1;
            } else if (mode != 6) {
                set_toggle(AREA, 1);
                use_area = 1;
                advanced = 1;
            }
        }
        if (SELECTED.count) {
            sprintf(count_text, "%d", SELECTED.count);
            set_toggle(COUNT, 1);
            use_count = 1;
        } else {
            use_count = 0;
            count_text[0] = 0;
        }
    } else {
        delay_text[0] = 0;
        first_text[0] = 0;
        last_text[0] = 0;
        count_text[0] = 0;
        CLEAR_AREA();
        preview_frame = goal_start = goal_frame(section + 1, 0);
        preview_end = goal_end = goal_frame(section + 1, 1);
        use_area = 0;
        use_none = 1;
        goal_option = 1;
    }
    if (goal_delay) {
        sprintf(delay_text, "%d", goal_delay);
        set_toggle(DELAY, 1);
        use_delay = 1;
    } else {
        delay_text[0] = 0;
        use_delay = 0;
    }
    update_goal_controls(0);
    preview_override = override_frame(goal_part->type);
    anim_bounds(goal_anim, 0, &bounds);
    w = find_widget(PREVIEW);
    CENTER_PREVIEW(w, bounds);
}

void update_goal_controls(int unused)
{
    register int line;
    Text text;
    (void)unused;
    if (advanced && mode != 6) {
        set_widget_frame(ADVANCED, 31083);
        clear_widget_flags(19036, DISABLED);
        clear_widget_flags(DELAY_EDIT, DISABLED);
        clear_widget_flags(DELAY, DISABLED);
        clear_widget_flags(19041, DISABLED);
        clear_widget_flags(COUNT, DISABLED);
        clear_widget_flags(COUNT_EDIT, DISABLED);
        clear_widget_flags(19035, DISABLED);
        if (!(goal_part->flags & 0x4000)) {
            clear_widget_flags(19037, DISABLED);
            clear_widget_flags(AREA, DISABLED);
        }
    } else {
        set_widget_frame(ADVANCED, 31082);
        enable_widget(19036, DISABLED);
        enable_widget(DELAY_EDIT, DISABLED);
        enable_widget(DELAY, DISABLED);
        enable_widget(19037, DISABLED);
        enable_widget(AREA, DISABLED);
        enable_widget(19041, DISABLED);
        enable_widget(COUNT, DISABLED);
        enable_widget(COUNT_EDIT, DISABLED);
        enable_widget(19035, DISABLED);
    }
    if (mode == 6) enable_widget(ADVANCED, DISABLED);
    line = SECTION;
    line++;
    text = get_string(line);
    if (*text == '!') return;
    if (*text == '#' || *text == '@') {
        enable_widget(DESCRIPTION, DISABLED);
        enable_widget(NEXT, DISABLED);
        enable_widget(PREV, DISABLED);
        enable_widget(FRAME, DISABLED);
        option_count = 1;
    } else {
        if (goal_part->flags & 0x4000) {
            enable_widget(19037, DISABLED);
            enable_widget(AREA, DISABLED);
            enable_widget(19024, DISABLED);
            enable_widget(GONE, DISABLED);
            enable_widget(ABOVE, DISABLED);
            enable_widget(19002, DISABLED);
            enable_widget(19023, DISABLED);
            enable_widget(BELOW, DISABLED);
        }
        line += 4;
        text = get_string(line);
        if (*text == '!') option_count = 2;
        else option_count = 3;
    }
}

void draw_goal_label(WidgetPtr w)
{
    register int line;
    Text text;
    solve_box.color = 0;
    line = SECTION;
    switch (w->id) {
    case PART_NAME:
        solve_box.style = 2;
        solve_box.flags = CENTER_X;
        solve_box.x = w->bounds.x;
        solve_box.y = w->bounds.y + 2;
        text = get_string(line);
        break;
    case DESCRIPTION:
        solve_box.style = 0;
        solve_box.x = w->bounds.x + 4;
        solve_box.y = w->bounds.y + 4;
        if (use_frame) {
            line = line + goal_option * 2;
            solve_box.flags = CENTER_X;
            text = get_string(line);
        } else text = 0;
        break;
    default:
        solve_box.x = w->bounds.x + 7;
        solve_box.y = w->bounds.y + 4;
        solve_box.flags = 0x400;
        solve_box.style = 2;
        line = 2001;
        text = get_string(line);
        solve_box.color = 12;
    }
    solve_box.text = text;
    solve_box.w = w->bounds.w - 4;
    solve_box.h = w->bounds.h;
    solve_box.font = dialog_fonts[0];
    solve_box.flags |= CENTER_Y | MULTILINE;
    draw_text_box(&solve_box);
    select_font(-1);
}

int has_goals(void)
{
    return goals_enabled;
}

int preview_event(WidgetPtr w, int unused)
{
    Rect bounds;

    (void)unused;
    if (preview_wait) preview_wait--;
    else if (++preview_frame <= preview_end && preview_anim != extra_anim)
        w->dirty = 2;
    else if (preview_anim == extra_anim && preview_frame <= preview_end) {
        if (preview_frame == preview_end) {
            preview_wait = 20;
            w->dirty = 0;
        } else w->dirty = 2;
    } else if (preview_anim != extra_anim && extra_anim) {
        preview_anim = extra_anim;
        preview_end = extra_end;
        preview_frame = 0;
        anim_bounds(extra_anim, 0, &bounds);
        CENTER_PREVIEW(w, bounds);
        w->dirty = 2;
    } else {
        preview_frame = first_text[0] ? far_number(first_text) : goal_start;
        preview_end = last_text[0] ? far_number(last_text) : goal_end;
        if (preview_override) preview_frame = preview_override;
        preview_anim = goal_anim;
        if (preview_frame != 1) w->dirty = 2;
        anim_bounds(goal_anim, 0, &bounds);
        CENTER_PREVIEW(w, bounds);
        if (fast_preview) w->dirty = 2;
        else {
            w->dirty = 10;
            preview_wait = 10;
        }
    }
    return 0;
}

void draw_goal_preview(WidgetPtr w)
{
    int enabled, right, left, top, bottom;
    enabled = port_enabled;
    left = port_left;
    top = port_top;
    bottom = port_bottom;
    right = port_right;
    port_enabled = 1;
    port_left = w->bounds.x & ~7;
    port_top = w->bounds.y;
    port_bottom = w->bounds.y + w->bounds.h - 1;
    port_right = (w->bounds.x + w->bounds.w) | 7;
    pen_color = fill_color = 11;
    fill_style = 1;
    fill_box(w->bounds.x, w->bounds.y, w->bounds.w + 1, w->bounds.h);
    draw_anim(preview_anim, preview_frame, preview_x, preview_y, 0);
    port_enabled = enabled;
    port_left = left;
    port_top = top;
    port_bottom = bottom;
    port_right = right;
}

/* These parts can append the explosion animation to a preview. */
static int can_explode(unsigned type)
{
    int result = 0;
    switch (type) {
    case 19: case 55: case 70: case 74: result = 1;
    }
    return result;
}

void setup_goal_preview(void)
{
    Text text;
    WidgetPtr w;
    Rect bounds;
    register int line, frame;
    w = find_widget(PREVIEW);
    preview_anim = goal_anim = part_anims[goal_part->type];
    line = SECTION + 1;
    goal_column = 0;
    frame = 0;
    text = get_string(line);
    if (far_number(text) || *text == '@') {
        if (*text == '@') {
            fast_preview = 1;
            text++;
        } else fast_preview = 0;
        frame = goal_part->frame;
        find_goal_column(goal_part);
        goal_start = preview_frame = goal_frame(line, 0);
        preview_end = goal_end = goal_frame(line, 1);
    }
    if (!can_explode(goal_part->type)) extra_anim = 0;
    anim_bounds(preview_anim, 0, &bounds);
    CENTER_PREVIEW(w, bounds);
    preview_frame = goal_start = frame;
    preview_wait = 1;
    bind_widget(PREVIEW, preview_event, draw_goal_preview);
    enable_widget(PREVIEW, ALWAYS_CALL);
}

/* SOLVE.RES lists space-separated tag pairs. The second tag marks
   the frame after the range. An E requests the extra animation. */
int goal_frame(int line, int last)
{
    int tag;
    Text text;
    register int i, frame;
    text = get_string(line);
    for (i = 0; i < goal_column; i++) {
        text = far_find(text, ' ');
        if (text) text++;
    }
    if (*text == '@') text++;
    if (last) {
        text = far_find(text, ',');
        if (text) text++;
    }
    tag = far_number(text);
    frame = anim_start(goal_anim, tag);
    frame = last ? frame - 1 : frame;
    if (last && can_explode(goal_part->type)) {
        text = far_find(text, 'E');
        if (text) {
            extra_anim = part_anims[41];
            extra_end = anim_start(extra_anim, -1);
        } else extra_anim = 0;
    }
    return frame;
}

/* Preserve the selected condition when a programmable part changes
   appearance. Each column describes one starting frame. */
void remap_goal(PartPtr part)
{
    int column;
    Text text;
    register int section;
    string_table(SOLVE_STRINGS, "solve.res", 0);
    goal_slot = goal_index(part);
    if (goal_slot) {
        goal_anim = part_anims[part->type];
        find_goal_column(part);
        column = goal_column;
        section = find_section(SOLVE_STRINGS, '!', part->type + 1);
        text = get_string(section + 1);
        goal_column = 0;
        while (text && *text != '!' && *text != '@') {
            if ((preview_frame = goal_frame(section + 1, 0)) == SELECTED.first) {
                goal_option = 1;
                break;
            }
            if ((preview_frame = goal_frame(section + 3, 0)) == SELECTED.first) {
                goal_option = 3;
                break;
            }
            if ((preview_frame = goal_frame(section + 5, 0)) == SELECTED.first) {
                goal_option = 5;
                break;
            }
            text = far_find(text, ' ');
            if (text) text++;
            goal_column++;
        }
        if (goal_option) {
            goal_column = column;
            SELECTED.first = goal_frame(section + goal_option, 0);
            SELECTED.last = goal_frame(section + goal_option, 1);
        }
    }
    release_strings(SOLVE_STRINGS);
}

void find_goal_column(PartPtr part)
{
    int line, frame, anim, tag;
    Text text;
    register int i, start;

    anim = part_anims[part->type];
    line = find_section(SOLVE_STRINGS, '!', part->type + 1) + 1;
    goal_column = 0;
    frame = 0;
    text = get_string(line);
    if (far_number(text) || *text == '@') {
        if (*text == '@') {
            fast_preview = 1;
            text++;
        } else fast_preview = 0;
        frame = part->frame;
        i = 0;
        goal_column = 0;
        while (text) {
            tag = far_number(text);
            start = anim_start(anim, tag);
            if (frame == start) {
                goal_column = i;
                break;
            }
            text = far_find(text, ' ');
            if (text) {
                text++;
                i++;
            }
        }
    }
}

int override_frame(int type)
{
    register int column = goal_column, section;
    int frame, tag;
    Text text;
    section = find_section(SOLVE_STRINGS, '!', type + 1);
    section = LINE;
    text = get_string(section);
    frame = 0;
    while (column > 0) {
        text = far_find(text, ' ');
        if (text) text++;
        column--;
    }
    text = far_find(text, '&');
    if (text) {
        text++;
        tag = far_number(text);
        frame = anim_start(goal_anim, tag);
        text = far_find(text, '%');
        fast_preview = text ? 1 : 0;
        preview_wait = fast_preview ? 0 : 10;
    } else {
        fast_preview = 0;
        preview_wait = 10;
    }
    return frame;
}

void set_advanced_goals(int value)
{
    advanced = value;
}

int advanced_goals(void)
{
    return advanced;
}
