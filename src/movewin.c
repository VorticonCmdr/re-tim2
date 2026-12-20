/* 3908:15FB. Move all members of the selected widget's group. */
#include "iface.h"

void move_interface(int id, register int dx, register int dy)
{
    EditWidget far *edit;
    WidgetPtr w = find_widget(id);
    if (w) {
        w = find_group(find_widget(0), w->group, 0);
        while (w && (dx || dy)) {
            w->bounds.x += dx;
            w->bounds.y += dy;
            if (w->type == EDIT_WIDGET) {
                edit = EDIT(w);
                edit->box.x += dx;
                edit->box.y += dy;
            }
            w = w->sibling;
        }
    }
}
