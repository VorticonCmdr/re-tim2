/* 1562:1131. Find parts that intersect regions due for redraw. */
#include "field.h"

extern int regions_changed;
int belt_active(Belt *);
int in_playfield(void);
int part_377d(PartPtr, Region *);
void flag_part(PartPtr, int);
void check_rope(PartPtr);

void draw_selection(void)
{
    Region *r;
    Belt *belt;
    PartPtr p;
    int second, first, left, top, right, bottom, list;

    regions_changed = 0;
    for (list = 0; list < 2; list++) {
        p = (PartPtr)(list ? &head_b : &head_a);
        while ((p = p->next) != 0) {
            if (regions_changed) {
                regions_changed = 0;
                list = 0;
                p = (PartPtr)&head_a;
                continue;
            }
            if (p->redraw == 0x80)
                p->redraw = 0;
            if (p->flags3 & 0x2000) {
                first = p->span_a[0];
                second = p->span_b[0];
            } else
                second = first = 0;
            if (!p->redraw && !(p->flags2 & 0x2000) && !(p->flags3 & 0x4000)) {
                if (p->type == ROPE || p->type == ROPE_ALT) {
                    check_rope(p);
                    continue;
                }
                if (p->type == 49)
                    continue;
                if (p->type == BELT) {
                    belt = p->buffer;
                    if (!belt || !belt_active(belt))
                        continue;
                    if (tool == 9 && (belt->first == current_part ||
                        belt->last == current_part) && !in_playfield())
                        continue;
                    if (belt->ends[0].x < belt->ends[1].x) {
                        right = left = belt->ends[0].x - origin_x;
                        right += belt->ends[3].x - belt->ends[0].x;
                    } else {
                        right = left = belt->ends[1].x - origin_x;
                        right += belt->ends[2].x - belt->ends[1].x;
                    }
                    if (belt->ends[0].y < belt->ends[1].y) {
                        bottom = top = belt->ends[0].y - origin_y;
                        bottom += belt->ends[3].y - belt->ends[0].y;
                    } else {
                        bottom = top = belt->ends[1].y - origin_y;
                        bottom += belt->ends[2].y - belt->ends[1].y;
                    }
                } else {
                    left = p->draw_pos.x - origin_x;
                    top = p->draw_pos.y - origin_y;
                    right = left + p->size.x;
                    bottom = top + p->size.y;
                }
                for (r = regions; r; r = r->next) {
                    if (r->delay == 1 &&
                        ((r->left < right && r->right >= left &&
                          r->top < bottom && r->bottom >= top) ||
                         ((second || first) && part_377d(p, r)))) {
                        flag_part(p, 0x81);
                        break;
                    }
                }
            }
        }
    }
}

void check_rope(PartPtr p)
{
    Region *r;
    int bottom;
    int x1, y1, x2, y2, left, top, right, dx, dy, slack, i, j;
    PartPtr a, b, first, last;
    Rope *rope;

    rope = p->extra;
    a = first = rope->first;
    last = rope->last;
    i = rope->first_slot;
    j = 0;
    b = a->connection.links[i];
    slack = rope_slack(a, rope, 3);
    while (a && b) {
        if (a != first) {
            i = 1;
            slack = 0;
        }
        x1 = a->draw_pos.x + a->anchor[i].x;
        y1 = a->draw_pos.y + a->anchor[i].y;
        if (b == last) {
            j = rope->last_slot;
            slack = rope_slack(a, rope, 3);
        }
        x2 = b->draw_pos.x + b->anchor[j].x;
        y2 = b->draw_pos.y + b->anchor[j].y;
        if (x1 < x2) {
            left = x1 - origin_x;
            right = x2 - origin_x;
        } else {
            left = x2 - origin_x;
            right = x1 - origin_x;
        }
        if (y1 < y2) {
            top = y1 - origin_y;
            bottom = y2 - origin_y;
        } else {
            top = y2 - origin_y;
            bottom = y1 - origin_y;
        }
        if (slack > 0)
            bottom += slack >> 1;
        dx = right - left < bottom - top;
        dy = !dx;
        left -= dx;
        right += dx;
        top -= dy;
        bottom += dy;
        for (r = regions; r; r = r->next)
            if (r->delay == 1 && r->left <= right && r->right >= left &&
                r->top <= bottom && r->bottom >= top) {
                flag_part(p, 0x81);
                b = last;
                break;
            }
        if (b == last)
            a = b = 0;
        else {
            a = b;
            b = b->connection.links[0];
        }
    }
}

void mark_overlaps(void)
{
    int check, list;
    PartPtr a, b;

    for (list = 0; list < 2; list++) {
        a = (PartPtr)(list ? &head_a : &head_b);
        while ((a = a->next) != 0) {
            switch (a->type) {
            case 11: case 17: case 57: case 71:
            case 88: case 97: case 98: case 108:
                check = 1;
                break;
            default:
                check = 0;
            }
            b = (PartPtr)&head_b;
            while (check && (b = b->next) != 0) {
                if (!(b->flags2 & 0x2000) && !(b->flags3 & 0x4000) &&
                    b->draw_pos.x + b->size.x > a->draw_pos.x &&
                    a->draw_pos.x + a->size.x > b->draw_pos.x &&
                    b->draw_pos.y + b->size.y > a->draw_pos.y &&
                    a->draw_pos.y + a->size.y > b->draw_pos.y)
                    mark_part(b, 4);
            }
        }
    }
}
