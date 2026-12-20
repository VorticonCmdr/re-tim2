/* 33D1:1F37. Default text and caret drawing and measurement callbacks. */
#include "text.h"
extern unsigned char text_color, text_mode, fill_style;
extern signed char pen_color;
extern int work_page, draw_page;
void draw_text(Text, int, int);
int get_pixel(int, int);
void video_line(int, int, int, int);
void fill_box(int, int, int, int);
int measure_char(int, int *, int *);
int measure_text(Text);

void default_text_draw(Box box, Text text, int x, int y)
{
    select_font(box->font);
    text_color = box->color;
    text_mode = 1;
    draw_text(text, x, y);
}

void default_caret(Box box, Text pos, int flags)
{
    TextRect r;
    int page;
    register int x;
    if (caret_bounds(box, pos, &r)) {
        if (!(flags & 2)) pen_color = box->color;
        else {
            page = work_page;
            work_page = draw_page;
            x = r.x;
            while ((pen_color = get_pixel(x++, r.y)) == box->color) ;
            work_page = page;
        }
        if (!(flags & 1)) {
            video_line(r.x - 1, r.y, r.x - 1, r.y + r.h - 1);
            video_line(r.x - 2, r.y - 1, r.x, r.y - 1);
            video_line(r.x - 2, r.y + r.h - 1, r.x, r.y + r.h - 1);
        } else {
            fill_style = 0;
            fill_box(r.x - 1, r.y - 1, r.w + 1, r.h + 1);
        }
    }
}

int default_char_width(Box box, unsigned char ch)
{
    int w;
    select_font(box->font);
    if (measure_char(ch, &w, 0)) return w;
    return 0;
}

int default_char_height(Box box, unsigned char ch)
{
    int h;
    select_font(box->font);
    if (measure_char(ch, 0, &h)) return h;
    return font_height(0);
}

int default_width(Box box, Text text)
{
    int width;
    if (!text) return 0;
    select_font(box->font);
    width = measure_text(text);
    return width;
}

int default_height(Box box, Text text)
{
    if (!text) return 0;
    return font_height(box->font);
}
