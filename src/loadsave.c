/* Overlay 74. Choose the file dialog command from the control panel. */
#include "iface.h"

#define LOADSAVE_BOX 14000
#define SAVE_BUTTON 14005
#define LOAD_BUTTON 14007
#define CANCEL_BUTTON 14008

extern int level_state, loadsave_result;

void select_default_cursor(void);
void run_dialog(int *, void (*)(unsigned), int);
void close_dialog(int, int, WidgetPtr);

int choose_load_save(void);
void loadsave_event(unsigned);

int choose_load_save(void)
{
    int order[] = {CANCEL_BUTTON, LOAD_BUTTON, SAVE_BUTTON, 0};

    select_default_cursor();
    if (load_interface("LOADSAVE.ITF", 0)) {
        widget_order(level_state ? SAVE_BUTTON : LOAD_BUTTON, CANCEL_BUTTON, order);
        draw_field(LOADSAVE_BOX);
        run_dialog(&loadsave_result, loadsave_event, level_number);
        close_dialog(LOADSAVE_BOX, 1, 0);
        unload_interface(0, level_number);

        switch (loadsave_result) {
        case LOAD_BUTTON: return 1;
        case SAVE_BUTTON: return 2;
        }
    }
    return 0;
}

void loadsave_event(unsigned id)
{
    switch (id) {
    case 65124U:
        loadsave_result = CANCEL_BUTTON;
        break;
    case SAVE_BUTTON: case LOAD_BUTTON: case CANCEL_BUTTON:
        loadsave_result = id;
        break;
    }
}
