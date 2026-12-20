/* 30FC:2376. Eight consecutive frames form a rectangular border.
   The four edges tile independently, then the corners cover the joins. */
#include "field.h"

void draw_panel(int handle, int frame, int x, int y, int w, int h, int color)
{
    Bitmap far *bmp;
    int i, edge, enabled, right, bottom;
    Bitmap tile[8];
    int col, row;

    if (x + w < port_left || x > port_right || y + h < port_top || y > port_bottom)
        return;
    for (i = 0; i < 8; i++) {
        bmp = get_bitmap(handle, frame + i);
        if (!bmp) return;
        tile[i] = *bmp;
    }
    enabled = (signed char)port_enabled;
    right = port_right;
    bottom = port_bottom;
    port_enabled = 1;
    if (tile[0].width + tile[7].width < w && tile[0].height + tile[7].height < h) {
        fill_style = 1;
        pen_color = fill_color = color;
        fill_box(x + tile[0].width, y + tile[0].height,
                 w - tile[0].width - tile[7].width, h - tile[0].height - tile[7].height);
    }
    col = x + tile[0].width;
    edge = x + w - tile[2].width;
    edge += 7 - port_right % 8;
    if (edge >= port_left) {
        port_right = edge < right ? edge : right;
        bmp = get_bitmap(handle, frame + 1);
        while (col < x + w - tile[2].width) {
            blit_bitmap(bmp, col, y, 0);
            col += tile[1].width;
        }
    }
    col = x + tile[5].width;
    edge = x + w - tile[7].width;
    edge += 7 - port_right % 8;
    if (edge >= port_left) {
        port_right = edge < right ? edge : right;
        bmp = get_bitmap(handle, frame + 6);
        while (col < x + w - tile[7].width) {
            blit_bitmap(bmp, col, y + h - tile[6].height, 0);
            col += tile[6].width;
        }
    }
    port_right = right;
    row = y + tile[0].height;
    edge = y + h - tile[5].height;
    if (edge > port_top) {
        port_bottom = edge < bottom ? edge : bottom;
        bmp = get_bitmap(handle, frame + 3);
        while (row < y + h - tile[5].height) {
            blit_bitmap(bmp, x, row, 0);
            row += tile[3].height;
        }
    }
    row = y + tile[2].height;
    edge = y + h - tile[7].height;
    if (edge > port_top) {
        port_bottom = edge < bottom ? edge : bottom;
        bmp = get_bitmap(handle, frame + 4);
        while (row < y + h - tile[7].height) {
            blit_bitmap(bmp, x + w - tile[4].width, row, 0);
            row += tile[4].height;
        }
    }
    port_bottom = bottom;
    blit_bitmap(get_bitmap(handle, frame), x, y, 0);
    blit_bitmap(get_bitmap(handle, frame + 2), x + w - tile[2].width, y, 0);
    blit_bitmap(get_bitmap(handle, frame + 5), x, y + h - tile[5].height, 0);
    blit_bitmap(get_bitmap(handle, frame + 7), x + w - tile[7].width, y + h - tile[7].height, 0);
    port_enabled = enabled;
    port_right = right;
    port_bottom = bottom;
}
