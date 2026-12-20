/* 1562:209D. Center the selected bitmap on the pointer. */
#include "field.h"
#include "partbin.h"

void draw_preview(void)
{
    int x, y, type;
    Point pos, size;
    Bitmap far *bitmap;

    use_full_clip();
    type = current_part->type;
    bitmap = part_icon(type);
    draw_page = game_page;
    x = pointer_x - bitmap->width / 2;
    y = pointer_y - bitmap->height / 2;
    blit_bitmap(bitmap, x, y, 0);
    pos.x = x;
    pos.y = y;
    size.x = bitmap->width;
    size.y = bitmap->height + 1;
    mark_area(&pos, &size, 2);
}
