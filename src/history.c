/* 1A31:467E. Force priority, frame history and restoring the saved machine. */
#include "sim.h"

int add_mass(int, int);
void save_part_history(PartPtr);

void recycle_forces(void)
{
    Node *node, *last;
    if (pool_active) {
        last = pool_active;
        node = last->next;
        while (node) {
            last = node;
            node = node->next;
        }
        last->next = pool_free;
        pool_free = pool_active;
        pool_active = 0;
    }
}

int can_pull(PartPtr source, PartPtr target)
{
    Node *node, *prev;
    long force;
    force = source->force;
    for (node = pool_active; node; node = node->next)
        if (node->part == target && node->force >= force) return 0;
    if (!pool_active || pool_active->force < force) {
        node = pool_free;
        pool_free = pool_free->next;
        node->next = pool_active;
        pool_active = node;
    } else {
        prev = pool_active;
        node = pool_active->next;
        while (node && node->force > force) {
            prev = node;
            node = node->next;
        }
        node = pool_free;
        pool_free = pool_free->next;
        node->next = prev->next;
        prev->next = node;
    }
    node->part = target;
    node->force = force;
    return 1;
}

void accumulate_mass(PartPtr p)
{
    PartPtr q;
    for (q = p->effect_next; q; q = q->effect_next)
        p->mass = add_mass(p->mass, q->mass);
    if (p->type == 108)
        p->mass = add_mass(p->mass, p->span_b[0] >> 1);
}

int add_mass(int a, int b)
{
    long sum = a;
    sum += b;
    if (sum > 32000) sum = 32000;
    return sum;
}

void save_frame_history(void)
{
    PartPtr p;
    if (current_part)
        save_part_history(current_part);
    for (p = first_candidate(0x3000); p; p = next_candidate(p, 0x1000))
        if (p != current_part)
            save_part_history(p);
}

#define SAVE_END(link, n) \
    link->old[n] = link->previous[n]; \
    link->previous[n] = link->ends[n]

void save_part_history(PartPtr p)
{
    Belt *belt;
    Rope *rope;
    p->old_position = p->prev_position;
    p->prev_position = p->position;
    p->old_pos = p->prev_pos;
    p->prev_pos = p->draw_pos;
    p->old_size = p->prev_size;
    p->prev_size = p->size;
    p->old_frame = p->prev_frame;
    p->prev_frame = p->frame;
    if (p->type == 8 && action == IDLE) {
        belt = p->buffer;
        SAVE_END(belt, 0);
        SAVE_END(belt, 1);
        SAVE_END(belt, 2);
        SAVE_END(belt, 3);
    }
    if (p->type == 10 || p->type == 7 || p->type == 76) {
        rope = p->ropes[0];
        rope->history[2] = rope->history[1];
        rope->history[1] = rope->history[0];
        SAVE_END(rope, 0);
        SAVE_END(rope, 1);
    }
    p->span_a[2] = p->span_a[1];
    p->span_a[1] = p->span_a[0];
    p->span_b[2] = p->span_b[1];
    p->span_b[1] = p->span_b[0];
}

#undef SAVE_END

void restore_machine(void)
{
    int i;
    PartPtr p, next, q, link;
    Rope *rope;
    for (p = first_candidate(0x3000); p; p = next) {
        next = next_candidate(p, 0x1000);
        if (p->flags & 0x10) {
            detach_part(p);
            release_part(p);
            continue;
        }
        p->flags &= ~15;
        p->flags2 = p->saved_flags2;
        p->flags3 &= ~0x4010;
        p->position.x = p->prev_position.x = p->old_position.x = p->saved_position.x;
        p->position.y = p->prev_position.y = p->old_position.y = p->saved_position.y;
        p->fixed_x = p->position.x;
        p->fixed_y = p->position.y;
        p->fixed_x <<= 9;
        p->fixed_y <<= 9;
        p->frame = p->saved_frame;
        p->old_frame = p->prev_frame = p->frame;
        finish_part(p);
        p->old_pos = p->prev_pos = p->draw_pos;
        p->old_size = p->prev_size = p->size;
        if (p->type != 87) p->mass = part_types[p->type]->mass;
        p->neighbor = 0;
        p->state = p->saved_state;
        p->velocity.x = p->velocity.y = 0;
        if (p->type != 27 && p->type != 136 && p->type != 127)
            p->span_a[0] = 0;
        p->span_a[1] = p->span_a[2] = p->span_a[0];
        p->span_b[0] = p->span_b[1] = p->span_b[2] = 0;
        if (p->type != 14 && p->type != 86)
            for (i = 0; i < 2; i++)
                p->connection.links[i] = p->connection.paths.saved[i];
        part_types[p->type]->reset(p);
        p->saved_frame = p->frame;
    }
    for (p = first_candidate(0x3000); p; p = next_candidate(p, 0x1000)) {
        if (p->type == 8) update_belt(p->buffer);
        else if (p->type == 10 || p->type == 76) {
            rope = p->ropes[0];
            rope->first = rope->saved_first;
            rope->last = rope->saved_last;
            rope->first_slot = rope->saved_first_slot;
            rope->last_slot = rope->saved_last_slot;
            rope->first->ropes[rope->first_slot] = rope;
            rope->last->ropes[rope->last_slot] = rope;
            q = rope->first;
            link = q->connection.links[rope->first_slot];
            while (q) {
                if (q->type == 7) q->ropes[1] = rope;
                if (q == rope->last) q = 0;
                else {
                    q = link;
                    link = link->connection.links[0];
                }
            }
            update_rope(rope);
            p->span_a[0] = p->span_a[1] = p->span_a[2] = rope_length(rope, 3, 0);
            p->span_b[0] = p->span_b[1] = p->span_b[2] = rope_length(rope, 3, 1);
            rope->history[0] = rope->history[1] = rope->history[2] = 0;
        }
    }
}
