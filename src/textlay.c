/* 33D1:0F4D. Text layout, drawing and caret hit testing share one
   array of far pointers. Lines are terminated temporarily for callbacks. */
#include "text.h"
extern Text far line_starts[50];
extern TextBox far last_box;
extern TextLayout far last_layout;
extern char far blank[];
unsigned far_length(const char far *);
int layout_text(Box, TextLayout far *, int);
int measure_word(Box, Text, int *, int *);
int text_width(Box, Text);
int text_height(Box, Text);

#define TEXT_ORIGIN() \
    x = box->x; \
    y = box->y; \
    if (box->flags & (CENTER_X | ALIGN_CENTER)) x += (box->w - layout.width) / 2; \
    if (box->flags & CENTER_Y) y += (box->h - layout.height) / 2

#define ALIGN_LINE() \
    end = line[1]; \
    if (end) { \
        while (--end > *line && (unsigned char)*end <= ' '); \
        end++; \
        saved = *end; \
        *end = 0; \
    } \
    offset = 0; \
    if (box->flags & (ALIGN_RIGHT | ALIGN_CENTER)) { \
        offset = layout.width - text_width(box, *line); \
        if (box->flags & ALIGN_CENTER) offset /= 2; \
        else if (!(box->flags & CENTER_X)) offset += box->w - layout.width; \
    }

void draw_text_box(Box box)
{
    TextStyle far *ops;
    Text far *line;
    Text end;
    int x, remaining;
    char saved;
    TextLayout layout;
    register int offset, y;
    if (layout_text(box, &layout, 0)) {
        ops = find_style(box->style);
        TEXT_ORIGIN();
        line = layout.lines;
        remaining = layout.count;
        while (*line && remaining--) {
            ALIGN_LINE();
            ops->draw(box, *line, x + offset, y);
            y += text_height(box, *line);
            if (end) *end = saved;
            line++;
        }
    }
}

void draw_caret(Box box, Text pos, int flags)
{
    if (box && pos) find_style(box->style)->caret(box, pos, flags);
}

int layout_text(Box box, TextLayout far *out, int force)
{
    Text far *line;
    Text p, start;
    int x, y, w, h, height, base_height, space, skip, length;
    unsigned count;
    int done;

    if (!box || !box->text) return 0;
    if (!force && last_layout.box == box && *last_layout.lines == box->text &&
        last_box.style == box->style && box->font == last_box.font &&
        box->w == last_box.w && box->h == last_box.h &&
        box->flags == last_box.flags && box->color == last_box.color &&
        box->text == last_box.text && box->skip == last_box.skip) {
        if (out) *out = last_layout;
        return 1;
    }
    last_box = *box;
    last_layout.box = box;
    last_layout.width = 0;
    last_layout.height = 0;
    last_layout.count = 0;
    last_layout.lines = line_starts;
    x = y = 0;
    count = 0;
    line = line_starts;
    skip = box->skip;
    start = p = box->text;
    space = text_width(box, blank);
    height = base_height = text_height(box, blank);
    done = 0;
    while (*p && count < 50 && !done) {
        length = measure_word(box, p, &w, &h);
        if (box->h < y + height || box->h < y + h) {
            /* Keep this exit separate from the identical one after wrapping.
               BCC otherwise merges the two decrements and changes both jumps. */
            asm dec count
            break;
        }
        if ((x || y) && box->w <= x + w) {
            if (skip) {
                skip--;
                start = p;
                x = 0;
                height = base_height;
            } else {
                *line = start;
                line++;
                start = p;
                count++;
                x = 0;
                y += height;
                height = base_height;
                if (!(box->flags & MULTILINE) || box->h < y + height || box->h < y + h) {
                    count--;
                    break;
                }
            }
        }
        if (height < h) height = h;
        p += length;
        x += w;
        if (last_layout.width < x) last_layout.width = x;
        while (*p && (unsigned char)*p <= ' ' && box->h >= y + height) {
            if (*p == '\n') {
                if (skip) {
                    skip--;
                    start = p + 1;
                    x = 0;
                    height = base_height;
                } else {
                    *line = start;
                    line++;
                    start = p + 1;
                    count++;
                    x = 0;
                    y += height;
                    height = base_height;
                    if (!(box->flags & MULTILINE)) {
                        count--;
                        done = 1;
                        break;
                    }
                }
            } else if (*p == ' ') x += space;
            p++;
        }
    }
    if (!*p && box->text < p && p[-1] != '\n') y += height;
    *line = start;
    line++;
    *line = 0;
    count++;
    last_layout.count = count;
    last_layout.height = y ? y : base_height;
    if (out) *out = last_layout;
    return 1;
}

