/* 1562:212A. Build nine drawing lists. A part can appear in two layers. */
#include "field.h"

extern PartPtr render_lists[9];
void queue_part(PartPtr);
void queue_selection(void);
void render_layers(void);
void part_bounds(PartPtr, Rect far *);
void video_line(int, int, int, int);
void draw_border(Rect far *, int);
int part_handles(PartPtr);
void draw_handles(int, Rect far *);
PartPtr front_part(PartPtr, PartPtr);
void draw_clipped(PartPtr, int);
void draw_part(PartPtr, int);

void draw_parts(int all)
{
    int i;
    PartPtr p;
    int count;

    if (current_part)
        current_part->flags3 &= ~0x20;
    /* The head variables act as sentinels. Part.next is at offset zero. */
    for (i = 0; i < 2; i++) {
        p = (PartPtr)(i ? &head_a : &head_b);
        while ((p = p->next) != 0) {
            if (all || p->redraw) {
                queue_part(p);
                if (all)
                    p->redraw = 0;
                else {
                    count = p->redraw;
                    p->redraw = ((count & 0x7f) - 1) | (count & 0x80);
                }
            }
        }
    }
    if (current_part && !(current_part->flags3 & 0x20))
        queue_selection();
    render_layers();
}

void draw_outline(PartPtr p, int style, int handles)
{
    Rect r;
    int mask;
    part_bounds(p, &r);
    if (style == 2) {
        use_clip();
        pen_color = 0;
        video_line(r.x, r.y + 1, r.x + r.w - 1, r.y + r.h - 1);
        video_line(r.x, r.y + r.h - 1, r.x + r.w - 1, r.y + 1);
        pen_color = 12;
        video_line(r.x, r.y, r.x + r.w - 1, r.y + r.h - 2);
        video_line(r.x, r.y + r.h - 2, r.x + r.w - 1, r.y);
    }
    draw_border(&r, style);
    if (handles && tool != 9 && !(tool & 0x8000)) {
        mask = part_handles(p);
        draw_handles(mask, &r);
    }
    if (p->flags3 & 0x2000)
        mark_selected_joints(p);
    redraw_rect(&r, 2);
}

void clear_layers(void)
{
    int i;
    for (i = 8; i >= 0; i--)
        render_lists[i] = 0;
}

void queue_selection(void)
{
    unsigned char layer;
    PartPtr p, q, prev;
    int type, i, slot;

    p = current_part;
    p->flags3 |= 0x20;
    type = p->type;
    for (i = 0; i < 2; i++) {
        if ((layer = part_types[type]->layers[i]) != 255) {
            prev = 0;
            q = render_lists[layer];
            while (q && ((q->flags3 & 0x1000) || front_part(p, q) == p)) {
                prev = q;
                slot = q->layer != layer;
                q = q->in_layer[slot];
            }
            if (prev)
                prev->in_layer[slot] = p;
            else
                render_lists[layer] = p;
            p->in_layer[i] = q;
            if (!i)
                p->layer = layer;
        }
    }
}

void queue_part(PartPtr p)
{
    unsigned char layer;
    int type, i;

    if ((p->flags2 & 0x2000) || (p->flags3 & 0x4000))
        return;
    p->flags3 |= 0x20;
    type = p->type;
    for (i = 0; i < 2; i++) {
        if ((layer = part_types[type]->layers[i]) != 255) {
            p->in_layer[i] = render_lists[layer];
            render_lists[layer] = p;
            if (!i)
                p->layer = layer;
        }
    }
}

void render_layers(void)
{
    unsigned char i, layer;
    PartPtr p, first, last;

    first = 0;
    last = 0;
    draw_page = game_page;
    port_enabled = 1;
    use_clip();
    for (i = 9; i > 0; i--) {
        layer = i - 1;
        p = render_lists[layer];
        while (p) {
            p->flags3 &= ~0x20;
            if (p->redraw & 0x80)
                draw_clipped(p, layer);
            else
                draw_part(p, layer);
            if (p->flags3 & 0x2000) {
                if (!first)
                    first = p;
                else
                    last->effect_next = p;
                last = p;
                last->effect_next = 0;
            }
            if (p->layer == layer)
                p = p->in_layer[0];
            else
                p = p->in_layer[1];
        }
        while (first) {
            draw_joints(first);
            first = first->effect_next;
        }
        first = last = 0;
    }
    clear_layers();
}
