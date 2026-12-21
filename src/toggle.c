/* 1426:000A. Type 3 buttons animate toward the selected endpoint. */
#include "iface.h"

int toggle_event(WidgetPtr w, int inside)
{
    ToggleWidget far *data = TOGGLE(w);
    register unsigned target;

    if ((buttons & 6) && w != capture && inside)
        data->selected = !data->selected;
    target = data->selected ? data->anim.count - 1 : 0;
    if (data->anim.frame < target) {
        data->anim.frame++;
        w->dirty = 2;
    } else if (data->anim.frame > target) {
        data->anim.frame--;
        w->dirty = 2;
    }
    if (data->anim.frame == target) {
        capture = 0;
        return NOTIFY | STOP_DISPATCH;
    }
    capture = w;
    return STOP_DISPATCH;
}

int set_toggle(int id, register int selected)
{
    WidgetPtr w = find_widget(id);

    if (!w || w->type != TOGGLE_WIDGET) return 0;
    TOGGLE(w)->selected = selected;
    TOGGLE(w)->anim.frame = selected ? TOGGLE(w)->anim.count - 1 : 0;
    w->dirty = 2;
    return 1;
}
