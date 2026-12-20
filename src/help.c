/* Overlay 60. Context help and the Professor's puzzle tutorial. */
#include "iface.h"
#include "panel.h"
#include "sound.h"
#include "help.h"

#define HELP_BOX 23100
#define VOICE 23106
#define BODY 23107
#define EXIT_HELP 23111
#define NEXT_STEP 23112
#define RETRY 23113
#define NAME_EDIT 23114
#define NAME_LABEL 23115
#define DONE 23118
#define PAGE_UP 23119
#define PAGE_DOWN 23120
#define PICK_HELP 23121
#define NO_TOPIC 23200

extern int dialog_delay, pick_background, level_state, level_dirty;
extern int restrict_mouse, two_player, probing_cd, disk_error;
extern int scroll_widget, scroll_lines, visible_lines, total_lines;
extern char level_name[], level_goal[];
extern char help_name[30], help_text[670];
extern int help_step, help_done_x, help_pick_x, help_voice;

void select_default_cursor(void);
void enable_group(int);
void disable_group(int);
void set_default_widget(int);
void close_dialog(int, int, WidgetPtr);
void set_delay(int);
void mark_screen(int);
void update_mouse_bounds(int);
void refresh_screen(int);
void release_strings(unsigned);
Text far_copy(Text, const char far *);
int far_number(Text);
PartPtr pick_part(PartPtr);
void show_part_info(void);
void show_music_box(void);
int file_dialog(int);
void ov63_34(void);
int ov63_43(void);
void ov63_48(int, int);
int ov64_75(void);
int ov65_4d(void);
void ov65_52(void);
void ov65_57(int);
int ov65_5c(void);
void show_hint_box(void);
int ov69_3e(int);
void *fopen(const char *, const char *);
int fclose(void *);
int sprintf(char *, const char *, ...);

/* Together with help.h these declarations determine the stub order. */
void help_event(int);
void setup_help(int);
void set_help_topic(unsigned);
void pick_help_topic(void);
Text find_help_topic(unsigned);
void check_help_target(void);
void tutorial_text(void);
int count_help_parts(void);
int save_tutorial(void);

/* The same step can be attempted before the player performs its
   action. Only the passed mask advances the tutorial. */
int tutorial_actions = 0, tutorial_passed = 0, tutorial_tried = 0;
int help_result = 0, help_action = 0, help_done = 0, help_topic = 0;
int saved_group = 0, help_group = 0, help_depth = 0, tutorial_started = 0;

void reset_tutorial(void)
{
    tutorial_actions = 0;
    tutorial_passed = 0;
    tutorial_tried = 0;
}

void mark_tutorial_step(int step)
{
    tutorial_actions |= step;
}

void show_help(int topic)
{
    WidgetPtr box;
    int group, first, cancel;
    int order[] = {PICK_HELP, NEXT_STEP, NAME_LABEL, RETRY,
                   PAGE_UP, PAGE_DOWN, DONE, EXIT_HELP, 0};

    box = find_widget(HELP_BOX);
    select_default_cursor();
    if (!box) {
        if (!load_interface("HELP.ITF", 0)) return;
        help_group = level_number;
        string_table(10000, "PROFESOR.RES", 0);
        string_table(8000, "HELP.RES", 0);
        help_done_x = find_widget(DONE)->bounds.x;
        help_pick_x = find_widget(PICK_HELP)->bounds.x;
    } else {
        /* Nested help borrows the open interface under a new group. */
        help_depth++;
        saved_group = level_number;
        group = help_group;
        enable_group(group);
        enable_widget(NAME_LABEL, DISABLED);
        level_number += 100;
        help_group = level_number;
        regroup_widgets(0, group, help_group);
    }
    setup_help(topic);
    if (topic) {
        first = PICK_HELP;
        cancel = DONE;
    } else {
        first = NEXT_STEP;
        cancel = EXIT_HELP;
    }
    widget_order(first, cancel, order);
    draw_field(topic ? HELP_BOX : 0);
    help_result = 0;
    while (!help_result) {
        poll_input();
        dispatch_events(help_group, help_event);
        if (help_result != 2) {
            present_frame();
            finish_frame(1);
            set_delay(dialog_delay);
        }
    }
    close_dialog(HELP_BOX, 1, 0);
    if (help_depth) {
        help_depth--;
        regroup_widgets(0, help_group, group);
        help_group = group;
        level_number = saved_group;
        disable_group(help_group);
        help_result = 0;
    } else {
        release_strings(10000);
        release_strings(8000);
        unload_interface(0, level_number);
        while (ov63_43() && !topic)
            ;
    }
    poll_input();
    help_text[0] = 0;
    help_topic = 0;
    switch (help_action) {
    case STEP_HINTS:
        if (mode != 1 && mode != 6) {
            if (!ov65_5c()) {
                mark_screen(1);
                show_dialog(0, 31112, 31107, 0, 600);
            } else if (ov65_4d()) ov65_52();
            else ov65_57(2);
        } else show_hint_box();
        break;
    case PICK_HELP:
        if (mode == 3) set_help_topic(HELP_BOX);
        else pick_help_topic();
        break;
    }
}