int measure_word(Box box, Text word, int *width, int *height)
{
    Text p;
    TextStyle far *ops;
    char saved;
    int length;
    if (!box || !word || !box->text) return 0;
    ops = find_style(box->style);
    p = word;
    for (length = 0; (unsigned char)*p > ' '; length++) p++;
    saved = *p;
    *p = 0;
    if (width) *width = ops->width(box, word);
    if (height) *height = ops->height(box, word);
    *p = saved;
    return length;
}

int text_width(Box box, Text text)
{
    if (!box || !text) return 0;
    return find_style(box->style)->width(box, text);
}

int text_height(Box box, Text text)
{
    if (!box || !text) return 0;
    return find_style(box->style)->height(box, text);
}

int caret_bounds(Box box, Text pos, TextRect far *rect)
{
    TextStyle far *ops;
    Text far *line;
    Text end;
    int x, height, width, space;
    unsigned char saved;
    int result = 0;
    TextLayout layout;
    register int offset, y;

    if (!box || !pos || !box->text) return result;
    if (box->text > pos || box->text + far_length(box->text) < pos) return result;
    if (layout_text(box, &layout, 0)) {
        ops = find_style(box->style);
        x = box->x;
        y = box->y;
        result = 1;
        if (box->flags & (CENTER_X | ALIGN_CENTER)) x += (box->w - layout.width) / 2;
        if (box->flags & CENTER_Y) y += (box->h - layout.height) / 2;
        line = layout.lines;
        end = line[1];
        while (end && *end && (pos > end || (pos == end && *pos))) {
            saved = *end;
            *end = 0;
            y += text_height(box, *line);
            *end = saved;
            line++;
            end = line[1];
        }
        ALIGN_LINE();
        if (end) *end = saved;
        saved = *pos;
        *pos = 0;
        offset += ops->width(box, *line);
        height = ops->height(box, *line);
        *pos = saved;
        width = layout.width;
        if (!(box->flags & MULTILINE) && saved == ' ') {
            end = pos;
            space = ops->char_width(box, *pos);
            while (*end == ' ') {
                width += space;
                if (end-- == *line) break;
            }
            if (box->w < width) width = box->w;
        }
        if (offset >= width && saved >= ' ') {
            offset = 0;
            y += height;
            result = 2;
        }
        if (!*pos && pos[-1] == '\n') {
            y += height;
            offset = 0;
            result = 2;
            if (box->flags & ALIGN_CENTER) offset = layout.width / 2;
            else if (box->flags & ALIGN_RIGHT) {
                offset = layout.width;
                if (!(box->flags & CENTER_X)) offset += box->w - layout.width;
            }
        } else if (!*pos && (unsigned char)pos[-1] <= ' ' &&
                   x + offset + ops->char_width(box, ' ') >= box->x + box->w) {
            y += height;
            offset = 0;
            result = 2;
        }
        if (rect) {
            rect->x = x + offset;
            rect->y = y;
            rect->w = ops->char_width(box, *pos);
            rect->h = ops->char_height(box, *pos);
        }
    }
    return result;
}

Text text_at_point(Box box, int px, int py)
{
    Text far *line;
    Text end;
    int x, width;
    char saved;
    TextLayout layout;
    register int y, offset;
    if (!box || !box->text) return 0;
    if (!layout_text(box, &layout, 0)) return 0;
    TEXT_ORIGIN();
    line = layout.lines;
    end = line[1];
    while (end && *end) {
        saved = *end;
        *end = 0;
        y += text_height(box, *line);
        *end = saved;
        if (y > py) break;
        line++;
        end = line[1];
    }
    ALIGN_LINE();
    if (end) *end = saved;
    if (x + offset > px || !**line) return *line;
    end = *line + 1;
    while (*end++) {
        saved = *end;
        *end = 0;
        width = text_width(box, *line);
        *end = saved;
        if (x + offset + width > px || (line[1] && line[1] <= end)) break;
    }
    return end - 1;
}

int full_line_count(Box box)
{
    int height, count, flags;
    TextLayout layout;
    if (!box || !box->text) return 0;
    flags = box->flags;
    box->flags |= MULTILINE;
    height = box->h;
    box->h = 0x7fff;
    layout_text(box, &layout, 1);
    count = layout.count;
    box->h = height;
    box->flags = flags;
    layout_text(box, 0, 1);
    return count;
}
