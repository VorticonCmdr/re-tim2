/* Overlay 57. Puzzle completion dialog and the deferred button actions. */
#include "level.h"
#include "progress.h"
#include "iface.h"
#include "panel.h"
#include "sound.h"

#define SOLVED_BOX 17000
#define DISMISS 17002
#define ADVANCE 17003
#define REPLAY 17004
#define CHOICE_OFFSET 10000
#define RUN 0x2000

extern int solved_result, bin_mode, turn;
void show_bin_solved(int);
void run_dialog(int *, void (*)(unsigned), int);
void close_dialog(int, int, WidgetPtr);

void show_puzzle_solved(void);
void solved_event(unsigned);

void show_puzzle_solved(void)
{
    int first;
    register int result;
    int order[] = {REPLAY, ADVANCE, DISMISS, 0};

    if (!load_interface("PUZZSOLV.ITF", 0)) return;
    if (bin_mode != 6) {
        /* Check the previous status before recording this solution. */
        first = !puzzle_solved(turn);
        result = record_solution();
        if (result && first && mode != 2 && bin_mode != 5 && !modal_a && !modal_b)
            show_bin_solved(result);
    }
    widget_order(ADVANCE, REPLAY, order);
    play_sound(3617, 0, 1, 1);
    draw_field(SOLVED_BOX);
    run_dialog(&solved_result, solved_event, level_number);
    solved_event(solved_result + CHOICE_OFFSET);
    close_dialog(SOLVED_BOX, 1, 0);
    unload_interface(0, level_number);
}

void solved_event(register unsigned id)
{
    switch (id) {
    case 65124U:
        solved_result = DISMISS;
        break;
    case DISMISS: case ADVANCE: case REPLAY:
        solved_result = id;
        break;
    case ADVANCE + CHOICE_OFFSET:
        set_panel_toggle(0);
        advance_level();
        /* Fall through to the same idle state as dismiss. */
    case DISMISS + CHOICE_OFFSET:
        solved_result = 1;
        action = IDLE;
        break;
    case REPLAY + CHOICE_OFFSET:
        solved_result = 1;
        action = RUN;
        break;
    }
}
