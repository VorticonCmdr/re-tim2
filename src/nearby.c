/* 1562:4A70. Clipped junction drawing and neighborhood queries. */
#include "field.h"

PartPtr first_candidate(unsigned);
PartPtr next_candidate(PartPtr, unsigned);

void draw_joint(int anim, int frame, int x, int y, int flip)
{
    Region *r;
    int left, top, right, bottom;
    Rect box;

    anim_bounds(anim, frame, &box);
    box.x += x;
    box.y += y;
    for (r = cleared_regions; r; r = r->next) {
        left = r->left;
        top = r->top;
        right = r->right;
        bottom = r->bottom;
        if (box.x >= left && box.x + box.w <= right &&
            box.y >= top && box.y + box.h <= bottom) {
            use_clip();
            draw_anim(anim, frame, x, y, flip);
            return;
        }
        if (box.x <= right && box.x + box.w >= left &&
            box.y <= bottom && box.y + box.h >= top &&
            right > left && bottom >= top) {
            port_enabled = 1;
            port_left = left;
            port_right = right;
            port_top = top;
            port_bottom = bottom;
            draw_anim(anim, frame, x, y, flip);
        }
    }
    use_clip();
}

void collect_neighbors(PartPtr p, unsigned mask, int left, int right, int top, int bottom)
{
    int x1, x2, y1, y2;
    PartPtr q;
    p->effect_next = 0;
    left += p->draw_pos.x;
    right += p->draw_pos.x;
    top += p->draw_pos.y;
    bottom += p->draw_pos.y;
    for (q = first_candidate(mask); q; q = next_candidate(q, mask & 0x1000)) {
        if (p != q && !(q->flags2 & 0x2000) && !(q->flags3 & 0x4000) &&
            (q->flags3 & 0x2000)) {
            x1 = q->draw_pos.x;
            x2 = x1 + q->size.x;
            y1 = q->draw_pos.y;
            y2 = y1 + q->size.y;
            if (x1 < right && x2 > left && y1 < bottom && y2 > top) {
                q->effect_next = p->effect_next;
                p->effect_next = q;
            }
        }
    }
}
