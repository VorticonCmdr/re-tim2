#include "behave.h"

/* 2354:B187 | Type 127 */
void resize_127(PartPtr p)
{
    p->size.x = p->default_size.x;
    p->size.y = p->default_size.y;
}

/* 2354:B19F | Type 127 */
void draw_127(PartPtr p, int pass)
{
    if (!p->span_a[0]) p->span_a[0] = 5;
    if (render_flags & 4) {
        fill_style = 1;
        pen_color = fill_color = p->span_a[0];
        fill_box(p->position.x - origin_x, p->position.y - origin_y, p->size.x, p->size.y);
    }
}
