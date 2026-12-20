/* 30FC:0579. Coordinate page changes and rectangle copies with the
   cursor background saved on each page. */
void copy_box(int, int, int, int);
void set_palette(void far *);
void restore_box(void far *, int, int, int, int);
void capture_box(void far *, int, int, int, int);

#define RESTORE_PAGE(p) restore_box(ms_page[p].background, ms_page[p].x, \
    ms_page[p].y, ms_page[p].w, ms_page[p].h)

void mouse_update(int wait, int copy)
{
    CursorPage temp;
    cursor_mode(-1, -1);
    ms_flipping = 1;
    if (!mouse_visible && (!(ms_flags & COPY_PAGE) || copy || ms_palette)) {
        ms_page[1].requested = ms_page[0].requested;
        ms_page[1].drawn = HIDDEN;
        paint_cursor(1);
    }
    if (!(ms_flags & COPY_PAGE)) {
        ms_lock = 1;
        present_page(!ms_palette && wait);
        if (!mouse_visible) {
            temp = ms_page[0];
            ms_page[0] = ms_page[1];
            ms_page[1] = temp;
        }
        ms_lock = 0;
        work_page = page_base;
        draw_page = game_page;
        if (ms_palette) {
            set_palette(ms_palette);
            ms_palette = 0;
        }
        if (!copy && !mouse_visible) {
            if (ms_page[1].drawn != HIDDEN)
                RESTORE_PAGE(1);
        } else if (copy) {
            ms_lock = 1;
            copy_box(0, 0, screen_width, screen_height);
            if (ms_page[0].drawn != HIDDEN && !mouse_visible)
                RESTORE_PAGE(0);
            ms_lock = 0;
        }
    } else if (copy || ms_palette) {
        ms_lock = 1;
        if (copy) {
            draw_page = page_base;
            work_page = game_page;
            copy_box(0, 0, screen_width, screen_height);
            draw_page = game_page;
            work_page = page_base;
        }
        if (ms_page[1].drawn != HIDDEN && !mouse_visible)
            RESTORE_PAGE(1);
        ms_lock = 0;
        if (ms_palette) {
            set_palette(ms_palette);
            ms_palette = 0;
        }
    }
    ms_flipping = 0;
}

void mouse_rect(int x, int y, int w, int h)
{
    int left, width;
    CursorPage temp;

    left = x & ~7;
    width = ((x + w + 7) & ~7) - x;
    ms_lock = 1;
    if (!ms_frames || ms_page[0].drawn == HIDDEN ||
        (work_page != page_base && draw_page != page_base) ||
        ms_page[0].x >= left + width || ms_page[0].x + ms_page[0].w < left ||
        ms_page[0].y >= y + h || ms_page[0].y + ms_page[0].h < y) {
        copy_box(x, y, w, h);
    } else if (!(ms_flags & COPY_PAGE) || work_page == page_base) {
        ms_page[0].requested = HIDDEN;
        paint_cursor(0);
        copy_box(x, y, w, h);
        ms_page[0].requested = ms_selected;
        paint_cursor(0);
    } else {
        ms_page[1].requested = ms_page[0].requested;
        paint_cursor(1);
        copy_box(x, y, w, h);
        temp = ms_page[0];
        ms_page[0] = ms_page[1];
        ms_page[1].requested = HIDDEN;
        paint_cursor(1);
        ms_page[1] = temp;
        ms_page[1].drawn = HIDDEN;
    }
    ms_lock = 0;
}
