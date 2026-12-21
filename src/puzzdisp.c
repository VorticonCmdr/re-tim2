/* Overlay 80. Puzzle title, bin artwork and introductory voice. */
#include "puzzdisp.h"
#include "iface.h"
#include "progress.h"
#include "profesor.h"
#include "sound.h"

#define PUZZLE_GROUP 34000U
#define BIN_FRAME 34001U
#define NUMBER 34002U
#define TITLE 34003U
#define DONE 34004U
#define FIRST_ICON 34005U
#define DOS_BIN 6

extern int bin_mode, state_6716, turn, dialog_fonts[];
extern char level_name[], puzzle_label[20];
extern TextBox puzzle_box;
extern int puzzle_title_done;

void select_default_cursor(void);
void run_dialog(int *, void (*)(unsigned), int);
void close_dialog(int, int, WidgetPtr);
int cd_state(int);
int sprintf(char *, const char *, ...);
void draw_text_box(Box);

void show_puzzle_title(void)
{
    register unsigned i;

    select_default_cursor();
    if (!load_interface("PUZZDISP.ITF", 0)) return;
    widget_order(DONE, DONE, 0);
    set_widget_frame(BIN_FRAME, bin_mode + 48);
    bind_widget(TITLE, 0, draw_puzzle_title);
    bind_widget(NUMBER, 0, draw_puzzle_title);
    for (i = 0; i <= DOS_BIN; i++)
        enable_widget(FIRST_ICON + i, DISABLED);
    clear_widget_flags(FIRST_ICON + bin_mode, DISABLED);
    if (bin_mode == DOS_BIN) enable_widget(NUMBER, DISABLED);

    halt_sound(sound_id);
    draw_field(PUZZLE_GROUP);
    play_sound(sound_id, 0, 0, 1);
    if (state_6716 != DOS_BIN) play_voice(turn + 5000);
    run_dialog(&puzzle_title_done, puzzle_title_event, level_number);
    close_dialog(PUZZLE_GROUP, 1, 0);
    unload_interface(0, level_number);
    reset_stream();
    cd_state(0);
    sound_state(0, 0);
    sound_state(1000, 0);
    sound_state(2000, 0);
    sound_state(3000, 0);
}

void puzzle_title_event(unsigned id)
{
    switch (id) {
    case DONE: case 65124U:
        puzzle_title_done = 1;
        break;
    }
}

void draw_puzzle_title(WidgetPtr w)
{
    Text text;

    switch ((unsigned)w->id) {
    case NUMBER:
        puzzle_box.style = 0;
        puzzle_box.x = w->bounds.x;
        puzzle_box.y = w->bounds.y + 4;
        puzzle_box.w = w->bounds.w;
        puzzle_box.h = w->bounds.h;
        puzzle_box.style = 1;
        puzzle_box.color = 5;
        if (bin_mode != DOS_BIN) {
            text = get_string(2064);
            sprintf(puzzle_label, "%Fs %d", text, puzzle_index() + 1);
            text = puzzle_label;
        } else
            text = 0;
        break;
    default:
        puzzle_box.x = w->bounds.x + 6;
        puzzle_box.y = w->bounds.y + 4;
        puzzle_box.w = w->bounds.w - 9;
        puzzle_box.h = w->bounds.h - 6;
        puzzle_box.style = 1;
        puzzle_box.color = 15;
        text = level_name;
        break;
    }
    puzzle_box.text = text;
    puzzle_box.font = dialog_fonts[0];
    puzzle_box.flags = 0x1302;
    draw_text_box(&puzzle_box);
    select_font(-1);
}
