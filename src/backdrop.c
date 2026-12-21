/* Overlay 72. Tiled backgrounds for dialogs and the lower display. */
#include "backdrop.h"
#include "mstate.h"

extern int bitmap_flags, level_dirty;
extern WidgetPtr backdrop_widget;

int load_bitmap(char *, int);
int free_bitmap(int);

int backdrop_bitmap = 0, backdrop_frame = 0;

void open_backdrop(int id, register char *name, int frame)
{
    /* A new dialog can reuse the bitmap but has its own bounds. */
    if (!backdrop_active && name) {
        backdrop_bitmap = load_bitmap(name, bitmap_flags);
        backdrop_frame = frame;
        backdrop_active = 1;
        level_dirty = 1;
    }
    backdrop_widget = find_widget(id);
}

void close_backdrop(void)
{
    free_bitmap(backdrop_bitmap);
    backdrop_bitmap = 0;
    backdrop_active = 0;
    level_dirty = 1;
}

void draw_backdrop(int main_area)
{
    int width, height, top, bottom, right, left, enabled, page;
    Bitmap far *tile;
    register int x, y;

    tile = get_bitmap(backdrop_bitmap, backdrop_frame);
    if (!tile) return;
    top = port_top;
    bottom = port_bottom;
    left = port_left;
    right = port_right;
    enabled = port_enabled;
    page = draw_page;
    port_enabled = 1;
    if (port_top < 0) port_top = 0;
    if (port_left < 0) port_left = 0;
    if (screen_width - 1 < port_right) port_right = screen_width - 1;
    width = tile->width;
    height = tile->height;
    draw_page = game_page;

    /* Explicit sums keep BCC's loop increments through AX in both loops. */
    if (main_area) {
        if (screen_height - 1 < port_bottom) port_bottom = screen_height - 1;
        for (y = -23; y < screen_height; y = y + height) {
            for (x = -16; x < screen_width; x = x + width) {
                /* Tiles touching the left or top edge still get drawn. */
                if (backdrop_widget->bounds.x < x && backdrop_widget->bounds.y < y &&
                    backdrop_widget->bounds.x + backdrop_widget->bounds.w > x + width - 1 &&
                    backdrop_widget->bounds.y + backdrop_widget->bounds.h > y + height - 1)
                    continue;
                blit_bitmap(tile, x, y, 0);
            }
        }
    } else {
        if (video_rows - 1 < port_bottom) port_bottom = video_rows - 1;
        /* The lower display starts partway through a tile row. */
        for (y = -(height - (screen_height + 23) % height) + 1; y < video_rows; y = y + height)
            for (x = -16; x < screen_width; x = x + width)
                blit_bitmap(tile, x, y, 0);
    }

    port_top = top;
    port_bottom = bottom;
    port_left = left;
    port_right = right;
    port_enabled = enabled;
    draw_page = page;
}
