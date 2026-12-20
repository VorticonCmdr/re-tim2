/* Overlay 52. Main menu and the description below its buttons. */
#include "turns.h"
#include "partbin.h"

#define MENU_GROUP 16000
#define MENU_HELP 16017
#define FIRST_DESCRIPTION 5001
#define CHOICE_OFFSET 10000

extern int idle_ticks, idle_exit, level_state, pick_background, menu_edit;
extern int menu_result, menu_description, dialog_fonts[];
extern int player, timed_ticks, round_index, two_player, match_index, state_67f7;
extern PartPtr drag_a, drag_b;
extern void far *game_palette;
extern TextBox far menu_box;

void select_default_cursor(void);
void run_dialog(int *, void (*)(unsigned), int);
void update_mouse_bounds(int);
void set_default_widget(int);
void shutdown(int);
char *build_path(const char far *);
void *fopen(const char *, const char *);
int fclose(void *);
int sierra_intro(void);
int title_intro(void);
void credits(void);
void mouse_palette(void far *);
void reset_level(void);
void mark_screen(int);
unsigned random_word(void);
int setup_match(void);
int far_number(Text);
unsigned far_length(const char far *);
void draw_text_box(Box);
void ov54_39(void);
void ov54_3e(void);
void ov60_57(int);
unsigned ov67_52(int);
int ov67_57(int);
int ov67_8e(int);
void ov69_43(int, int);
void ov72_2a(int, char *, int);
void ov72_25(void);
void ov73_39(void);
void ov75_2f(void);
void ov76_2a(void);
void ov80_2a(void);
void ov81_20(void);

/* First declarations fix the reverse order of the five stub entries. */
void show_menu(void);
void menu_event(unsigned);
int track_menu_help(WidgetPtr, int);
void draw_menu_help(WidgetPtr);
int menu_background(WidgetPtr, int);

int menu_background(WidgetPtr w, int event)
{
    (void)w;
    (void)event;
    return 0;
}

void show_menu(void)
{
    int order[] = {16018, 16016, 16008, 16010, 16011, 16012, 16013, 16014, 16015, 0};

    select_default_cursor();
    if (load_interface("MAINMENU.ITF", 0)) {
        widget_order(16010, 16016, order);
        enable_widget(16008, 0x8000);
        enable_widget(16018, 0x8000);
        enable_widget(16016, 0x8000);
        enable_widget(MENU_HELP, ALWAYS_CALL);
        bind_widget(MENU_HELP, track_menu_help, draw_menu_help);
        bind_widget(MENU_GROUP, menu_background, 0);
        menu_description = 0;
        two_player = 0;
        ov72_2a(16001, "MAINBUTN.BMP", 4);
        close_goal_bar();
        init_goal_bar();
        recycle_regions();
        draw_field(MENU_GROUP);
        idle_exit = 1;
        idle_ticks = 3600;
        run_dialog(&menu_result, menu_event, level_number);
        idle_exit = 0;
        unload_interface(0, level_number);
        ov72_25();
        close_goal_bar();
        init_goal_bar();
        wait_release();
        /* Dispatch the choice after the menu is gone. A timeout leaves
           the result at zero, selecting the intro sequence. */
        menu_event(menu_result + CHOICE_OFFSET);
        configure_bin();
        if (mode == 6) ov60_57(0);
    }
}

