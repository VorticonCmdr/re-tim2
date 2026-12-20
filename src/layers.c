/* 1562:16CF. Redraw widgets under the cleared regions. */
#include "field.h"

extern int widget_group;
WidgetPtr find_group(WidgetPtr, int, int);
void mouse_bounds(int, int, int, int, int);

void frame_16cf(void)
{
    Region *r;
    for (r = cleared_regions; r && r->next; r = r->next) {
    }
    if (r) {
        r->next = free_regions;
        free_regions = cleared_regions;
        cleared_regions = 0;
    }
}

void draw_group(int id)
{
    WidgetPtr last, w, prev;
    int group, left, top, right, bottom, x1, y1, x2, y2;
    Region *r;

    /* For id == 0 the original uses the group slot as it stands. */
    if (id) {
        w = find_widget(id);
        if (!w)
            return;
        group = w->group;
    }
    w = find_group(find_widget(0), group, 0);
    if (!w)
        return;
    x1 = y1 = 999;
    x2 = y2 = 0;
    prev = 0;
    last = w;
    while (w) {
        if (w->bounds.x < x1)
            x1 = w->bounds.x;
        if (w->bounds.x + w->bounds.w >= x2)
            x2 = w->bounds.x + w->bounds.w - 1;
        if (w->bounds.y < y1)
            y1 = w->bounds.y;
        if (w->bounds.y + w->bounds.h >= y2)
            y2 = w->bounds.y + w->bounds.h - 1;
        last = w;
        w = w->sibling;
        last->sibling = prev;
        prev = last;
    }
    for (r = cleared_regions; r; r = r->next) {
        left = r->left;
        top = r->top;
        right = r->right;
        bottom = r->bottom;
        if (x1 <= right && x2 >= left && y1 <= bottom && y2 >= top && top <= bottom) {
            port_enabled = 1;
            port_left = left < 0 ? 0 : left;
            port_right = right;
            port_top = top;
            port_bottom = bottom;
            for (w = last; w; w = w->sibling)
                if (w->draw)
                    w->draw(w);
        }
    }
    use_full_clip();
}

void draw_layer(int overlay)
{
    Region *r;
    WidgetPtr w;
    int left, top, right, bottom, x1, y1, x2, y2;

    for (r = cleared_regions; r; r = r->next) {
        left = r->left;
        top = r->top;
        right = r->right;
        bottom = r->bottom;
        port_enabled = 1;
        port_left = left < 0 ? 0 : left;
        port_right = right;
        port_top = top;
        port_bottom = bottom;
        for (w = find_widget(-1); w; w = w->next) {
            x1 = w->bounds.x;
            y1 = w->bounds.y;
            x2 = x1 + w->bounds.w - 1;
            y2 = y1 + w->bounds.h - 1;
            if (w->draw && x1 <= right && x2 >= left &&
                y1 <= bottom && y2 >= top && top <= bottom &&
                w->group != widget_group &&
                ((overlay && w->group > 5000 && w->group == level_number && !w->dirty) ||
                 (!overlay && w->group != level_number)))
                w->draw(w);
        }
    }
    use_full_clip();
}

void frame_19ec(void)
{
    Region *r;
    int left, top, right, bottom;
    for (r = cleared_regions; r; r = r->next) {
        left = r->left;
        top = r->top;
        right = r->right;
        bottom = r->bottom;
        mouse_bounds(left, top, right - left + 1, bottom - top + 1, 0);
    }
}
