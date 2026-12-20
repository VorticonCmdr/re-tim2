/* 1562:0994. Schedule redraws for parts, belts and ropes. */
#include "field.h"

#define PULLEY 7
#define BELT 8
#define ROPE 10
#define ROPE_ALT 76

extern int skip_marks;
extern Region *cleared_regions;
void mark_belt(PartPtr, int);
void mark_rope(PartPtr, int);
int rope_slack(PartPtr, Rope *, int);
void mark_rope_span(Point *, Point *, int, int);
void fill_box(int, int, int, int);

void mark_connections(PartPtr p, int flags)
{
    Rope *rope;
    Belt *belt;

    if (!p || skip_marks)
        return;
    if (p->type == PULLEY) {
        if ((rope = p->second) != 0)
            mark_rope(rope->owner, flags);
    } else if (p->type != BELT && p->type != ROPE && p->type != ROPE_ALT) {
        if (action != 0x2000 && (belt = p->buffer) != 0)
            mark_belt(belt->owner, flags);
        if ((rope = p->extra) != 0)
            mark_rope(rope->owner, flags);
        if ((rope = p->second) != 0)
            mark_rope(rope->owner, flags);
    }
}

void mark_belt(PartPtr p, int flags)
{
    Belt *belt = p->buffer;

    if (flags & 1) {
        mark_line(&belt->old[0], &belt->old[1], 1);
        mark_line(&belt->old[2], &belt->old[3], 1);
    }
    if (flags & 2) {
        mark_line(&belt->previous[0], &belt->previous[1], 2);
        mark_line(&belt->previous[2], &belt->previous[3], 2);
    }
}

/* The drag path uses the older endpoint coordinates for both passes. */
#define MARK_ENDS(points, pass) \
    for (i = 0; i < 2; i++) { \
        pos.x = (points)[i].x - 8; \
        pos.y = (points)[i].y - 8; \
        mark_area(&pos, &size, pass); \
    }

#define WALK_ROPE(points, pass) \
    a = rope->first; \
    b = a->connection.links[rope->first_slot]; \
    while (a && b) { \
        if (a->type == PULLEY) \
            start = &a->extra->points[1]; \
        else \
            start = &rope->points[0]; \
        if (b->type == PULLEY) \
            end = &b->extra->points[0]; \
        else \
            end = &rope->points[1]; \
        slack = rope_slack(a, rope, pass); \
        mark_rope_span(start, end, pass, slack); \
        a = b; \
        if (a->type != PULLEY) \
            b = 0; \
        else \
            b = b->connection.links[0]; \
    } \
    MARK_ENDS(rope->points, pass)

void mark_rope(PartPtr p, int flags)
{
    int i, slack;
    Point pos, size;
    Point *start, *end;
    PartPtr a, b;
    Rope *rope = p->extra;

    size.x = 16;
    size.y = 16;
    if (action == 0x2000) {
        a = rope->first;
        b = a->connection.links[rope->first_slot];
        if (flags & 1) {
            if (b->type == PULLEY)
                end = &b->extra->old[0];
            else
                end = &rope->old[1];
            slack = rope_slack(a, rope, 1);
            mark_rope_span(&rope->old[0], end, 1, slack);
            MARK_ENDS(rope->old, 1)
        }
        if (flags & 2) {
            if (b->type == PULLEY)
                end = &b->extra->previous[0];
            else
                end = &rope->previous[1];
            slack = rope_slack(a, rope, 2);
            mark_rope_span(&rope->previous[0], end, 2, slack);
            MARK_ENDS(rope->old, 2)
        }
        if (rope->last != b) {
            b = rope->last;
            a = b->connection.links[rope->last_slot];
            if (flags & 1) {
                if (a->type == PULLEY)
                    start = &a->extra->old[1];
                else
                    start = &rope->old[0];
                slack = rope_slack(a, rope, 1);
                mark_rope_span(start, &rope->old[1], 1, slack);
                MARK_ENDS(rope->old, 1)
            }
            if (flags & 2) {
                if (b->type == PULLEY)
                    start = &a->extra->previous[1];
                else
                    start = &rope->previous[0];
                slack = rope_slack(a, rope, 2);
                mark_rope_span(start, &rope->previous[1], 2, slack);
                MARK_ENDS(rope->old, 2)
            }
        }
    } else {
        if (flags & 1) {
            WALK_ROPE(old, 1)
        }
        if (flags & 2) {
            WALK_ROPE(previous, 2)
        }
    }
}

void mark_part_bounds(PartPtr p, int flags)
{
    Point pos, size;

    if (!flags) {
        pos = p->position;
        size = p->default_size;
        mark_area(&pos, &size, 1);
    }
    if (flags & 1) {
        pos = p->old_pos;
        size = p->old_size;
        mark_area(&pos, &size, 1);
    }
    if (flags & 2) {
        pos = p->prev_pos;
        size = p->prev_size;
        mark_area(&pos, &size, 2);
    }
    if (flags & 4) {
        pos = p->draw_pos;
        size = p->size;
        mark_area(&pos, &size, 1);
    }
}

void mark_part(PartPtr p, int flags)
{
    if (p && !skip_marks) {
        switch (p->type) {
        case BELT:
            mark_belt(p, flags);
            break;
        case ROPE: case ROPE_ALT:
            mark_rope(p, flags);
            break;
        default:
            mark_part_bounds(p, flags);
        }
    }
}

void draw_changes(void)
{
    Region *r;
    int x, y, w, h;
    Region *next, *prev;

    use_clip();
    port_enabled = 1;
    fill_color = pen_color = player_color;
    draw_page = game_page;
    prev = 0;
    for (r = regions; r; r = next) {
        next = r->next;
        if (!--r->delay) {
            x = r->left;
            y = r->top;
            w = r->right - x + 1;
            h = r->bottom - y + 1;
            fill_style = 1;
            if (x <= port_right && x + w > port_left &&
                y <= port_bottom && y + h > port_top)
                fill_box(x, y, w, h);
            if (prev)
                prev->next = next;
            else
                regions = next;
            r->next = cleared_regions;
            cleared_regions = r;
        } else
            prev = r;
    }
}
