/* 2F91:0EBD. Tiled drawing uses the same EMS mapping as blit_bitmap. */
#include "bitmap.h"

void draw_tile(Bitmap *, int, int, int, int, int);

void tile_bitmap(Bitmap far *bmp, int x, int y, int flip, int width, int height)
{
    Bitmap copy;
    unsigned frame, bank;

    copy = *bmp;
    frame = EMS_SEGMENT;
    bank = copy.segment & 255;
    if (copy.segment - bank == frame) {
        map_ems(bitmap_banks[bank]);
        copy.segment = frame;
        draw_tile(&copy, x, y, flip, width, height);
        copy.segment = copy.segment + bank;
        restore_ems();
    } else
        draw_tile(&copy, x, y, flip, width, height);
}
