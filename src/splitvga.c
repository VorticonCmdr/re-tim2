/* Overlay 81. Restore the split display after a full-screen sequence. */
#include "mstate.h"

extern void far *black_palette;
int split_screen(int);

void ensure_split_screen(void)
{
    if (!video_rows) {
        set_palette(black_palette);
        hide_cursor();
        video_rows = split_screen(377);
        reset_clip();
        draw_page = 0xa000;
        pen_color = fill_color = 0;
        fill_style = 1;
        fill_box(0, 0, screen_width, video_rows);
        draw_page = page_base;
        fill_box(0, 0, screen_width, screen_height);
    }
}
