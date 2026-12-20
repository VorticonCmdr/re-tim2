/* 1562:01CD. Clipping, field and widget drawing, and frame presentation. */
#include "sound.h"
#include "field.h"

extern int page_base, work_page, widget_group, frame_number, level_state;
void mouse_rect(int, int, int, int);
void widget_bounds(int, int, Rect far *);
void ov51_2f(int, int, int);
void turn_0240(void);
void ov65_48(void);
void draw_widgets(int);
void select_default_cursor(void);
void ov51_2a(void);
void ov54_2f(int);
void ov50_70(void);
void event_101c(int, int, int);
void event_18b0(int, int);

/* This caller supplies the far edges in the last two fields. */
void paint_clipped(Rect far *r)
{
    int left, right, top, bottom;

    if (!r) {
        full_left = clip_left;
        full_right = clip_right;
        full_top = clip_top;
        full_bottom = clip_bottom;
    } else {
        full_left = r->x;
        full_right = r->w - r->x - 1;
        full_top = r->y;
        full_bottom = r->h - r->y - 1;
    }
    left = clip_left;
    clip_left = full_left;
    right = clip_right;
    clip_right = full_right;
    top = clip_top;
    clip_top = full_top;
    bottom = clip_bottom;
    clip_bottom = full_bottom;
    use_full_clip();
    paint_field();
    full_left = full_top = 0;
    full_right = screen_width - 1;
    full_bottom = screen_height - 1;
    clip_left = left;
    clip_right = right;
    clip_top = top;
    clip_bottom = bottom;
}

void refresh_mouse(void)
{
    mouse_update(1, 1);
}

void reset_pages(void)
{
    work_page = page_base;
    draw_page = game_page;
    mouse_rect(0, 0, screen_width, screen_height);
    finish_frame(1);
}

void use_clip(void)
{
    port_left = clip_left;
    port_right = clip_right;
    port_top = clip_top;
    port_bottom = clip_bottom;
}

void use_full_clip(void)
{
    port_left = full_left;
    port_right = full_right;
    port_top = full_top;
    port_bottom = full_bottom;
}

void reset_clip(void)
{
    port_enabled = 1;
    port_top = port_left = 0;
    port_right = screen_width - 1;
    port_bottom = screen_height - 1;
}

void repaint_widgets(void)
{
    WidgetPtr w;
    reset_clip();
    paint_field();
    reset_clip();
    for (w = find_widget(-1); w; w = w->next) {
        if (w->draw) {
            if (w->group != widget_group)
                w->draw(w);
            else if (w->dirty) {
                w->dirty = 0;
                w->draw(w);
            }
        }
    }
}

void paint_field(void)
{
    pen_color = fill_color = player_color;
    port_enabled = fill_style = 1;
    fill_box(0, 0, 560, screen_height);
    draw_parts(1);
}

void present_frame(void)
{
    PartPtr saved;

    ov51_2f(0, 0, 0);
    turn_0240();
    saved = current_part;
    if (level_number > 5000)
        current_part = 0;
    if (mode != 7)
        flag_damaged_parts();
    clear_dirty_regions();
    if (mode != 7)
        draw_parts(0);
    draw_layer(0);
    frame_number++;
    if (current_part && outline_style != -1) {
        draw_outline(current_part, outline_style, 1);
        if ((current_part->type == 22 || current_part->type == 55) &&
            current_part->connection.links[1])
            draw_outline(current_part->connection.links[1], 0, 0);
    } else
        ov65_48();
    if (line_color != -1) {
        pen_color = line_color;
        draw_line(line_start.x - origin_x, line_start.y - origin_y,
                  line_end.x - origin_x, line_end.y - origin_y, 0);
        mark_line(&line_start, &line_end, 2);
    }
    if (level_number > 5000) {
        refresh_cleared_regions();
        draw_layer(1);
    }
    reset_clip();
    draw_widgets(0);
    release_cleared_regions();
    current_part = saved;
}

void draw_field(int partial)
{
    Rect bounds;
    select_default_cursor();
    reset_clip();
    if (!partial) {
        bounds.x = bounds.y = 0;
        bounds.w = screen_width;
        bounds.h = screen_height;
        redraw_rect(&bounds, 1);
    }
    ov51_2a();
    if (level_state)
        ov54_2f(0);
    ov50_70();
    if (partial && level_number > 5000)
        event_101c(0, level_number, 1);
    present_frame();
    refresh_mouse();
    event_18b0(level_number, 1);
    process_sounds();
    recycle_regions();
    turn_074c();
    cursor_mode(-3, -1);
    wait_release();
}

void update_mouse_bounds(int id)
{
    WidgetPtr w;
    Rect r, extra;

    reset_clip();
    if (!id)
        mouse_bounds(0, 0, screen_width, screen_height, 0);
    else {
        w = find_widget(id);
        if (w)
            w = find_group(find_widget(0), w->group, 0);
        if (w) {
            r.x = w->bounds.x;
            r.y = w->bounds.y;
            r.w = w->bounds.w;
            r.h = w->bounds.h;
            for (; w; w = w->sibling) {
                if (w->bounds.x < r.x) {
                    r.w += r.x - w->bounds.x;
                    r.x = w->bounds.x;
                }
                if (w->bounds.y < r.y) {
                    r.h += r.y - w->bounds.y;
                    r.y = w->bounds.y;
                }
                if (w->bounds.x + w->bounds.w > r.x + r.w)
                    r.w = w->bounds.x + w->bounds.w - r.x;
                if (w->bounds.y + w->bounds.h > r.y + r.h)
                    r.h = w->bounds.y + w->bounds.h - r.y;
                widget_bounds(w->id, 1, &extra);
                if (extra.w && extra.h) {
                    if (r.x > extra.x) {
                        r.w += r.x - extra.x;
                        r.x = extra.x;
                    }
                    if (r.y > extra.y) {
                        r.h += r.y - extra.y;
                        r.y = extra.y;
                    }
                    if (r.x + r.w < extra.x + extra.w)
                        r.w = extra.x + extra.w - r.x;
                    if (r.y + r.h < extra.y + extra.h)
                        r.h = extra.y + extra.h - r.y;
                }
            }
            mouse_bounds(r.x, r.y, r.w, r.h, 0);
        }
    }
}
