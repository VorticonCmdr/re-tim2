/* 1A31:1233. Cursor selection and part edit handles. */
#include "sim.h"

extern int edit_cursor, saved_cursor, skip_marks;
extern unsigned handle_mask;

void select_default_cursor(void)
{
    if (edit_cursor != 1)
        saved_cursor = edit_cursor;
    cursor_mode(1, -1);
}

void show_wait_cursor(void)
{
    if (edit_cursor != 1)
        saved_cursor = edit_cursor;
    cursor_mode(42, -1);
}

void restore_cursor(void)
{
    cursor_mode(saved_cursor, -1);
}

void set_edit_cursor(int id)
{
    if (id != edit_cursor)
        edit_cursor = id;
    cursor_mode(id, 4200);
}

/* Probe orientations with redraws suspended, restoring the part afterwards. */
int part_handles(PartPtr p)
{
    int mask = 0;
    int frame, flags, done;

    if ((mode == 1 || mode == 6) && !(p->flags3 & 0x1000)) {
        if (p->flags3 & 0x40) mask |= 0x400;
        else mask |= 0x10;
    }
    if (!(p->flags3 & 0x1000) && !(render_flags & 0x10))
        mask |= 0x20;
    if (p->flags3 & 0x1000)
        mask |= 0x3000;
    if (p->flags3 & 0x40)
        return mask;
    mask |= 0x140;
    if (p->type == 8 || p->type == 10 || p->type == 76)
        return mask;
    if (p->flags2 & 0x80) mask |= 1;
    if (p->flags2 & 0x100) mask |= 2;
    if ((p->flags & 0x400) && (p->flags & 0x200)) {
        if (tool == 9)
            mask |= 12;
        else {
            frame = p->frame;
            flags = p->flags2;
            skip_marks = 1;
            done = 0;
            do {
                part_types[p->type]->flip(p, 15);
                p->saved_flags2 = p->flags2;
                if (p->frame == frame && p->flags2 == flags)
                    done = 1;
                else if (!overlaps_part(p) && (!p->buffer || belt_active(p->buffer))) {
                    mask |= 12;
                    done = 1;
                }
            } while (!done);
            p->frame = frame;
            p->saved_flags2 = p->flags2 = flags;
            part_types[p->type]->flip(p, 0);
            skip_marks = 0;
        }
    } else {
        if (p->flags & 0x400) {
            if (tool == 9)
                mask |= 4;
            else {
                skip_marks = 1;
                part_types[p->type]->flip(p, 1);
                p->saved_flags2 = p->flags2;
                if (!overlaps_part(p) && (!p->buffer || belt_active(p->buffer)))
                    mask |= 4;
                part_types[p->type]->flip(p, 1);
                p->saved_flags2 = p->flags2;
                skip_marks = 0;
            }
        }
        if (p->flags & 0x200) {
            if (tool == 9)
                mask |= 8;
            else {
                skip_marks = 1;
                part_types[p->type]->flip(p, 2);
                p->saved_flags2 = p->flags2;
                if (!overlaps_part(p) && (!p->buffer || belt_active(p->buffer)))
                    mask |= 8;
                part_types[p->type]->flip(p, 2);
                p->saved_flags2 = p->flags2;
                skip_marks = 0;
            }
        }
    }
    if (p->flags3 & 0x400) {
        if (mask & 1) mask |= 0x800;
        else mask |= 0x80;
    }
    if ((mode == 1 || mode == 6) && (p->flags3 & 0x8000))
        mask |= 0x200;
    return mask;
}

void part_bounds(PartPtr p, Rect far *r)
{
    PartPtr end;
    Rope *rope;
    int i;

    if (p && r) {
        r->x = p->position.x - origin_x;
        r->y = p->position.y - origin_y;
        r->w = p->extent.x;
        r->h = p->extent.y;
        switch (p->type) {
        case 8:
            if (p->buffer->last) {
                end = p->buffer->last;
                r->x = end->draw_pos.x + end->hub.x - end->radius;
                r->y = end->draw_pos.y + end->hub.y - end->radius;
                r->w = end->radius * 2 + 1;
                r->h = end->radius * 2 + 1;
            }
            break;
        case 10: case 76:
            rope = p->ropes[0];
            if (rope && rope->last) {
                end = rope->last;
                i = rope->last_slot;
                r->x = end->draw_pos.x + end->anchor[i].x - 8;
                r->y = end->draw_pos.y + end->anchor[i].y - 7;
                r->w = 16;
                r->h = 14;
            }
            break;
        }
    }
}

