/* Overlay 62. Bulk part locking and hints. */
#include "iface.h"
#include "panel.h"

#define HTLOCK_BOX 31000
#define LOCK_ALL 31004
#define UNLOCK_ALL 31005
#define HINTS 31006
#define DISMISS 31007
#define CHOICE_OFFSET 10000U

extern unsigned htlock_group;
void run_dialog(int *, void (*)(unsigned), int);
void update_mouse_bounds(int);
void show_hint_box(void);

void show_hint_lock_box(void);
void hint_lock_event(unsigned);

int htlock_result = 0;

void show_hint_lock_box(void)
{
    int order[] = {DISMISS, LOCK_ALL, UNLOCK_ALL, HINTS, 0};

    if (!load_interface("HTLOCK.ITF", 0)) return;
    htlock_group = level_number;
    enable_widget(LOCK_ALL, 0x8000);
    enable_widget(UNLOCK_ALL, 0x8000);
    enable_widget(HINTS, 0x8000);
    widget_order(LOCK_ALL, DISMISS, order);
    draw_field(HTLOCK_BOX);
    run_dialog(&htlock_result, hint_lock_event, htlock_group);
    unload_interface(0, level_number);
    /* Apply the saved choice after the dialog's widgets are gone. */
    hint_lock_event(htlock_result + CHOICE_OFFSET);
}

void hint_lock_event(register unsigned id)
{
    /* Keep comparisons in AX and reuse the first test's flags for JA.
       Only the four raw button IDs index the jump table with BX. */
    _AX = id;
    if (_AX == LOCK_ALL + CHOICE_OFFSET) goto lock;
    asm ja upper
    switch (_AX -= LOCK_ALL) {
    default: break;
upper:
        switch (_AX) {
        case UNLOCK_ALL + CHOICE_OFFSET: goto unlock;
        case HINTS + CHOICE_OFFSET: goto hints;
        case 65124U:
            htlock_result = DISMISS;
            break;
        }
        break;
    case 0: case 1: case 2: case 3:
        htlock_result = id;
        break;
lock:
        draw_field(0);
        lock_parts(1);
        break;
unlock:
        draw_field(0);
        unlock_parts(1);
        break;
hints:
        draw_field(0);
        update_mouse_bounds(0);
        show_hint_box();
        break;
    }
}