#define RESTORE_HELP() \
    enable_group(level_number); \
    enable_widget(NAME_LABEL, DISABLED)

#define CHOOSE_SOUND() \
    disable_group(level_number); \
    close_dialog(HELP_BOX, 1, 0); \
    ov63_34(); \
    show_music_box(); \
    RESTORE_HELP()

#define ENTER_GOAL() \
    tutorial_tried |= STEP_GOAL_TEXT; \
    disable_group(level_number); \
    refresh_screen(1); \
    level_dirty = 1; \
    edit_goal(1); \
    enable_group(help_group); \
    enable_widget(NAME_LABEL, DISABLED); \
    set_widget_dirty(HELP_BOX, level_number, 2)

#define BEGIN_NAME() \
    if (level_name[0]) far_copy(help_name, level_name); \
    clear_widget_flags(NAME_EDIT, DISABLED); \
    clear_widget_flags(NEXT_STEP, DISABLED); \
    enable_widget(RETRY, DISABLED); \
    enable_widget(EXIT_HELP, DISABLED)

#define NAME_PROMPT() \
    index = 10034; \
    text = get_string(index); \
    far_copy(help_text, text)

/* Both step scans double the mask in AX before copying it back to
   the index register. BCC otherwise doubles SI or DI in place. */
void help_event(int id)
{
    register int step, index;
    Text text;

    for (step = 1; tutorial_passed & step; _AX = step, step = _AX << 1)
        ;
    switch ((unsigned)id) {
    case NAME_EDIT:
        far_copy(level_name, help_name);
        clear_widget_flags(NEXT_STEP, DISABLED);
        clear_widget_flags(RETRY, DISABLED);
        clear_widget_flags(EXIT_HELP, DISABLED);
        enable_widget(NAME_LABEL, DISABLED);
        wait_release();
        tutorial_tried |= STEP_NAME;
        setup_help(0);
        clear_widget_flags(NAME_EDIT, DISABLED);
        set_widget_dirty(0, help_group, 2);
        set_widget_dirty(NEXT_STEP, 0, 2);
        set_widget_dirty(RETRY, 0, 2);
        set_widget_dirty(NAME_EDIT, 0, 2);
        set_widget_dirty(NAME_LABEL, 0, 2);
        buttons = 0;
        break;
    case NEXT_STEP:
        switch (step) {
        case STEP_INTRO:
            tutorial_started = 1;
            tutorial_passed |= STEP_INTRO;
            tutorial_tried |= STEP_INTRO;
            setup_help(0);
            draw_field(HELP_BOX);
            break;
        case STEP_PARTS:
            if ((tutorial_tried & step) && count_help_parts() > 4) {
                tutorial_passed |= STEP_PARTS;
                /* Keep this call separate from the shared redraw path. */
                asm push 0
                asm call far ptr setup_help
                asm add sp,2
            } else {
                tutorial_tried |= STEP_PARTS;
                help_action = STEP_PARTS;
                help_result = 1;
            }
            draw_field(HELP_BOX);
            break;
        case STEP_SOUND:
            if (tutorial_tried & step) tutorial_passed |= STEP_SOUND;
            else {
                tutorial_tried |= STEP_SOUND;
                CHOOSE_SOUND();
                help_action = STEP_SOUND;
            }
            setup_help(0);
            draw_field(HELP_BOX);
            break;
        case STEP_GOAL_TEXT:
            if ((tutorial_tried & step) && level_goal[0])
                tutorial_passed |= STEP_GOAL_TEXT;
            else {
                ENTER_GOAL();
                help_action = STEP_GOAL_TEXT;
            }
            setup_help(0);
            draw_field(HELP_BOX);
            break;
        case STEP_NAME:
            if ((tutorial_tried & step) && level_name[0]) {
                tutorial_passed |= step;
                setup_help(0);
                draw_field(HELP_BOX);
                break;
            }
            BEGIN_NAME();
            set_widget_dirty(0, level_number, 2);
            set_widget_dirty(0, level_number, 2);
            position_caret(NAME_EDIT, 0, 0);
            NAME_PROMPT();
            break;
        case STEP_CONDITIONS:
            if (tutorial_tried & step) {
                tutorial_passed |= STEP_CONDITIONS;
                setup_help(0);
                draw_field(HELP_BOX);
                break;
            }
            help_result = 1;
            tutorial_tried |= STEP_CONDITIONS;
            help_action = STEP_CONDITIONS;
            break;
        case STEP_HINTS:
            if (tutorial_tried & step) {
                tutorial_passed |= STEP_HINTS;
                setup_help(0);
                draw_field(HELP_BOX);
                break;
            }
            help_result = 1;
            tutorial_tried |= STEP_HINTS;
            help_action = STEP_HINTS;
            break;
        case STEP_LOCK:
            tutorial_passed |= STEP_LOCK;
            tutorial_tried |= STEP_LOCK;
            tutorial_actions |= STEP_LOCK;
            disable_group(level_number);
            lock_parts(0);
            RESTORE_HELP();
            enable_widget(DONE, DISABLED);
            enable_widget(NAME_EDIT, DISABLED);
            set_widget_dirty(HELP_BOX, level_number, 2);
            update_mouse_bounds(0);
            setup_help(0);
            draw_field(HELP_BOX);
            break;
        case STEP_UNLOCK:
            if (tutorial_tried & step) {
                tutorial_passed |= STEP_UNLOCK;
                tutorial_actions |= STEP_UNLOCK;
                setup_help(0);
                draw_field(HELP_BOX);
                break;
            }
            help_result = 1;
            help_action = STEP_UNLOCK;
            tutorial_tried |= STEP_UNLOCK;
            break;
        case STEP_SAVE:
            if (tutorial_tried & step) {
                tutorial_passed |= STEP_SAVE;
                setup_help(0);
                draw_field(HELP_BOX);
                break;
            }
            disable_group(level_number);
            if (save_tutorial()) level_state = 0;
            else level_state = 1;
            RESTORE_HELP();
            enable_widget(DONE, DISABLED);
            tutorial_actions |= STEP_SAVE;
            if (!level_state) tutorial_tried |= STEP_SAVE;
            setup_help(0);
            draw_field(HELP_BOX);
            break;
        }
        break;
    case RETRY:
        /* Inline the two action stores here so BCC keeps both copies
           of the sound and goal sequences in the Next and Retry paths. */
        switch (step) {
        case STEP_PARTS:
            if (tutorial_started) {
                help_result = 1;
                goto update;
            }
            help_result = 1;
            help_action = 0;
            break;
        case STEP_SOUND:
            CHOOSE_SOUND();
            asm mov word ptr help_action,4  /* STEP_SOUND */
            setup_help(0);
            draw_field(HELP_BOX);
            break;
        case STEP_GOAL_TEXT:
            ENTER_GOAL();
            asm mov word ptr help_action,8  /* STEP_GOAL_TEXT */
            setup_help(0);
            draw_field(HELP_BOX);
            break;
        case STEP_NAME:
            BEGIN_NAME();
            wait_release();
            position_caret(NAME_EDIT, 0, 0);
            set_widget_dirty(0, help_group, 2);
            NAME_PROMPT();
            buttons = 0;
            break;
        case STEP_CONDITIONS:
            help_result = 1;
            help_action = STEP_CONDITIONS;
            break;
        case STEP_HINTS:
            help_result = 1;
            help_action = STEP_HINTS;
            break;
        case STEP_LOCK:
            tutorial_passed |= STEP_LOCK;
            goto update;
        case STEP_UNLOCK:
            help_result = 1;
            help_action = STEP_UNLOCK;
            break;
        case STEP_SAVE:
            disable_group(level_number);
            file_dialog(2);
            RESTORE_HELP();
            enable_widget(DONE, DISABLED);
            enable_widget(NAME_EDIT, DISABLED);
            if (!level_state) {
                tutorial_tried |= STEP_SAVE;
                tutorial_passed |= STEP_SAVE;
            } else tutorial_actions |= STEP_SAVE;
            draw_field(HELP_BOX);
update:
            setup_help(0);
            break;
        }
        break;
    case EXIT_HELP:
        if (!(step & STEP_FINISH) && mode == 6) {
            update_mouse_bounds(HELP_BOX);
            if (show_dialog(0, 31136, 31114, 31115, 0)) {
                help_result = 2;
                help_action = 0;
                tutorial_actions = 0;
                tutorial_tried = 0;
                tutorial_passed = 0;
                mode = 7;
            } else draw_field(HELP_BOX);
            break;
        }
        /* Fall through */
    case 65124U:
        help_result = 1;
        help_action = 0;
        mode = 7;
        break;
    case DONE:
        help_result = 1;
        help_done = 1;
        help_action = 0;
        if (step & STEP_FINISH) {
            tutorial_actions = 0;
            tutorial_tried = 0;
            tutorial_passed = 0;
            mode = 7;
        }
        break;
    case PICK_HELP:
        help_result = 1;
        if (mode == 3) help_action = 0;
        else help_action = PICK_HELP;
        break;
    case PAGE_UP:
        if (scroll_lines) scroll_lines -= help_step;
        if (scroll_lines < 0) scroll_lines = 0;
        goto page;
    case PAGE_DOWN:
        if (total_lines - visible_lines > scroll_lines) {
            scroll_lines += visible_lines;
            help_step = visible_lines;
        }
page:
        set_widget_dirty(BODY, 0, 2);
        /* Fall through */
    case NAME_LABEL:
        /* Keep the fifth jump table slot pointing at the epilogue.
           BCC removes an empty case but emits no bytes for this move. */
        _AX = _AX;
    }
}

