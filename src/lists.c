/* 1A31:254F. Disconnect parts before returning them to the bin or free list. */
#include "sim.h"
#include "partbin.h"

void return_to_bin(PartPtr);
void release_part(PartPtr);
void mark_joints(PartPtr, int);
void mark_rope(PartPtr, int);
void mark_belt(PartPtr, int);

void disconnect_belt(PartPtr p)
{
    Belt *belt;
    PartPtr a, b;
    if ((belt = p->buffer) != 0) {
        if ((a = belt->first) != 0) {
            a->flags2 &= ~2;
            a->saved_flags2 = a->flags2;
            a->buffer = 0;
            belt->first = 0;
        }
        if ((b = belt->last) != 0) {
            b->flags2 &= ~2;
            b->saved_flags2 = b->flags2;
            b->buffer = 0;
            belt->last = 0;
        }
        if (!(p->flags & 0x800))
            return_to_bin(p);
    }
}

void disconnect_rope(PartPtr p, int both)
{
    int i, slot;
    PartPtr a, b, q, next;
    Rope *rope;

    for (i = 0; i < 2; i++) {
        if ((rope = p->ropes[i]) != 0) {
            if (both && (a = rope->first) != 0) {
                rope->saved_first = rope->first = 0;
                slot = rope->first_slot;
                a->ropes[slot] = 0;
                q = a->connection.links[slot];
                a->connection.links[slot] = a->connection.paths.saved[slot] = 0;
                while (q && q->type == 7) {
                    next = q->connection.links[0];
                    /* The original reuses the outer loop index here. */
                    for (i = 0; i < 4; i++)
                        q->connection.links[i] = 0;
                    q->ropes[1] = 0;
                    q = next;
                }
            }
            if ((b = rope->last) != 0) {
                slot = rope->last_slot;
                b->ropes[slot] = 0;
                rope->saved_last = rope->last = 0;
                q = b->connection.links[slot];
                b->connection.links[slot] = b->connection.paths.saved[slot] = 0;
                if (q && !both) {
                    slot = link_slot(b, q);
                    q->connection.links[slot] = q->connection.paths.saved[slot] = 0;
                }
            }
            if (!(p->flags & 0x800))
                return_to_bin(p);
        }
    }
}

void discard_part(PartPtr p)
{
    if (mode == 1 || mode == 6 || p->type == 55) {
        detach_part(p);
        release_part(p);
    }
    if (p == current_part)
        current_part = 0;
}

void discard_selection(void)
{
    int i, slot_a, slot_b;
    PartPtr belt_part, rope_part, a, b;
    Belt *belt;
    Rope *rope;

    if (current_part && (current_part->flags & 0x800)) {
        if (current_part->flags3 & 3)
            detach_socket(current_part);
        belt = current_part->buffer;
        if (current_part->type != 8 && belt) {
            belt_part = belt->owner;
            disconnect_belt(belt_part);
            discard_part(belt_part);
        }
        if (current_part->type == 7) {
            if ((a = current_part->connection.links[0]) != 0) {
                slot_a = link_slot(current_part, a);
                b = current_part->connection.links[1];
                slot_b = link_slot(current_part, b);
                a->connection.links[slot_a] = a->connection.paths.saved[slot_a] = b;
                b->connection.links[slot_b] = b->connection.paths.saved[slot_b] = a;
                if (a->type == 7) {
                    orient_pulley(a);
                    mark_part(a, 3);
                }
                if (b->type == 7) {
                    orient_pulley(b);
                    mark_part(b, 3);
                }
                flag_part(current_part->ropes[1]->owner, 2);
                for (i = 0; i < 4; i++)
                    current_part->connection.links[i] = 0;
                current_part->ropes[1] = 0;
            }
        } else if (current_part->type != 10 && current_part->type != 76) {
            for (i = 0; i < 2; i++) {
                if ((rope = current_part->ropes[i]) != 0) {
                    rope_part = rope->owner;
                    disconnect_rope(rope_part, 1);
                    discard_part(rope_part);
                }
            }
        }
        discard_part(current_part);
    }
}

void detach_part(PartPtr p)
{
    p->prev->next = p->next;
    if (p->next)
        p->next->prev = p->prev;
}

