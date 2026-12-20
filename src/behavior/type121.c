#include "behave.h"

/* 2354:B857 | Type 121, 203, 205, 271, 280 */
void resize_121(PartPtr p)
{
    p->size.x = p->default_size.x;
    p->size.y = p->default_size.y;
}

/* 2354:B86F | Type 121, 122, 123, 124, 203, 205, 271, 280 */
void draw_121(PartPtr p, int pass)
{
    int top, bottom, left, right, anim;
    Rect tile;
    int width, height, x1, x2, y1, y2, x, y;

    if (render_flags & 4) {
        port_enabled = 1;
        top = port_top;
        bottom = port_bottom;
        right = port_right;
        left = port_left;
        if (p->position.x > port_left) port_left = p->position.x;
        if (p->position.x + p->size.x - 1 < port_right)
            port_right = p->position.x + p->size.x - 1;
        if (p->position.y > port_top) port_top = p->position.y;
        if (p->position.y + p->size.y - 1 < port_bottom)
            port_bottom = p->position.y + p->size.y - 1;
        port_left &= ~7;
        port_right |= 7;
        if (port_left <= port_right && port_top <= port_bottom) {
            anim = part_anims[p->type];
            anim_bounds(anim, 0, &tile);
            width = tile.w;
            height = tile.h;
            x1 = port_left / width * width;
            x2 = port_right + 1;
            y1 = port_top / height * height;
            y2 = port_bottom + 1;
            for (x = x1; x < x2; x += width)
                for (y = y1; y < y2; y += height)
                    draw_anim(anim, 0, x, y, 0);
        }
        port_top = top;
        port_bottom = bottom;
        port_right = right;
        port_left = left;
    }
}
