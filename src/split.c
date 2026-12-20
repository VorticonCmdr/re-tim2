/* 30FC:1E72. Lay out the visible page, back buffer and lower display
   in 64K of VGA memory. Each 640-pixel row occupies five paragraphs. */
#include "mstate.h"
extern unsigned third_page;
void set_split_line(int);
void set_display_end(int);

int split_screen(int rows)
{
    int lower, height, size, remainder, colors, base;
    switch (video_mode) {
    case 8:  height = 200; colors = 256; break;
    case 13: height = 480; colors = 16; break;
    case 14: height = 400; colors = 16; break;
    case 15: height = 400; colors = 256; break;
    case 16: height = 240; colors = 256; break;
    default: return 0;
    }
    if (rows < 0 || rows > 409) return 0;
    if (!rows) rows = height;
    if (rows > height) return 0;
    size = rows * 5;
    remainder = size % 16;
    if (remainder) size += 16 - remainder;
    if (rows == height) {
        set_split_line(colors == 256 ? rows * 2 : rows - 1);
        set_display_end(colors == 256 ? rows * 2 : rows - 1);
        page_base = 0xa000;
        game_page = size > 0x800 ? page_base : page_base + size;
        split_rows = 0;
        screen_height = rows;
        if (port_bottom >= screen_height) port_bottom = screen_height - 1;
        present_page(0);
        present_page(1);
        return 0;
    }
    if (size * 2 > 0x1000) return 0;
    base = 0x1000 - size * 2;
    base -= base % 16;
    lower = base / 5;
    if (rows + lower > height) {
        lower = height - rows;
        base = lower * 5;
        if (base % 16) base += 16 - base % 16;
    }
    if (lower < 0 || base < 0) return 0;
    set_split_line(colors == 256 ? rows * 2 : rows - 1);
    set_display_end((colors == 256 ? (rows + lower) * 2 : rows + lower) - 1);
    split_rows = lower;
    page_base = base + 0xa000;
    game_page = page_base + size;
    third_page = game_page + size;
    if (third_page + size >= 0xb000) third_page = 0;
    screen_height = rows;
    if (port_bottom >= screen_height) port_bottom = screen_height - 1;
    present_page(0);
    present_page(1);
    return lower;
}
