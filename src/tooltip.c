/* Overlay 51. Delayed widget descriptions on the two display pages. */
#include "iface.h"

#define TIP_ID 65123U
#define TIP_STRINGS 5001

extern Widget far tip_widget;
extern char tip_font_name[], tip_bitmap_name[], tip_string_name[];
extern char tip_page_name[], tip_last_name[];
extern int bitmap_flags, page_base, work_page;
extern TextBox tip_box, tip_sample;
extern int tip_ticks, tip_refs, tip_count, tip_skip, tip_font, tip_bitmap;
extern WidgetPtr tip_target;
extern int tip_index, tip_x[2], tip_y[2], tip_w[2], tip_h[2], tip_restore;
extern void far *tip_pixels[2];

unsigned long pixel_bytes(int, int);
void far *allocate(unsigned long, int, int);
void deallocate(void far *);
int load_bitmap(char *, int);
int free_bitmap(int);
int load_strings(unsigned);
void release_strings(unsigned);
int far_number(Text);
unsigned far_length(const char far *);
void restore_box(void far *, int, int, int, int);
void capture_box(void far *, int, int, int, int);
void draw_text_box(Box);
void ov66_20(char *);

/* TLINK assigns resident entry slots in reverse declaration order. */
void load_tooltips(void);
void release_tooltips(void);
int update_tooltip(WidgetPtr, int);
void reset_tooltip(void);
void draw_tooltip(WidgetPtr);
void show_tooltips(void);

void load_tooltips(void)
{
    unsigned long bytes;

    if (!tip_refs++) {
        bytes = pixel_bytes(99, 34);
        tip_pixels[0] = allocate(bytes, 2, 0);
        tip_pixels[1] = allocate(bytes, 2, 0);
        if (!tip_pixels[0] || !tip_pixels[1]) {
            release_tooltips();
            return;
        }
        tip_font = load_font(tip_font_name);
        tip_bitmap = load_bitmap(tip_bitmap_name, bitmap_flags);
        string_table(TIP_STRINGS, tip_string_name, 0);
        load_strings(TIP_STRINGS);
        for (tip_count = 0; get_string(TIP_STRINGS + tip_count); tip_count++)
            ;
        tip_widget.flags = ALWAYS_CALL;
        tip_widget.draw = draw_tooltip;
        tip_widget.callback = update_tooltip;
        tip_widget.next = tip_widget.prev = 0;
        tip_widget.group = 65530U;
        tip_widget.id = TIP_ID;
        add_widget(&tip_widget);
    }
    tip_restore = 0;
    tip_w[0] = tip_w[1] = 0;
}

void release_tooltips(void)
{
    if (tip_refs && !--tip_refs) {
        remove_widget(tip_widget.id, 0);
        free_bitmap(tip_bitmap);
        release_strings(TIP_STRINGS);
        if (tip_font) free_font(tip_font);
        if (tip_pixels[0]) deallocate(tip_pixels[0]);
        if (tip_pixels[1]) deallocate(tip_pixels[1]);
        tip_font = 0;
        tip_pixels[0] = tip_pixels[1] = 0;
    }
}

int update_tooltip(WidgetPtr w, int event)
{
    WidgetPtr hit;
    Text line;
    register int i, page;

    /* Only the explicit frame update passes a null widget. */
    (void)event;
    if (w || mode == 3) goto done;
    w = find_widget(TIP_ID);
    if (w) {
        if (tip_skip) {
            --tip_skip;
            return 0;
        }
        if (capture || buttons || other_buttons)
            hit = 0;
        else {
            tip_index = 0;
            for (hit = find_group(find_widget(0), level_number, 0);
                 hit; hit = hit->sibling) {
                if (!(hit->flags & DISABLED) &&
                    hit->bounds.x <= pointer_x && hit->bounds.x + hit->bounds.w > pointer_x &&
                    hit->bounds.y <= pointer_y && hit->bounds.y + hit->bounds.h > pointer_y) {
                    for (i = 0; i < tip_count; i++) {
                        if ((line = get_string(TIP_STRINGS + i)) == 0 ||
                            far_number(line) == hit->id) break;
                    }
                    if (i < tip_count && line) {
                        tip_index = i;
                        break;
                    }
                }
            }
        }
        /* Discard the old description on both pages when the target changes. */
        if (tip_target && tip_target != hit) tip_restore = 2;
        if (tip_target != hit) {
            w->dirty = 2;
            tip_target = hit;
            tip_ticks = 30;
        }
        page = page_base < game_page ? 1 : 0;
        if (tip_restore) {
            --tip_restore;
            if (tip_pixels[page] && tip_w[page])
                restore_box(tip_pixels[page], tip_x[page], tip_y[page], tip_w[page], tip_h[page]);
            tip_w[page] = 0;
        }
    }
done:
    return 0;
}