void insert_part(PartPtr p, PartPtr *head, int append)
{
    int found, type, other, first;
    PartPtr prev, q;
    type = p->type;
    found = 0;
    prev = (PartPtr)head;
    first = 1;
    while (!found && prev->next) {
        other = prev->next->type;
        if (head == &head_c)
            found = earlier_type(other, type) == type;
        else if (p->flags3 & 0x1000) {
            if ((prev->next->flags3 & 0x1000) && !append)
                found = 1;
        } else if (part_types[type]->mass == part_types[other]->mass) {
            if (p->type == 49 || p->type == 10 || p->type == 76)
                found = 1;
            if (first && (prev->type == 49 || prev->type == 10 || prev->type == 76))
                found = 1;
            if (!found) {
                q = prev->next;
                if (p->type == 11 && q->type == 11) {
                    if (q->saved_position.y > p->saved_position.y)
                        goto before;
                    else if (q->saved_position.y == p->saved_position.y && prev->next->saved_position.x < p->saved_position.x)
                        goto before;
                } else if (q->saved_position.y < p->saved_position.y) {
before:
                    found = 1;
                } else if (q->saved_position.y == p->saved_position.y && prev->next->saved_position.x < p->saved_position.x)
                    goto before;
            }
        } else
            found = part_types[type]->mass < part_types[other]->mass;
        if (!found) {
            prev = prev->next;
            first = 0;
        }
    }
    p->next = prev->next;
    p->prev = prev;
    prev->next = p;
    if (p->next)
        p->next->prev = p;
    p->flags &= ~0x3800;
    if (head == &head_c) p->flags |= 0x800;
    else if (head == &head_b) p->flags |= 0x1000;
    else if (head == &head_a) p->flags |= 0x2000;
}

void return_to_bin(PartPtr p)
{
    int i;
    if (!((tool == 8 || tool == 7) && action == IDLE)) {
        if (p->buffer && p->type != 8)
            disconnect_belt(p->buffer->owner);
        if (p->type != 10 && p->type != 7 && p->type != 76)
            for (i = 0; i < 2; i++)
                if (p->ropes[i])
                    disconnect_rope(p->ropes[i]->owner, 0);
    }
    p->flags &= ~0x8000;
    p->flags3 &= ~0x40;
    detach_part(p);
    insert_part(p, &head_c, 0);
}

void place_part(PartPtr p)
{
    detach_part(p);
    if (p->flags & 0x4000)
        insert_part(p, &head_a, 0);
    else
        insert_part(p, &head_b, 0);
}

void flag_part(PartPtr p, int flags)
{
    Rope *rope;
    Belt *belt;
    int i;
    if (skip_marks)
        return;
    if (p->type != 49) {
        p->redraw = flags;
        if ((p->flags3 & 0x2000) && level_number > 5000 && (flags & 0x80))
            mark_joints(p, flags & 0x7f);
    }
    if (p->type == 7) {
        if ((rope = p->ropes[1]) != 0) {
            rope->owner->redraw = flags;
            if (level_number > 5000 && (flags & 0x80))
                mark_rope(rope->owner, flags);
        }
    } else {
        if ((belt = p->buffer) != 0) {
            if (action == IDLE) {
                update_belt(belt);
                if (belt_active(belt))
                    belt->owner->redraw = flags;
            } else
                belt->owner->redraw = flags;
            if (level_number > 5000 && (flags & 0x80))
                mark_belt(belt->owner, flags);
        }
        if (action == 0x2000) {
            if ((rope = p->ropes[0]) != 0 && !(rope->owner->redraw & 0x7f)) {
                rope->owner->redraw = flags;
                update_rope(rope);
            }
            if ((rope = p->ropes[1]) != 0 && !(rope->owner->redraw & 0x7f)) {
                rope->owner->redraw = flags;
                update_rope(rope);
            }
        } else {
            for (i = 0; i < 2; i++)
                if ((rope = p->ropes[i]) != 0) {
                    rope->owner->redraw = flags;
                    update_rope(rope);
                    if (level_number > 5000 && (flags & 0x80))
                        mark_rope(rope->owner, flags);
                }
        }
    }
}
