/* 30FC:111B. Restore the old cursor background and save the clipped
   rectangle under the new frame. Page zero may be on the lower display. */
extern int painting_cursor, saved_port, saved_left, saved_right, saved_top;
extern int saved_bottom, saved_work, saved_draw;
void cursor_port(int);
void draw_bitmap(Bitmap *, int, int, int);

#define CURSOR_PAGE(p) ((p) ? game_page : ms_page[0].lower ? 0xa000 : page_base)

void paint_cursor(int page)
{
    int x, y, left, top, w, h, cx, cy, cw, ch, frame;
    if (page != 0 && page != 1) return;
    if (painting_cursor) return;
    painting_cursor = 1;
    if (!ms_page[page].background) return;
    if (!ms_frames) ms_page[page].requested = HIDDEN;
    if (mouse_ready) get_position(&x, &y);
    else {
        x = cursor_x;
        y = cursor_y;
    }
    cursor_x = x;
    cursor_y = y;
    frame = ms_page[page].requested;
    if (frame != HIDDEN) {
        left = x;
        top = y;
        if (ms_hotspots) {
            left -= ms_hotspots[frame].x;
            top -= ms_hotspots[frame].y;
        }
        w = ms_frames[frame]->width;
        h = ms_frames[frame]->height;
    } else left = top = w = h = 0;
    cx = left < 0 ? 0 : left;
    cy = top < 0 ? 0 : top;
    cw = (left + w >= screen_width ? screen_width : left + w) - cx;
    ch = (video_rows && mouse_visible ?
         (top + h >= video_rows ? video_rows : top + h) :
         (top + h >= screen_height ? screen_height : top + h)) - cy;

    if (ms_page[page].drawn != frame || ms_page[page].x != cx ||
        ms_page[page].y != cy || ms_page[page].w != cw ||
        ms_page[page].h != ch || ms_replace) {
        cursor_port(0);
        port_left = port_top = 0;
        port_right = screen_width - 1;
        port_bottom = (!ms_page[0].lower ? screen_height : video_rows) - 1;
        port_enabled = 1;
        work_page = draw_page = CURSOR_PAGE(page);
        if (!ms_replace) {
            if (ms_page[page].drawn != HIDDEN) RESTORE_PAGE(page);
            ms_page[page].drawn = frame;
            ms_page[page].x = cx;
            ms_page[page].y = cy;
            ms_page[page].w = cw;
            ms_page[page].h = ch;
            ms_page[page].lower = mouse_visible;
            port_bottom = (!ms_page[0].lower ? screen_height : video_rows) - 1;
            work_page = draw_page = CURSOR_PAGE(page);
            if (frame != HIDDEN) {
                if (cw <= 0 || ch <= 0) cx = cy = 0;
                else capture_box(ms_page[page].background, cx, cy, cw, ch);
            }
        }
        if (frame != HIDDEN) draw_bitmap(ms_frames[frame], left, top, 0);
        cursor_port(1);
    }
    painting_cursor = 0;
}

void cursor_port(int restore)
{
    if (!restore) {
        saved_port = (signed char)port_enabled;
        saved_left = port_left;
        saved_right = port_right;
        saved_top = port_top;
        saved_bottom = port_bottom;
        saved_draw = draw_page;
        saved_work = work_page;
    } else {
        port_enabled = saved_port;
        port_left = saved_left;
        port_right = saved_right;
        port_top = saved_top;
        port_bottom = saved_bottom;
        draw_page = saved_draw;
        work_page = saved_work;
    }
}

#define RECORD_PRESS(b) { \
    if (mouse_ready) get_position(&mouse_x, &mouse_y); \
    else { mouse_x = cursor_x; mouse_y = cursor_y; } \
    (b)->ticks = ms_delay; \
}

/* 158A. Report clicks on press or release according to the current mode.
   Only timer polls advance the double-click and drag timeout. */
int button_event(int index, int down)
{
    ButtonState far *b = &ms_button[index];
    if (ms_flags & ON_RELEASE) {
        if (b->down != down) {
            b->down = down;
            if (!down) {
                if (b->event != 8) {
                    b->clicks++;
                    if ((b->clicks == 1 && b->event != 2) || (ms_flags & SINGLE_ONLY))
                        b->event = 2;
                    else b->event = 4;
                } else b->event = 0;
            }
            RECORD_PRESS(b);
        }
        if (!ms_from_mouse && b->ticks) b->ticks--;
        if (!b->ticks || b->clicks > 0) {
            if (down) b->event = 8;
            else if (!b->clicks) b->event = 0;
            b->clicks = 0;
            return b->event;
        }
        return down;
    }
    if (!(ms_flags & ON_RELEASE)) {
        b->event = 0;
        if (b->down != down) {
            b->down = down;
            if (down) {
                b->clicks++;
                /* Separate branches keep the original ES reload. */
                if (b->clicks != 2) goto single;
                if (ms_flags & SINGLE_ONLY) {
single:
                    b->event = 2;
                } else b->event = 4;
            }
            RECORD_PRESS(b);
        }
        if (!ms_from_mouse && b->ticks) b->ticks--;
        if (!b->ticks) {
            if (down) b->event = 8;
            b->clicks = 0;
            b->ticks = 0;
        }
        return b->event;
    }
    return 0;
}