void setup_help(register int topic)
{
    WidgetPtr w;
    set_edit_text(BODY, help_text, 670);
    set_edit_text(NAME_EDIT, help_name, 30);
    enable_widget(BODY, DISABLED);
    enable_widget(NAME_EDIT, DISABLED);
    enable_widget(NAME_LABEL, DISABLED);
    if (!topic) tutorial_text();
    else {
        enable_widget(NEXT_STEP, DISABLED);
        enable_widget(RETRY, DISABLED);
        enable_widget(EXIT_HELP, DISABLED);
        if (mode != 3) set_help_topic(topic);
    }
    scroll_widget = BODY;
    scroll_lines = 0;
    draw_widgets(BODY);
    if (total_lines <= visible_lines) {
        enable_widget(PAGE_UP, DISABLED);
        enable_widget(PAGE_DOWN, DISABLED);
        if ((w = find_widget(DONE)) != 0) w->bounds.x = help_done_x - 16;
        if ((w = find_widget(PICK_HELP)) != 0) w->bounds.x = help_pick_x - 16;
    } else {
        clear_widget_flags(PAGE_UP, DISABLED);
        clear_widget_flags(PAGE_DOWN, DISABLED);
    }
    ov63_48(VOICE, help_voice);
}

void pick_help_topic(void)
{
    int old_mode, old_players;
    register int root, group;

    old_mode = mode;
    mode = 3;
    old_players = two_player;
    two_player = 0;
    help_done = 0;
    draw_field(level_number > 5000 ? 1 : 0);
    string_table(8000, "HELP.RES", 0);
    root = 0;
    group = level_number;
    if (level_number > 5000) {
        root = next_widget(0, level_number)->id;
        group = find_widget(root)->group;
    }
    while (!help_done) {
        poll_input();
        if (scan_code == 15) move_focus(0, (modifiers & 4) ? -1 : 1, group, 1);
        if (scan_code == 1 && !capture) cancel_widget(group);
        check_help_target();
        present_frame();
        finish_frame(1);
        set_delay(3);
        if (!help_text[0] && (buttons & 2)) {
            set_help_topic(NO_TOPIC);
            help_topic = NO_TOPIC;
        }
        if (help_text[0]) {
            update_mouse_bounds(root);
            show_help(help_topic);
            draw_field(root);
        } else if (buttons & 2) {
            play_sound(3611, 0, 1, 1);
            process_sounds();
            set_help_topic(NO_TOPIC);
        }
    }
    release_strings(8000);
    mode = old_mode;
    two_player = old_players;
}

