/* 1562:4C4F. Draw a widget handle clipped to the left edge. */
#include "field.h"

extern int handles_bmp;

void draw_widget_handle(WidgetPtr w)
{
    int flip, x, frame, saved;
    if (!(w->flags & 8) && action != 0x2000) {
        saved = port_left;
        if (port_left < clip_left) {
            if (port_right < clip_left)
                return;
            port_left = clip_left;
        }
        frame = w->orientation > 1 ? 42 : 41;
        flip = (w->orientation & 1) ? 2 : 0;
        if (flip)
            x = w->bounds.x - 4;
        else
            x = w->bounds.x;
        blit_bitmap(get_bitmap(handles_bmp, frame), x, w->bounds.y, flip);
        port_left = saved;
    }
}
