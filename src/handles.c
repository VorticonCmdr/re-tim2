/* 1562:303C. Animated selection border and edit handles. */
#include "field.h"

extern int frame_number, field_left, field_right, field_top, field_bottom;
extern int handles_bmp, handles_anm, handle_ids[], handle_base[], handle_frame[];
extern int active_handle, last_handle, handle_x, handle_y, video_rows;

Bitmap far *get_bitmap(int, int);
void tile_bitmap(Bitmap far *, int, int, int, int, int);
int anim_start(int, int);
void mouse_bounds(int, int, int, int, int);
void refresh_mouse(void);

void draw_border(Rect far *r, int style)
{
    int x, y;
    Bitmap far *bmp;
    int reverse, phase, left, right, top, bottom;

    phase = frame_number & 3;
    reverse = 4 - phase;
    left = r->w > 0 ? r->x : r->x + r->w;
    right = left + abs(r->w) - 1;
    top = r->h > 0 ? r->y : r->y + r->h;
    bottom = top + abs(r->h) - 1;
    port_left = left;
    port_right = right;
    port_top = top;
    port_bottom = bottom;
    port_enabled = 1;
    if (port_left < field_left) port_left = field_left;
    if (port_right > field_right) port_right = field_right;
    if (port_top < field_top) port_top = field_top;
    if (port_bottom > field_bottom) port_bottom = field_bottom;
    if (port_left <= port_right && port_top <= port_bottom) {
        bmp = get_bitmap(handles_bmp, style + 3);
        x = left;
        y = top - reverse;
        while (y < bottom) {
            tile_bitmap(bmp, x, y, 0, bmp->width, bmp->height);
            y += bmp->height;
        }
        bmp = get_bitmap(handles_bmp, style);
        x = left - phase;
        y = top;
        while (x < right) {
            tile_bitmap(bmp, x, y, 0, bmp->width, bmp->height);
            x += bmp->width;
        }
        bmp = get_bitmap(handles_bmp, style + 3);
        x = right - 1;
        y = top - phase;
        port_right++;
        while (y < bottom) {
            tile_bitmap(bmp, x, y, 0, bmp->width, bmp->height);
            y += bmp->height;
        }
        port_right--;
        bmp = get_bitmap(handles_bmp, style);
        x = left - reverse;
        y = bottom - 1;
        while (x < right) {
            tile_bitmap(bmp, x, y, 0, bmp->width, bmp->height);
            x += bmp->width;
        }
    }
    use_clip();
}

#define HANDLE(index, x, y) draw_anim(handles_anm, handle_frame[index], x, y, 0)

void draw_handles(int mask, Rect far *r)
{
    int i;
    int x1, xm, x2, y1, ym, y2;
    int top, left, right, bottom, small, frame;

    if (!handle_base[0])
        for (i = 0; i < 13; i++)
            handle_base[i] = handle_frame[i] = anim_start(handles_anm, handle_ids[i]);
    if (active_handle != last_handle) {
        if (last_handle != 14)
            handle_frame[last_handle] = handle_base[last_handle];
        if (active_handle != 14)
            handle_frame[active_handle] = handle_base[active_handle];
        last_handle = active_handle;
    }
    use_clip();
    top = left = right = bottom = 0;
    if (active_handle != 14) {
        handle_frame[active_handle]++;
        if (frame_end(handles_anm, handle_frame[active_handle]))
            handle_frame[active_handle] = handle_base[active_handle];
    }
    x1 = r->x - 36;
    y1 = r->y - 36;
    xm = r->x + (r->w - 36) / 2;
    ym = r->y + (r->h - 36) / 2;
    x2 = r->x + r->w;
    y2 = r->y + r->h;
    if (mask & 0x40) {
        HANDLE(7, x1, y1);
        top = left = 1;
    }
    if (mask & 0x3000) {
        HANDLE(11, x2, y1);
        HANDLE(12, x2, y2);
        top = bottom = right = 1;
    }
    if (mask & 1) {
        HANDLE(0, x1, ym);
        HANDLE(1, x2, ym);
        left = right = 1;
    }
    if (mask & 2) {
        HANDLE(2, xm, y1);
        HANDLE(3, xm, y2);
        top = bottom = 1;
    }
    if (mask & 0xc) {
        HANDLE(4, x1, y2);
        left = bottom = 1;
    }
    if (mask & 0x20) {
        HANDLE(9, x2, y2);
        right = bottom = 1;
    }
    if (mask & 0x200) {
        HANDLE(10, xm, y1);
        top = 1;
    }
    if (mask & 0x80) {
        HANDLE(8, x2, ym);
        right = bottom = 1;
    }
    if (mask & 0x800) {
        HANDLE(8, x1 + 16, y2 - 8);
        bottom = left = 1;
    }
    if (mask & 0x410) {
        small = (mask & 0x400) != 0;
        if (!small || x2 < field_right - 18) {
            handle_x = x2;
            right = 1;
        } else {
            handle_x = x1 + 18;
            left = 1;
        }
        if (!small || y1 >= -18) {
            handle_y = y1;
            top = 1;
        } else {
            handle_y = y2 - 18;
            handle_x = x1 + 18;
            left = 1;
            bottom = 1;
        }
        frame = small ? handle_frame[6] : handle_frame[5];
        draw_anim(handles_anm, frame, handle_x, handle_y, 0);
    }
    if (left) {
        r->x -= 36;
        r->w += 36;
    }
    if (top) {
        r->y -= 36;
        r->h += 36;
    }
    if (right)
        r->w += 36;
    if (bottom)
        r->h += 36;
}

void refresh_screen(int update)
{
    draw_page = game_page;
    reset_clip();
    mouse_bounds(0, 0, screen_width, screen_height, 0);
    if (video_rows) {
        draw_page = 0xa000;
        mouse_bounds(0, 0, screen_width, video_rows, 0);
        draw_page = game_page;
    }
    if (update)
        refresh_mouse();
}
