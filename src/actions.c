/* 36A0:15EC. Keyboard navigation uses a zero-terminated list of IDs. */
#include "events.h"

int widget_order(int first, int cancel, int far *ids)
{
    int far *p;
    int pair[2];
    int left;
    enable_widget(first, DEFAULT_WIDGET);
    enable_widget(cancel, CANCEL_WIDGET);
    if (first) {
        pair[0] = first;
        pair[1] = 0;
        widget_order(0, 0, pair);
    }
    if (!ids) return 0;
    clear_order(ids);
    p = tab_order;
    for (left = TAB_LIMIT; left && *p; p++, left--) ;
    if (left < 2) return 0;
    while (*ids && left--) {
        *p = *ids;
        ids++;
        p++;
    }
    return 1;
}

void clear_order(int far *ids)
{
    int far *p, far *dst;
    int left;
    register int removed;
    if (ids) {
        removed = 0;
        while (*ids) {
            for (p = tab_order; *p && *p != *ids; p++) ;
            if (*p) {
                if (*p == focus_id) focus_id = 0;
                *p = 0;
                removed++;
            }
            ids++;
        }
        if (removed) {
            p = dst = tab_order;
            for (left = TAB_LIMIT; left; p++, left--)
                if (*p) *dst++ = *p;
            while (removed--) *dst++ = 0;
        }
    }
}

#define CENTER_ON(item) mouse_position((item)->bounds.x + (item)->bounds.w / 2, \
                                    (item)->bounds.y + (item)->bounds.h / 2)

int move_focus(int id, int step, unsigned group, int move)
{
    WidgetPtr w;
    register int i;
    if (!id) id = focus_id;
    if (!id) id = focus_default(0, 0);
    if (!id) id = tab_order[0];
    for (i = 0; i < TAB_LIMIT; i++)
        if (tab_order[i] == id) break;
    if (i >= TAB_LIMIT) return 0;
    if (step) {
        step = step < 0 ? -1 : 1;
        do {
            i += step;
            if (i < 0) {
                while (++i < TAB_LIMIT - 2 && tab_order[i + 1]) ;
            } else if (i == TAB_LIMIT || !tab_order[i]) i = 0;
            if (tab_order[i] == id) break;
            w = find_widget(tab_order[i]);
        } while (!w || w->group < group || (w->flags & DISABLED));
    }
    focus_id = tab_order[i];
    if (move) {
        w = find_widget(focus_id);
        if (w && w->group >= group && !(w->flags & DISABLED)) CENTER_ON(w);
    }
    return focus_id;
}

int focus_default(register unsigned group, int move)
{
    WidgetPtr w = find_group(find_widget(0), 0, DEFAULT_WIDGET), best = 0;
    while (w) {
        if (w->group >= group && (!best || w->group > best->group)) best = w;
        w = w->sibling;
    }
    if (best) return move_focus(best->id, 0, 0, move);
    return 0;
}

int cancel_widget(register unsigned group)
{
    WidgetPtr w = find_group(find_widget(0), 0, CANCEL_WIDGET), best = 0;
    while (w) {
        if (w->group >= group && (!best || w->group > best->group)) best = w;
        w = w->sibling;
    }
    if (best && !(best->flags & DISABLED)) {
        CENTER_ON(best);
        read_input();
        buttons = 2;
        return best->id;
    }
    return 0;
}

int in_tab_order(int id)
{
    int i;
    for (i = 0; i < TAB_LIMIT; i++)
        if (tab_order[i] == id) return 1;
    return 0;
}
