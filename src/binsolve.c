/* Overlay 79. Show a silver cup for one puzzle bin or gold for all bins. */
#include "iface.h"
#include "profesor.h"

#define BIN_DIALOG 31000
#define MESSAGE 32007
#define DONE 32008
#define GOLD_CUP 32018
#define SILVER_CUP 32019
#define FIRST_BIN 32020
#define ALL_BINS 32025
#define PROFESSOR 32106
#define BIN_STRINGS 14000

extern int bin_mode, bin_solved_done;
extern char bin_message[254];

void select_default_cursor(void);
void run_dialog(int *, void (*)(unsigned), int);
void close_dialog(int, int, WidgetPtr);
void release_strings(unsigned);
Text far_copy(Text, const char far *);

void show_bin_solved(int);
void bin_solved_event(unsigned);

void show_bin_solved(int result)
{
    register int i;

    select_default_cursor();
    if (!load_interface("BINSOLVE.ITF", 0)) return;
    widget_order(DONE, DONE, 0);
    for (i = GOLD_CUP; i <= ALL_BINS; i++)
        enable_widget(i, DISABLED);
    string_table(BIN_STRINGS, "binsolve.res", 0);
    if (result == 4) {
        i = 5;
        clear_widget_flags(GOLD_CUP, DISABLED);
    } else {
        i = bin_mode;
        clear_widget_flags(SILVER_CUP, DISABLED);
    }
    clear_widget_flags(FIRST_BIN + i, DISABLED);
    set_edit_text(MESSAGE, bin_message, sizeof(bin_message));
    enable_widget(MESSAGE, DISABLED);
    far_copy(bin_message, get_string(BIN_STRINGS + 1 + i));
    open_professor(PROFESSOR, 0);
    draw_field(BIN_DIALOG);
    run_dialog(&bin_solved_done, bin_solved_event, level_number);
    /* The original releases the puzzle solver's string group here. */
    release_strings(6000);
    close_dialog(BIN_DIALOG, 1, 0);
    unload_interface(0, level_number);
    close_professor();
}

void bin_solved_event(unsigned id)
{
    switch (id) {
    case DONE:
        bin_solved_done = 1;
        break;
    }
}