int hit_handle(PartPtr p)
{
    int x1, xm, x2, y1, ym, y2;
    int left, right, top, bottom;
    Rect box;

    handle_mask = part_handles(p);
    part_bounds(p, &box);
    left = box.x - origin_x;
    right = left + box.w;
    top = box.y - origin_y;
    bottom = top + box.h;
    x1 = box.x - origin_x;
    xm = x1 + box.w / 2;
    x2 = x1 + box.w;
    y1 = box.y - origin_y;
    ym = y1 + box.h / 2;
    y2 = y1 + box.h;
    if ((handle_mask & 0x410) && pointer_x > handle_x && pointer_x < handle_x + 36 &&
        pointer_y >= handle_y && pointer_y < handle_y + 36) {
        if (p->flags3 & 0x40) set_edit_cursor(29);
        else set_edit_cursor(10);
        return 11;
    }
    if ((handle_mask & 0x40) && pointer_x >= x1 - 36 && pointer_x < x1 &&
        pointer_y >= y1 - 36 && pointer_y < y1) {
        set_edit_cursor(7);
        return 8;
    }
    if ((handle_mask & 0x1000) && pointer_x >= x2 && pointer_x < x2 + 36 &&
        pointer_y >= y1 - 36 && pointer_y < y1) {
        set_edit_cursor(44);
        return 16;
    }
    if ((handle_mask & 0x2000) && pointer_x >= x2 && pointer_x < x2 + 36 &&
        pointer_y >= y2 && pointer_y < y2 + 36) {
        set_edit_cursor(45);
        return 17;
    }
    if (handle_mask & 1) {
        if (pointer_x >= x1 - 36 && pointer_x < x1 &&
            pointer_y >= ym - 9 && pointer_y < ym + 9) {
            set_edit_cursor(9);
            return 3;
        }
        if (pointer_x > x2 && pointer_x < x2 + 36 &&
            pointer_y >= ym - 9 && pointer_y < ym + 9) {
            set_edit_cursor(9);
            return 4;
        }
    }
    if (handle_mask & 2) {
        if (pointer_y >= y1 - 36 && pointer_y < y1 &&
            pointer_x >= xm - 9 && pointer_x < xm + 9) {
            set_edit_cursor(9);
            return 5;
        }
        if (pointer_y > y2 && pointer_y < y2 + 36 &&
            pointer_x >= xm - 9 && pointer_x < xm + 9) {
            set_edit_cursor(9);
            return 6;
        }
    }
    if ((handle_mask & 12) && pointer_x >= x1 - 36 && pointer_x < x1 &&
        pointer_y > y2 && pointer_y < y2 + 36) {
        set_edit_cursor(8);
        if ((p->flags & 0x600) == 0x400) return 1;
        if ((p->flags & 0x600) == 0x200) return 2;
        return 15;
    }
    if ((handle_mask & 0x20) && pointer_x > x2 && pointer_x < x2 + 41 &&
        pointer_y > y2 && pointer_y < y2 + 41) {
        set_edit_cursor(12);
        return 12;
    }
    if ((handle_mask & 0x200) && pointer_y >= y1 - 36 && pointer_y < y1 &&
        pointer_x >= xm - 18 && pointer_x < xm + 18) {
        set_edit_cursor(28);
        return 14;
    }
    if ((handle_mask & 0x80) && pointer_x > x2 && pointer_x < x2 + 36 &&
        pointer_y >= ym - 18 && pointer_y < ym + 18) {
        set_edit_cursor(11);
        return 13;
    }
    if ((handle_mask & 0x800) && pointer_x >= x1 - 36 && pointer_x < x1 &&
        pointer_y > y2 && pointer_y < y2 + 36) {
        set_edit_cursor(11);
        return 13;
    }
    if ((handle_mask & 0x100) && pointer_x >= left && pointer_x < right &&
        pointer_y >= top && pointer_y < bottom) {
        if (!picked_part || picked_part == p ||
            (!(p->flags3 & 0x1000) && contains_center(0, p)) ||
            p->type == 10 || p->type == 76 || p->type == 8) {
            switch (p->type) {
            case 10: set_edit_cursor(6); break;
            case 76: set_edit_cursor(38); break;
            case 8: set_edit_cursor(5); break;
            default: set_edit_cursor(4);
            }
            return 7;
        }
    }
    return 10;
}

int belt_in_range(PartPtr a, PartPtr b)
{
    int dx, dy;
    dx = a->position.x + a->hub.x - (b->position.x + b->hub.x);
    dy = a->position.y + a->hub.y - (b->position.y + b->hub.y);
    return (long)dx * dx + (long)dy * dy < 140L * 140;
}

int belt_active(Belt *belt)
{
    PartPtr first, last;
    if ((first = belt->first) == 0) {
        pick_filter = 2;
        first = pick_part(0);
        pick_filter = 0;
        if (first && !(first->flags2 & 2) && (first->flags2 & 1))
            return 1;
        return 0;
    }
    if ((last = belt->last) == 0) {
        pick_filter = 2;
        last = pick_part(0);
        pick_filter = 0;
        if (!last || (last->flags2 & 2) || !(last->flags2 & 1))
            return 0;
    }
    return belt_in_range(first, last);
}
