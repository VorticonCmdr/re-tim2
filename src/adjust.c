/* 3908:168F. Apply selected changes to both the hit area and text box. */
#include "iface.h"

#define ADJUST(rect) \
    if (p->flags & 1) (rect).x += dx; \
    if (p->flags & 2) (rect).y += dy; \
    if (p->flags & 4) (rect).w += dx; \
    if (p->flags & 8) (rect).h += dy

void adjust_widgets(WidgetAdjustment far *list, register int dx, register int dy)
{
    WidgetAdjustment far *p;
    WidgetPtr w;
    if (list) {
        for (p = list; p->id; p++) {
            w = find_widget(p->id);
            if (w) {
                ADJUST(w->bounds);
            }
            if (w && w->type == EDIT_WIDGET) {
                ADJUST(EDIT(w)->box);
            }
        }
    }
}
