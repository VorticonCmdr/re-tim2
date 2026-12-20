/* 36A0:0B45. The frontmost widget has the highest group and ID.
   prev walks towards the back, next towards the front. */
#include "events.h"

int add_widget(WidgetPtr w)
{
    WidgetPtr next, p;
    register unsigned count = 0, id;
    if (!w) return count;
    if (w->prev) {
        while (w) {
            next = w->prev;
            w->prev = 0;
            count = add_widget(w) + count;
            w = next;
        }
        return count;
    }
    p = front_widget;
    id = 1;
    while (p) {
        if (w->id == p->id) return 0;
        if ((unsigned)p->id >= id) id = p->id + 1;
        p = p->prev;
    }
    if (!w->id) w->id = id;
    w->flags |= WIDGET_NEW;
    widgets_added = 1;
    for (p = front_widget; p; p = p->prev) {
        if (p->group < w->group) break;
        if (p->group == w->group && (unsigned)p->id < (unsigned)w->id) break;
    }
    if (p == front_widget) {
        w->next = 0;
        w->prev = front_widget;
        if (front_widget) front_widget->next = w;
        else back_widget = w;
        front_widget = w;
    } else if (p) {
        w->next = p->next;
        w->prev = p;
        w->next->prev = w;
        w->prev->next = w;
    } else {
        w->next = back_widget;
        w->prev = 0;
        back_widget->prev = w;
        back_widget = w;
    }
    return 1;
}

WidgetPtr remove_widget(register int id, register unsigned group)
{
    WidgetPtr p, tail, next, removed = 0;
    int ids[2];
    next = front_widget;
    tail = removed;
    while ((p = next) != 0) {
        next = p->prev;
        if (p->id == id || (!id && group && p->group == group)) {
            if (p == current_widget) {
                current_widget = p->next;
                widget_removed = 1;
            }
            if (!p->next) {
                front_widget = p->prev;
                if (front_widget) front_widget->next = 0;
                else back_widget = 0;
            } else if (p->prev) {
                p->next->prev = p->prev;
                p->prev->next = p->next;
            } else {
                back_widget = p->next;
                back_widget->prev = 0;
            }
            if (!tail) {
                tail = removed = p;
                tail->prev = tail->next = 0;
            } else {
                tail->prev = p;
                p->next = tail;
                p->prev = 0;
                tail = p;
            }
            if (capture == p) capture = 0;
            ids[0] = p->id;
            ids[1] = 0;
            clear_order(ids);
            if (id) next = 0;
        }
    }
    return removed;
}

WidgetPtr find_widget(int id)
{
    WidgetPtr p;
    if (!id) return front_widget;
    if (id == -1) return back_widget;
    for (p = front_widget; p && p->id != id; p = p->prev) ;
    return p;
}

unsigned enable_widget(int id, register unsigned flags)
{
    WidgetPtr w = find_widget(id);
    unsigned old;
    if (!id || !w) return 0;
    flags &= ~6;
    old = w->flags;
    w->flags |= flags;
    return old;
}

unsigned clear_widget_flags(int id, register unsigned flags)
{
    WidgetPtr w = find_widget(id);
    unsigned old;
    if (!id || !w) return 0;
    flags &= ~6;
    old = w->flags;
    w->flags &= ~flags;
    return old;
}

/* Return the previous redraw count of the last matching widget.
   The original leaves the result undefined for an empty group. */
int set_widget_dirty(int id, register unsigned group, register int dirty)
{
    WidgetPtr w;
    int old;
    if (!group) {
        w = find_widget(id);
        if (!w) return 0;
        old = w->dirty;
        w->dirty = dirty;
    } else {
        for (w = front_widget; w; w = w->prev)
            if (w->group == group) {
                old = w->dirty;
                w->dirty = dirty;
            }
    }
    return old;
}

#define INSIDE(item) ((item)->bounds.x <= pointer_x && \
                   (item)->bounds.x + (item)->bounds.w > pointer_x && \
                   (item)->bounds.y <= pointer_y && \
                   (item)->bounds.y + (item)->bounds.h > pointer_y)

/* Callbacks may remove the current widget or insert a new one. */
void dispatch_events(unsigned group, Notify notify)
{
    WidgetPtr w;
    unsigned cursor_group, cursor_id;
    register int result, inside;
    if (scan_code == 15) move_focus(0, (modifiers & 4) ? -1 : 1, group, 1);
    if (scan_code == 1 && !capture) cancel_widget(group);
    if (widgets_added) {
        for (w = front_widget; w; w = w->prev) w->flags &= ~WIDGET_NEW;
        widgets_added = 0;
    }
    if (capture && capture->callback) {
        w = capture;
        inside = INSIDE(w);
        widget_removed = 0;
        current_widget = w;
        result = w->callback(w, inside);
        if ((result & NOTIFY) && !widget_removed && notify) notify(w->id);
        if (result & STOP_DISPATCH) return;
    }
    cursor_group = cursor_id = 0;
    w = front_widget;
    while (w && w->group >= group && !(w->flags & WIDGET_NEW)) {
        inside = INSIDE(w);
        current_widget = w;
        widget_removed = 0;
        if (w->cursor && inside && !(w->flags & DISABLED) &&
            (w->group != cursor_group || (unsigned)w->id > cursor_id)) {
            cursor_mode(w->cursor, w->group);
            cursor_group = w->group;
            cursor_id = w->id;
        }
        if (w != capture && !(w->flags & DISABLED) &&
            ((inside && (buttons & 6)) || (w->flags & ALWAYS_CALL))) {
            if (w->callback) result = w->callback(w, inside);
            else result = NOTIFY;
            if ((result & NOTIFY) && !widget_removed && notify) notify(w->id);
            if (result & STOP_DISPATCH) break;
        }
        if (current_widget) w = current_widget->prev;
        else w = front_widget;
    }
}

int draw_widgets(int id)
{
    WidgetPtr w;
    register int count = 0;
    for (w = back_widget; w; w = widget_removed ? current_widget : w->next) {
        current_widget = w;
        widget_removed = 0;
        if ((!id && w->dirty) || w->id == id) {
            if (w->dirty) w->dirty--;
            if (w->draw) {
                count++;
                w->draw(w);
            }
            if (id) break;
        }
    }
    return count;
}

WidgetPtr next_widget(int id, register unsigned group)
{
    WidgetPtr w = find_widget(id);
    if (w) {
        if (!group) return w->prev;
        w = w->prev;
        while (w && w->group > group) w = w->prev;
        if (w && w->group == group) return w;
    }
    return 0;
}

WidgetPtr find_group(WidgetPtr w, int group, register int flags)
{
    WidgetPtr first = 0, last = 0;
    while (w) {
        if ((!group || w->group == group) && (!flags || (w->flags & flags))) {
            w->sibling = 0;
            if (last) last->sibling = w;
            if (!first) first = w;
            last = w;
        }
        w = w->prev;
    }
    return first;
}

int position_caret(int id, int limit, Notify notify)
{
    WidgetPtr w = capture;
    if (w && w->callback && w->callback(w, 2) == NOTIFY && notify) notify(w->id);
    if (capture) return 0;
    w = find_widget(id);
    caret_limit = limit;
    if (w && w->callback && w->callback(w, 3) == NOTIFY && notify) notify(w->id);
    return capture ? 1 : 0;
}

int regroup_widgets(int id, unsigned group, register unsigned target)
{
    WidgetPtr w, list;
    if ((!id && !group) || !target) return 0;
    list = remove_widget(id, group);
    if (!list) return 0;
    for (w = list; w; w = w->prev) w->group = target;
    add_widget(list);
    return 1;
}
