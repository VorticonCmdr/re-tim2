/* 1A31:2F17. Copy an inventory part, then calculate its drawing geometry. */
#include "sim.h"
#include "gameheap.h"

PartPtr take_part(void);
void size_part(PartPtr);

PartPtr copy_part(PartPtr src)
{
    int i, failed = 0;
    PartPtr p;
    Vertex *dst, *from;
    int *data, *old;
    Point *points;

    p = take_part();
    if (!p) {
        failed = 1;
        goto done;
    }
    p->type = src->type;
    p->flags = src->flags;
    p->flags2 = src->flags2;
    p->flags3 = src->flags3;
    p->frame = src->frame;
    p->prev_frame = src->prev_frame;
    p->old_frame = src->old_frame;
    p->state = src->state;
    p->extent = src->extent;
    p->size = src->size;
    p->default_size = src->default_size;
    if (p->type == 8) {
        p->buffer = game_calloc(1, sizeof(Belt));
        if (!p->buffer) {
            failed = 1;
            goto done;
        }
        p->buffer->owner = p;
    }
    p->hub = src->hub;
    p->radius = src->radius;
    if (p->type == 10 || p->type == 7 || p->type == 76) {
        p->ropes[0] = game_calloc(1, sizeof(Rope));
        if (!p->ropes[0]) {
            failed = 1;
            goto done;
        }
        p->ropes[0]->owner = p;
    }
    if (p->type == 87) {
        data = game_calloc(1, 4 * sizeof(int));
        p->connection.links[0] = p->connection.paths.saved[0] = (PartPtr)data;
        if (!p->connection.links[0]) {
            failed = 1;
            goto done;
        }
        old = src->connection.aux;
        data[0] = old[0];
        data[1] = old[1];
        data[2] = old[2];
        data[3] = old[3];
    }
    if (p->type == 91 || p->type == 92 || p->type == 93 || p->type == 95) {
        points = game_calloc(16, sizeof(Point));
        p->connection.links[0] = p->connection.paths.saved[0] = (PartPtr)points;
        if (!p->connection.links[0]) {
            failed = 1;
            goto done;
        }
    }
    p->anchor[0] = src->anchor[0];
    p->anchor[1] = src->anchor[1];
    p->storage = src->storage;
    if ((p->vertex_count = part_types[src->type]->vertex_count) != 0 &&
            !part_types[src->type]->shared_storage) {
        from = src->storage;
        dst = p->storage = game_calloc(p->vertex_count, sizeof(Vertex));
        if (!dst) {
            failed = 1;
            goto done;
        }
        for (i = 0; i < p->vertex_count; i++, dst++, from++) {
            *dst = *from;
        }
    }
    p->saved_frame = src->saved_frame;
    p->saved_state = src->saved_state;
    p->saved_flags2 = src->saved_flags2;
    part_types[p->type]->reset(p);
done:
    if (failed && p) {
        release_part(p);
        p = 0;
    }
    return p;
}

PartPtr first_candidate(unsigned mask)
{
    if (head_a && (mask & 0x2000)) return head_a;
    if (head_b && (mask & 0x1000)) return head_b;
    if (head_c && (mask & 0x800)) return head_c;
    return 0;
}

PartPtr next_candidate(PartPtr p, unsigned mask)
{
    if (p->next) return p->next;
    if (p->flags & 0x2000) return first_candidate(mask);
    if ((p->flags & 0x1000) && (mask & 0x800)) return head_c;
    return 0;
}

void finish_part(PartPtr p)
{
    unsigned flags;
    int type, anim;
    Rect r;
    type = p->type;
    anim = part_anims[type];
    p->draw_pos.x = p->position.x;
    p->draw_pos.y = p->position.y;
    flags = p->flags2;
    size_part(p);
    if (anim) {
        anim_bounds(anim, p->frame, &r);
        if (flags & 0x10)
            p->draw_pos.x += p->extent.x - r.x - p->size.x;
        else
            p->draw_pos.x += r.x;
        if (flags & 0x20)
            p->draw_pos.y += p->extent.y - r.y - p->size.y;
        else
            p->draw_pos.y += r.y;
    }
}

void size_part(PartPtr p)
{
    int anim;
    Rect r;

    /* BCC 4.00 selects BX for a single switch containing jump tables.
       Keep the comparison tree in AX. Each JG shares the flags of the
       preceding equality test, even when BCC expands a long branch. */
    _AX = p->type;
    if (_AX == 85) goto fixed_size;
    asm jle below85
    asm jmp above85
below85:
    if (_AX == 56) goto fixed_size;
    asm jg above56
    if (_AX == 7) goto animated;
    asm jg above7
    switch (--_AX) {     /* Types 1 through 5 */
    case 0: case 1: case 4: goto fixed_size;
    case 3: goto animated;
    default: goto normal;
    }
above7:
    if (_AX == 46) goto fixed_size;
    asm jg above46
    switch (_AX) {
    case 8: case 10: goto empty;
    default: goto normal;
    }
above46:
    switch (_AX) {
    case 48: goto fixed_size;
    default: goto normal;
    }
above56:
    if (_AX == 76) goto empty;
    asm jg above76
    if (_AX == 60) goto fixed_size;
    asm jg above60
    switch (_AX) {
    case 57: case 58: goto animated;
    default: goto normal;
    }
above60:
    switch (_AX) {
    case 71: goto animated;
    default: goto normal;
    }
above76:
    switch (_AX) {
    case 82: case 83: case 84: goto fixed_size;
    default: goto normal;
    }
above85:
    if (_AX == 123) goto fixed_size;
    asm jg above123
    if (_AX == 101) goto fixed_size;
    asm jg above101
    switch (_AX -= 88) { /* Types 88 through 100 */
    case 0: goto animated;
    case 9: case 11: case 12: goto fixed_size;
    default: goto normal;
    }
above101:
    if (_AX == 121) goto fixed_size;
    asm jg above121
    switch (_AX) {
    case 102: case 118: goto fixed_size;
    default: goto normal;
    }
above121:
    switch (_AX) {
    case 122: goto fixed_size;
    default: goto normal;
    }
above123:
    if (_AX == 203) goto fixed_size;
    asm jg above203
    switch (_AX -= 124) { /* Types 124 through 127 */
    case 0: case 1: case 2: case 3: goto fixed_size;
    default: goto normal;
    }
above203:
    switch (_AX) {
    case 205: case 271: case 280: goto fixed_size;
    default: goto normal;
    }

empty:
    p->size.x = p->size.y = 0;
    p->extent = p->size;
    return;
fixed_size:
    p->size.x = p->default_size.x;
    p->size.y = p->default_size.y;
    p->extent = p->size;
    return;
animated:
    anim = part_anims[p->type];
    if (anim) {
        anim_bounds(anim, p->frame, &r);
        p->size.x = r.w;
        p->size.y = r.h;
        p->extent = p->size;
        p->default_size = p->size;
    }
    return;
normal:
    anim = part_anims[p->type];
    if (anim) {
        anim_bounds(anim, p->frame, &r);
        p->size.x = r.w;
        p->size.y = r.h;
        if (p->flags3 & 0x1000)
            p->extent = p->size;
        else
            p->extent = part_types[p->type]->extent;
        if (part_types[p->type]->size.x || part_types[p->type]->size.y)
            p->default_size = part_types[p->type]->size;
        else
            p->default_size = p->extent;
    } else {
        p->size.x = p->size.y = 0;
        p->extent = p->size;
        p->default_size = p->extent;
    }
}