void draw_tooltip(WidgetPtr w)
{
    Bitmap far *bmp;
    Text line;
    register int page, left;

    page = page_base < game_page ? 1 : 0;
    if (tip_restore && tip_pixels[page] && tip_w[page]) {
        --tip_restore;
        restore_box(tip_pixels[page], tip_x[page], tip_y[page], tip_w[page], tip_h[page]);
        tip_w[page] = 0;
    }
    if (!tip_target) return;
    if (tip_ticks) {
        ++w->dirty;
        return;
    }
    w->bounds.x = tip_target->bounds.x + tip_target->bounds.w / 2;
    w->bounds.y = tip_target->bounds.y + tip_target->bounds.h / 2;
    line = get_string(TIP_STRINGS + tip_index);
    if (!line) return;
    /* After the seven-byte prefix, ! reverses the side and @ moves
       the anchor from the center to the edge of the target. */
    line += 7;
    left = 0;
    if (*line == '!') {
        left = 2;
        ++line;
    }
    left = w->bounds.x > screen_width / 2 ? left ^ 2 : left;
    if (*line == '@') {
        w->bounds.x += (left ? -tip_target->bounds.w : tip_target->bounds.w) / 2;
        ++line;
    }
    bmp = get_bitmap(tip_bitmap, !left);
    if (left && bmp) w->bounds.x -= bmp->width;
    w->bounds.w = bmp->width;
    w->bounds.h = bmp->height;
    if (tip_pixels[page] && !tip_w[page]) {
        tip_x[page] = w->bounds.x;
        tip_y[page] = w->bounds.y;
        tip_w[page] = w->bounds.w;
        tip_h[page] = w->bounds.h;
        work_page = draw_page;
        capture_box(tip_pixels[page], tip_x[page], tip_y[page], tip_w[page], tip_h[page]);
    }
    blit_bitmap(bmp, w->bounds.x, w->bounds.y, 0);
    tip_box.text = line;
    tip_box.limit = far_length(line) + 1;
    tip_box.x = left ? w->bounds.x + 2 : w->bounds.x + 14;
    tip_box.y = w->bounds.y + 2;
    tip_box.w = 83;
    tip_box.h = 30;
    tip_box.font = tip_font;
    tip_box.flags = 0x1302;
    tip_box.color = 5;
    tip_box.style = 3;
    draw_text_box(&tip_box);
    select_font(-1);
}

void reset_tooltip(void)
{
    tip_target = 0;
    tip_skip = 2;
    tip_w[0] = tip_w[1] = 0;
    tip_restore = 0;
}

/* Lay out all numbered descriptions in a grid, one screen at a time. */
void show_tooltips(void)
{
    Bitmap far *bmp;
    Text line;
    int i = 0;
    register int x = 20, y = 20;

    pen_color = fill_color = 3;
    fill_style = 1;
    draw_page = game_page;
    fill_box(0, 0, screen_width, screen_height);
    while ((line = get_string(TIP_STRINGS + i++)) != 0) {
        if (!far_number(line)) continue;
        line += 7;
        if (*line == '!' || *line == '@') ++line;
        if (*line == '!' || *line == '@') ++line;
        bmp = get_bitmap(tip_bitmap, 1);
        blit_bitmap(bmp, x, y, 1);
        tip_sample.text = line;
        tip_sample.limit = far_length(line) + 1;
        tip_sample.x = x + 14;
        tip_sample.y = y + 2;
        tip_sample.h = 30;
        tip_sample.w = 83;
        tip_sample.font = tip_font;
        tip_sample.flags = 0x1302;
        tip_sample.color = 5;
        tip_sample.style = 3;
        draw_text_box(&tip_sample);
        select_font(-1);
        x += bmp->width + 16;
        if (bmp->width + x + 16 > screen_width) {
            x = 20;
            y += bmp->height + 8;
            if (bmp->height + y + 8 > screen_height) {
                mouse_update(1, 1);
                ov66_20(tip_page_name);
                pen_color = fill_color = 3;
                fill_style = 1;
                draw_page = game_page;
                fill_box(0, 0, screen_width, screen_height);
                y = 20;
            }
        }
    }
    mouse_update(1, 1);
    ov66_20(tip_last_name);
}