void menu_event(register unsigned id)
{
    int old_mode = mode;
    int previous;

    select_default_cursor();
    switch (id) {
    case 16008:
        update_mouse_bounds(MENU_GROUP);
        set_default_widget(id);
        ov60_57(16001);
        draw_field(MENU_GROUP);
        break;
    case 16016:
        update_mouse_bounds(0);
        set_default_widget(id);
        if (show_dialog(0, 31113, 31114, 31115, 0)) {
            select_default_cursor();
            shutdown(0);
        }
        draw_field(MENU_GROUP);
        break;
    case 16014:
        /* The original tests write access by opening SIGNIN.RES in wb mode. */
        if (fclose(fopen(build_path("SIGNIN.RES"), "wb"))) {
            set_default_widget(id);
            update_mouse_bounds(0);
            show_dialog(0, 31207, 31186, 0, 0);
            draw_field(MENU_GROUP);
        } else
            menu_result = id;
        break;
    case 65124U:
        menu_result = 16013;
        break;
    case 16010:
    case 16011:
    case 16012:
    case 16013:
    case 16015:
    case 16018:
        menu_result = id;
        break;
    case CHOICE_OFFSET:
        close_goal_bar();
        if (!sierra_intro() && !title_intro()) credits();
        ov81_20();
        mode = 7;
        mouse_palette(game_palette);
        init_goal_bar();
        ov73_39();
        break;
    case 26011:
        level_state = 0;
        mode = 1;
        reset_level();
        close_goal_bar();
        init_goal_bar();
        pick_background = 0;
        configure_bin();
        reset_view(1);
        state_67f7 = 0;
        menu_edit = 1;
        break;
    case 26018:
        ov76_2a();
        break;
    case 26010:
        mode = 0;
        ov69_43(ov67_8e(-1), 0);
        close_goal_bar();
        init_goal_bar();
        ov54_39();
        menu_result = 1;
        pick_background = 0;
        configure_bin();
        reset_view(1);
        menu_edit = 0;
        level_state = 0;
        mark_screen(1);
        ov80_2a();
        draw_field(0);
        break;
    case 26012:
        /* Two-player setup avoids repeating the previous selection. */
        mode = 2;
        if (ov67_57(5)) {
            previous = match_index;
            while (previous == match_index)
                match_index = random_word() % ov67_52(5);
        }
        ov69_43(ov67_8e(5), 2);
        close_goal_bar();
        init_goal_bar();
        ov54_39();
        pick_background = 0;
        configure_bin();
        reset_view(1);
        draw_field(0);
        update_mouse_bounds(0);
        menu_edit = 0;
        if (setup_match() == 1) {
            player = 1;
            timed_ticks = 0;
            round_index = 1;
            player = 1;   /* Both stores are present in TIM2.EXE. */
            drag_a = drag_b = 0;
            score_a = score_b = 0;
            two_player = 1;
            mark_screen(1);
            ov80_2a();
            draw_field(0);
        } else {
            configure_bin();
            reset_view(1);
            mode = 7;
        }
        menu_result = 1;
        break;
    case 26013:
        ov75_2f();
        mode = 7;
        break;
    case 26014:
        ov73_39();
        break;
    case 26015:
        mode = 6;
        reset_level();
        close_goal_bar();
        init_goal_bar();
        pick_background = 0;
        configure_bin();
        reset_view(1);
        menu_edit = 1;
        break;
    }
    if (mode != old_mode) {
        ov54_39();
        if (menu_edit) ov54_3e();
    }
}

int track_menu_help(WidgetPtr w, int event)
{
    Text line;
    register int i, description;

    (void)event;
    w = find_group(find_widget(0), level_number, 0);
    line = 0;
    /* Menu descriptions use the widget ID plus 100 as their numeric key. */
    for (; w && !line; w = w->sibling) {
        if (w->bounds.x <= pointer_x && w->bounds.x + w->bounds.w > pointer_x &&
            w->bounds.y <= pointer_y && w->bounds.y + w->bounds.h > pointer_y) {
            for (i = 0; (line = get_string(FIRST_DESCRIPTION + i)) != 0; i++)
                if (far_number(line) == w->id + 100) break;
        }
    }
    description = line ? FIRST_DESCRIPTION + i : 0;
    if (description != menu_description) {
        menu_description = description;
        set_widget_dirty(MENU_HELP, 0, 2);
    }
    return 0;
}

void draw_menu_help(WidgetPtr w)
{
    Text line;

    line = get_string(menu_description);
    if (!line) return;
    line += 7;
    menu_box.text = line;
    menu_box.limit = far_length(line) + 1;
    menu_box.x = w->bounds.x;
    menu_box.y = w->bounds.y + 1;
    menu_box.w = w->bounds.w;
    menu_box.h = w->bounds.h;
    menu_box.font = dialog_fonts[0];
    menu_box.style = 0;
    menu_box.flags = 0x302;
    menu_box.color = 15;
    draw_text_box(&menu_box);
    select_font(-1);
}