void set_help_topic(register unsigned id)
{
    Text text = find_help_topic(id);
    if (id >= 9000 && id <= 9999 && !restrict_mouse) text = 0;
    if (text) {
        /* Skip the numeric widget ID and separator in HELP.RES. */
        text += 7;
        far_copy(help_text, text);
        set_widget_dirty(BODY, 0, 2);
        help_topic = id;
    }
}

Text find_help_topic(unsigned id)
{
    register int index;
    register unsigned target = id;
    Text text;

    switch (target) {
    case 15019: target = 13026; break;
    }
    index = 8001;
    text = get_string(index);
    while (text) {
        text = get_string(index);
        if (far_number(text) == target) {
            index -= 8001;
            if (index >= 0) help_voice = index + 4500;
            else help_voice = 0;
            break;
        }
        index++;
    }
    if (!text) help_voice = 0;
    return text;
}

void check_help_target(void)
{
    int found, background;
    WidgetPtr w;
    PartPtr part;
    register int group, filter;

    filter = level_number < 5100 ? 0 : level_number;
    w = find_widget(0);
    group = filter;
    found = 0;
    while (w) {
        if (!filter) group = w->group;
        if (!(w->flags & DISABLED) && w->group == group &&
            w->bounds.x <= pointer_x && w->bounds.x + w->bounds.w > pointer_x &&
            w->bounds.y <= pointer_y && w->bounds.y + w->bounds.h > pointer_y &&
            (restrict_mouse || (unsigned)w->id < 9000 || (unsigned)w->id >= 10000) &&
            find_help_topic(w->id)) {
            found = 1;
            cursor_mode(32, 0);
            if (buttons & 6) {
                play_sound(3611, 0, 1, 1);
                process_sounds();
                set_default_widget(w->id);
                set_help_topic(w->id);
            }
            break;
        }
        w = w->prev;
    }
    if (!found && help_group < 5200) {
        background = pick_background;
        pick_background = 0;
        part = pick_part(0);
        if (part && !(part->flags3 & 0x1000)) cursor_mode(32, 0);
        else part = 0;
        if (part && (buttons & 6)) {
            play_sound(3611, 0, 1, 1);
            process_sounds();
            current_part = part;
            update_mouse_bounds(0);
            show_part_info();
            draw_field(0);
            current_part = 0;
        }
        pick_background = background;
    }
}

