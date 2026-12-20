/* 1436:08AB. Playfield setup, the main event loop and two-player turns. */
#include "field.h"

#define MODE_TWO_PLAYER 2
#define MODE_MENU 7
#define EXIT_GAME 1

extern void far *game_palette;
extern int field_top, field_bottom, field_left, field_right;
extern int timer_active, timed_ticks, two_player;
extern int pending_frames;
extern Widget far *widget;
extern int player, last_turn, turn, time_a, time_b;
extern char label_a[], label_b[];
extern WidgetPtr capture;
extern PartPtr drag_a, drag_b, drag_c;

void ov81_20(void);
void init_1233(void);
void set_palette(void far *);
void mouse_04d8(int);
void prepare_all(void);
void init_0004(void);
void ov53_5c(void);
void ov54_3e(void);
void play_sound(int, int, int, int);
void mouse_palette(void far *);
void ov70_2a(void);
void ov73_39(void);
void show_menu(void);
void draw_field(int);
void ov53_34(void);
int in_playfield(void);
void ov50_61(void);
void dispatch_events(int, void (*)(void));
void ov70_25(void);
void mark_connections(PartPtr, int);
void mark_part(PartPtr, int);
void ov70_20(void);
int part_3678(PartPtr);
void ov70_84(void);
void update_turn(void);
void draw_preview(void);
void set_delay(int);
void frame_482a(void);

void setup_playfield(void)
{
    int i;

    ov81_20();
    draw_page = game_page;
    init_1233();
    set_palette(game_palette);
    mouse_04d8(0);
    field_top = 0;
    field_bottom = screen_height - 1;
    field_left = 0;
    field_right = 567;
    clip_left = field_left;
    clip_right = field_right;
    clip_top = field_top;
    clip_bottom = field_bottom;
    full_left = full_top = 0;
    full_right = screen_width - 1;
    full_bottom = screen_height - 1;
    prepare_all();
    for (i = 0; i < PART_TYPE_COUNT; i++)
        if (part_types[i]->create)
            part_types[i]->create(0);
    init_0004();
    ov53_5c();
    ov54_3e();
    sound_id = 1000;
    play_sound(sound_id, 0, 0, 1);
}

void game_loop(void)
{
    PartPtr previous;
    /* The original first clears SI on entry to the playfield. An explicit
       initial value here would change the generated code. */
    int outside;

    setup_playfield();
    timer_active = 0;
    mouse_palette(game_palette);
    ov70_2a();
    action = IDLE;
    two_player = 0;
    ov73_39();
    mode = MODE_MENU;
    outline_style = line_color = -1;
    previous = current_part = 0;
    while (action != EXIT_GAME) {
        two_player = mode == MODE_TWO_PLAYER;
        while (mode == MODE_MENU) {
            show_menu();
            if (mode != MODE_MENU)
                draw_field(0);
        }
        outline_style = line_color = -1;
        previous = current_part;
        poll_input();
        cursor_mode(-3, 0);
        if (tool != 9 && !(tool & 0x8000)) {
            ov53_34();
            if (widget && widget->callback && !in_playfield())
                widget->callback(widget, 0);
            dispatch_events(0, ov50_61);
            if (mode == MODE_MENU)
                continue;
        }
        if (in_playfield() && !widget) {
            ov70_25();
            outside = 0;
        } else if (!widget) {
            if (tool == 9 || (tool & 0x8000))
                ov70_25();
            if (current_part && !outside) {
                mark_connections(current_part, 3);
                mark_part(current_part, 3);
                if (tool != 9 && !(tool & 0x8000))
                    current_part = 0;
                outside = 1;
            }
            ov70_20();
        }
        if ((previous && (previous->flags3 & 0x2000)) ||
            (current_part && (current_part->flags3 & 0x2000))) {
            part_3678(0);
            if (current_part)
                part_3678(current_part);
        }
        mark_part(current_part, 0);
        ov70_84();
        update_turn();
        present_frame();
        if (pending_frames) {
            draw_preview();
            pending_frames--;
        }
        finish_frame(1);
        set_delay(3);
        frame_482a();
    }
}

void turn_02ba(void);
void turn_02f6(void);
void ov50_43(int, char *, char *, int, int);

void update_turn(void)
{
    int cursor;
    if (mode == MODE_TWO_PLAYER) {
        if (last_turn != turn) {
            last_turn = turn;
            player = 1 - player;
            timed_ticks = 0;
        }
        if (!timed_ticks && !capture && action != 0x2000) {
            timer_active = 0;
            player = 1 - player;
            play_sound(3064, 0, 1, 1);
            sound_0ac9();
            timed_ticks = player ? time_b : time_a;
            player_color = player ? 9 : 12;
            turn_02ba();
            turn_02f6();
            present_frame();
            cursor = player ? 35 : 34;
            cursor_mode(cursor, -36);
            ov50_43(0, label_b, label_a, 0, 0);
            draw_field(0);
            present_frame();
            drag_b = drag_a = drag_c = 0;
            timer_active = 1;
        }
        if (!cursor_mode(-4, 0)) {
            cursor = player ? 35 : 34;
            cursor_mode(cursor, -36);
        }
    }
}