void tutorial_text(void)
{
    register int index, step;
    Text text;

    enable_widget(DONE, DISABLED);
    enable_widget(PICK_HELP, DISABLED);
    menu_edit = 1;
    hide_panel();
    show_panel();
    if (tutorial_started) tutorial_actions |= STEP_INTRO;
    if (count_help_parts() < 5) tutorial_actions &= ~STEP_PARTS;
    else {
        /* Both arms set the same bit. The original still tests the
           attempted mask before setting it. */
        if (tutorial_tried & STEP_PARTS) tutorial_actions |= STEP_PARTS;
        else tutorial_actions |= STEP_PARTS;
    }
    if (level_name[0]) mark_tutorial_step(STEP_NAME);
    else {
        tutorial_actions &= ~STEP_NAME;
        tutorial_passed &= ~STEP_NAME;
    }
    if (level_goal[0]) mark_tutorial_step(STEP_GOAL_TEXT);
    else {
        tutorial_actions &= ~STEP_GOAL_TEXT;
        tutorial_passed &= ~STEP_GOAL_TEXT;
    }
    if (ov65_5c()) mark_tutorial_step(STEP_HINTS);
    else tutorial_actions &= ~STEP_HINTS;
    if (ov64_75()) mark_tutorial_step(STEP_CONDITIONS);
    else tutorial_actions &= ~STEP_CONDITIONS;
    enable_widget(RETRY, DISABLED);

    index = 10001;
    for (step = 1; tutorial_passed & step; _AX = step, step = _AX << 1)
        ;
    if (tutorial_actions & step) index++;
    if (tutorial_tried & step) {
        index += 2;
        clear_widget_flags(RETRY, DISABLED);
    }
    switch (step) {
    case STEP_INTRO:
        tutorial_started = 1;
        break;
    case STEP_PARTS:
        index += 2;
        break;
    case STEP_SOUND:
        index += 6;
        if ((tutorial_tried & step) && (tutorial_actions & step)) index--;
        break;
    case STEP_GOAL_TEXT:
        index += 9;
        if (!level_goal[0]) enable_widget(RETRY, DISABLED);
        break;
    case STEP_NAME:
        index += 13;
        if (!level_name[0]) enable_widget(RETRY, DISABLED);
        break;
    case STEP_CONDITIONS:
        index += 21;
        break;
    case STEP_HINTS:
        index += 17;
        break;
    case STEP_LOCK:
        index += 25;
        break;
    case STEP_UNLOCK:
        index += 27;
        if (tutorial_tried & step) index--;
        if (tutorial_actions & step) index--;
        break;
    case STEP_SAVE:
        index += 29;
        if (tutorial_tried & step) {
            index--;
            enable_widget(RETRY, DISABLED);
        }
        break;
    case STEP_FINISH:
        index += 32;
        enable_widget(EXIT_HELP, DISABLED);
        enable_widget(NEXT_STEP, DISABLED);
        enable_widget(RETRY, DISABLED);
        enable_widget(NAME_LABEL, DISABLED);
        clear_widget_flags(DONE, DISABLED);
        break;
    }
    text = get_string(index);
    help_voice = index - 10001;
    if (help_voice < 0) help_voice = 0;
    else help_voice += 4000;
    far_copy(help_text, text);
}

int count_help_parts(void)
{
    int count = 0;
    PartPtr p;
    for (p = head_b; p; p = p->next) count++;
    for (p = head_a; p; p = p->next) count++;
    return count;
}

int save_tutorial(void)
{
    int saved;
    char name[13];
    register int i, error;

    probing_cd = 1;
    disk_error = 0;
    error = 1;
    /* Use the same fclose(fopen(...)) probe as the file dialog
       to find the first unused puzzle number. */
    for (i = 1; i < 10000; i++) {
        sprintf(name, "PUZB%04d.TIM", i);
        if (fclose(fopen(name, "rb"))) break;
    }
    saved = ov69_3e((int)name) == 1 ? 1 : 0;
    error = !saved;
    if (!error && disk_error) error = 5;
    probing_cd = 0;
    return !error;
}
