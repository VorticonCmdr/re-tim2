/* Overlay 70. Playfield selection, placement and part edit handles. */
#include "tools.h"
#include "sim.h"
#include "panel.h"
#include "partbin.h"
#include "progpart.h"
#include "solve.h"
#include "sound.h"
#include "help.h"

#define CLICK (buttons & 2)
#define DRAG 9
#define RESIZING 0x8000
#define PULLEY 7
#define BELT 8
#define ROPE 10
#define CORD 76
#define PAIRED(p) ((p)->type == 22 || (p)->type == 55)
#define OFFSET_GRID(p) ((p)->type == 57 || (p)->type == 98 || \
                        (p)->type == 97 || (p)->type == 88)

extern int pending_frames, timed_ticks, restrict_mouse, level_state, pick_filter;
extern int grab_x, grab_y;
extern PartPtr rope_end;
extern Point resize_origin, resize_size;

void clear_layers(void);
void restore_machine(void);
PartPtr pick_part(PartPtr);
PartPtr pick_anchor(int *, PartPtr);
int hit_handle(PartPtr);
void set_edit_cursor(int);
void mark_screen(int);
void show_part_info(void);
void update_mouse_bounds(int);
void attach_socket(void);
void detach_socket(PartPtr);
void insert_part(PartPtr, PartPtr *, int);
void update_belt(Belt *);
void update_rope(Rope *);
void update_pulleys(PartPtr);
void place_part(PartPtr);
void return_to_bin(PartPtr);
void disconnect_belt(PartPtr);
void disconnect_rope(PartPtr, int);
void discard_part(PartPtr);
void discard_selection(void);
int overlaps_part(PartPtr);
PartPtr create_part(int);
void mark_moving_part(PartPtr);

#define CONNECTION_CURSOR() switch (current_part->type) { \
    case ROPE: set_edit_cursor(6); break; \
    case CORD: set_edit_cursor(38); break; \
    case BELT: set_edit_cursor(5); break; \
}

void reset_tools(void)
{
    pending_frames = 0;
    tool = 0;
    current_part = 0;
    clear_layers();
    restore_machine();
}

void handle_tools(void)
{
    register int dragging;

    active_handle = 14;
    dragging = tool == DRAG || (tool & RESIZING);
    if (!buttons && (other_buttons & 2) && !dragging && duplicate_part())
        dragging = 1;
    if (!dragging) {
        current_part = pick_part(current_part);
        if (current_part) {
            if (current_part->flags & 0x8000) {
                current_part = 0;
            } else if (!can_edit_part()) {
                current_part = 0;
                if (CLICK) {
                    play_sound(3620, 0, 1, 1);
                    process_sounds();
                    show_dialog(0, 31152, 31150, 0, 600);
                    draw_field(0);
                }
            } else if (current_part->flags3 & 1) {
                attach_socket();
            }
        }
    }
    if (current_part) {
        if (tool != DRAG) outline_style = 0;
        if (!dragging) tool = hit_handle(current_part);
        else if (tool == DRAG) {
            CONNECTION_CURSOR()
        }
        if (CLICK && tool != 10) {
            level_state = 1;
            set_panel_toggle(0);
        }

        /* The low bits are the handle IDs returned by hit_handle. */
        switch (tool & ~RESIZING) {
        case DRAG:
            drag_selection();
            if (tool != DRAG && menu_edit) show_panel();
            break;
        case 7:
            if (CLICK) {
                play_sound(3611, 0, 1, 1);
                process_sounds();
                start_drag();
                remember_turn_edit();
                hide_panel();
            }
            break;
        case 8:
            active_handle = 7;
            if (CLICK) {
                play_sound(3610, 0, 1, 1);
                remember_turn_edit();
                remove_current_part();
                reset_view(0);
            }
            break;
        case 1:
            active_handle = 4;
            if (CLICK) {
                play_sound(3608, 0, 1, 1);
                flip_horizontal();
                remember_turn_edit();
                remap_goal(current_part);
            }
            break;
        case 2:
            active_handle = 4;
            if (CLICK) {
                play_sound(3608, 0, 1, 1);
                flip_vertical();
                remember_turn_edit();
                remap_goal(current_part);
            }
            break;
        case 15:
            active_handle = 4;
            if (CLICK) {
                play_sound(3608, 0, 1, 1);
                rotate_part();
                remember_turn_edit();
                remap_goal(current_part);
            }
            break;
        case 12:
            active_handle = 9;
            if (CLICK) {
                play_sound(3611, 0, 1, 1);
                process_sounds();
                mark_screen(1);
                show_part_info();
                draw_field(0);
            }
            break;
        case 3: active_handle = 0; resize_selection(); break;
        case 4: active_handle = 1; resize_selection(); break;
        case 5: active_handle = 2; resize_selection(); break;
        case 6: active_handle = 3; resize_selection(); break;
        case 11:
            if (CLICK) {
                play_sound(3611, 0, 1, 1);
                current_part->flags3 ^= 0x40;
                if (PAIRED(current_part) && current_part->connection.links[1])
                    current_part->connection.links[1]->flags3 ^= 0x40;
                if (current_part->flags3 & 0x40) mark_tutorial_step(STEP_LOCK);
                else mark_tutorial_step(STEP_UNLOCK);
            }
            active_handle = current_part->flags3 & 0x40 ? 6 : 5;
            break;
        case 13:
            active_handle = 8;
            if (CLICK) {
                play_sound(3136, 0, 1, 1);
                process_sounds();
                update_mouse_bounds(0);
                program_part(current_part);
                draw_field(0);
            }
            break;
        case 14:
            active_handle = 10;
            if (CLICK) {
                play_sound(3212, 0, 1, 1);
                process_sounds();
                update_mouse_bounds(0);
                edit_goals();
                draw_field(0);
            }
            break;
        /* Both handles share the insert_part call. BCC normally places
           it after the head_b push, reversing the two short jumps. */
        case 16:
            active_handle = 11;
            if (CLICK) {
                detach_part(current_part);
                if (current_part->flags & 0x4000) {
                    asm push 1
                    goto insert_a;
                }
                asm push 1
                asm push offset head_b
                goto insert_selected;
            }
            break;
        case 17:
            active_handle = 12;
            if (CLICK) {
                detach_part(current_part);
                if (current_part->flags & 0x4000) {
                    asm push 0
                insert_a:
                    asm push offset head_a
                insert_selected:
                    asm push word ptr current_part+2
                    asm push word ptr current_part
                    asm call far ptr insert_part
                    asm add sp,8
                } else {
                    asm push 0
                    asm push offset head_b
                    goto insert_selected;
                }
            }
            break;
        case 10:
            if (CLICK) current_part = 0;
            break;
        }
    } else tool = 0;
}

void preview_outside(void)
{
    int type;

    if (tool == DRAG && current_part) {
        type = current_part->type;
        if (type != BELT && type != ROPE && type != CORD && !restrict_mouse)
            pending_frames = 1;
    }
}

void drag_selection(void)
{
    if (pointer_x > field_right) {
        if (CLICK) {
            play_sound(3610, 0, 1, 1);
            process_sounds();
            if (current_part == drag_c) drag_c = 0;
            tool = 8;
            remove_current_part();
            tool = 0;
            reset_view(0);
        } else {
            CONNECTION_CURSOR()
        }
        /* The original uses OR here, so every non-null selection moves. */
        if (current_part && (current_part->type != CORD || current_part->type != ROPE ||
                             current_part->type != BELT)) {
            current_part->position.x = pointer_x + 5;
            current_part->position.y = pointer_y;
            mark_connections(current_part, 3);
        }
        mark_part(current_part, 3);
    } else {
        current_part->position.x = current_part->position.y = -1;
        switch (current_part->type) {
        case BELT: drag_belt(); break;
        case ROPE: case CORD: drag_rope(); break;
        default: drag_part();
        }
    }
}

void drag_belt(void)
{
    PartPtr p, first;
    register Belt *belt = current_part->buffer;
    register int active;

    first = belt->first;
    active = belt_active(belt);
    if (CLICK) {
        play_sound(3611, 0, 1, 1);
        process_sounds();
        if (active) {
            pick_filter = 2;
            p = pick_part(0);
            pick_filter = 0;
            if (first) {
                p->flags2 |= 2;
                p->saved_flags2 = p->flags2;
                belt->last = p;
                p->buffer = belt;
                update_belt(belt);
                flag_part(current_part, 2);
                commit_bin_pick(current_part);
                place_part(current_part);
                tool = 0;
                current_part = 0;
            } else {
                p->flags2 |= 2;
                p->saved_flags2 = p->flags2;
                belt->first = p;
                p->buffer = belt;
            }
        }
    } else if (first) {
        line_start.x = first->position.x + first->hub.x;
        line_start.y = first->position.y + first->hub.y;
        line_end.x = pointer_x + origin_x;
        line_end.y = pointer_y + origin_y;
        line_color = active ? 136 : 135;
    }
}

void drag_rope(void)
{
    int frame, slot;
    PartPtr p, first;
    Anchor anchor;
    register Rope *rope = current_part->ropes[0];

    first = rope->first;
    p = pick_anchor(&slot, 0);
    if (rope_end && rope_end->type == PULLEY && p == rope_end && CLICK) {
        /* Clicking the last pulley again backs up one link. */
        play_sound(3611, 0, 1, 1);
        process_sounds();
        rope_end = rope_end->connection.links[1];
        mark_connections(rope_end, 3);
        mark_part(rope_end, 3);
        flag_part(rope_end, 2);
        rope_end->connection.paths.saved[0] = rope_end->connection.paths.live[0] = 0;
        p->connection.paths.saved[1] = p->connection.paths.live[1] = 0;
        p->ropes[1] = 0;
        if (rope_end->type != PULLEY)
            rope_end->connection.paths.saved[rope->first_slot] =
                rope_end->connection.paths.live[rope->first_slot] = 0;
        update_pulleys(rope_end);
        update_rope(rope);
        flag_part(current_part, 2);
        return;
    }
    if ((p == rope_end && first) || p == first ||
        (p && first && p->ropes[!slot] &&
         (p->ropes[!slot]->first == first || p->ropes[!slot]->last == first)))
        p = 0;
    if (CLICK) {
        play_sound(3611, 0, 1, 1);
        process_sounds();
        if (p) {
            if (first) {
                if (rope_end->type == PULLEY) {
                    rope_end->connection.paths.saved[0] = rope_end->connection.paths.live[0] = p;
                    mark_connections(rope_end, 3);
                    mark_part(rope_end, 3);
                    flag_part(rope_end, 2);
                } else {
                    rope_end->connection.paths.saved[rope->first_slot] =
                        rope_end->connection.paths.live[rope->first_slot] = p;
                }
                update_rope(rope);
                flag_part(current_part, 2);
                if (p->type == PULLEY) {
                    p->connection.paths.saved[1] = p->connection.paths.live[1] = rope_end;
                    p->ropes[1] = rope;
                    if (rope_end->type == PULLEY) orient_pulley(rope_end);
                    rope_end = p;
                } else {
                    p->connection.paths.saved[slot] = p->connection.paths.live[slot] = rope_end;
                    p->ropes[slot] = rope;
                    rope->saved_last = rope->last = p;
                    rope->saved_last_slot = rope->last_slot = slot;
                    if (rope_end->type == PULLEY) orient_pulley(rope_end);
                    commit_bin_pick(current_part);
                    place_part(current_part);
                    tool = 0;
                    current_part = 0;
                }
            } else if (p->type != PULLEY) {
                p->ropes[slot] = rope;
                rope->saved_first = rope->first = p;
                rope->saved_first_slot = rope->first_slot = slot;
                rope_end = p;
            }
            part_types[p->type]->reset(p);
            mark_part(p, 3);
            flag_part(p, 2);
        }
    } else if (first) {
        if (rope_end->type == PULLEY) {
            slot = 1;
            frame = rope_end->frame;
            anchor = rope_end->anchor[0];
            orient_pulley(rope_end);
            if (rope_end->frame != frame || rope_end->anchor[0].x != anchor.x ||
                rope_end->anchor[0].y != anchor.y) {
                mark_connections(rope_end, 3);
                mark_part(rope_end, 3);
            }
            flag_part(rope_end, 2);
        } else slot = rope->first_slot;
        line_start.x = rope_end->position.x + rope_end->anchor[slot].x;
        line_start.y = rope_end->position.y + rope_end->anchor[slot].y;
        line_end.x = pointer_x + origin_x;
        line_end.y = pointer_y + origin_y;
        line_color = p ? 136 : 135;
    }
}

void drag_part(void)
{
    PartPtr other;
    int break_belt, right, bottom, offset_x, offset_y;
    register int margin;
    register Belt *belt;

    drag_keys();
    margin = 4;
    offset_x = 8;
    offset_y = 8;
    if (OFFSET_GRID(current_part)) offset_y = 3;
    right = field_right + 1 - (margin - origin_x);
    bottom = field_bottom + 1 - (margin - origin_y);
    if (current_part->flags3 & 8) {
        current_part->position.x = pointer_x - grab_x + origin_x;
        if (current_part->position.x + current_part->size.x <= margin - origin_x)
            current_part->position.x = margin - origin_x - current_part->size.x;
        if (current_part->position.x > right) current_part->position.x = right;
        current_part->position.y = pointer_y - grab_y + origin_y;
        if (current_part->position.y + current_part->size.y <= margin - origin_y)
            current_part->position.y = margin - origin_y - current_part->size.y;
        if (current_part->position.y > bottom) current_part->position.y = bottom;
    } else if (current_part->type == 86 || current_part->type == 14 ||
               current_part->type == 3 || current_part->type == 139) {
        current_part->position.x = ((pointer_x - grab_x) & ~7) + origin_x;
        if (current_part->position.x > right) current_part->position.x -= 8;
        if (current_part->position.x + current_part->size.x <= origin_x)
            current_part->position.x += 8;
        current_part->position.y = ((pointer_y - grab_y) & ~7) + origin_y;
        if (current_part->position.y > bottom) current_part->position.y -= 8;
        if (current_part->position.y + current_part->size.y <= origin_y)
            current_part->position.y += 8;
    } else {
        current_part->position.x = ((pointer_x - grab_x) & ~15) + origin_x + offset_x;
        if (current_part->position.x > right) current_part->position.x -= 16;
        if (current_part->position.x + current_part->size.x <= origin_x)
            current_part->position.x += 16;
        current_part->position.y = ((pointer_y - grab_y) & ~15) + origin_y + offset_y;
        if (current_part->position.y > bottom) current_part->position.y -= 16;
        if (current_part->position.y + current_part->size.y <= origin_y)
            current_part->position.y += 16;
    }
    finish_part(current_part);
    update_pulleys(current_part);
    if ((belt = current_part->buffer) != 0) break_belt = !belt_active(belt);
    else break_belt = 0;
    if (current_part->flags3 & 1) attach_socket();
    else if (current_part->flags3 & 2) detach_socket(current_part);
    if (overlaps_part(current_part)) {
        outline_style = 2;
    } else if (CLICK) {
        play_sound(3611, 0, 1, 1);
        process_sounds();
        mark_connections(current_part, 3);
        if (break_belt) {
            disconnect_belt(belt->owner);
            discard_part(belt->owner);
        }
        flag_part(current_part, 2);
        current_part->saved_position.x = current_part->position.x;
        current_part->saved_position.y = current_part->position.y;
        commit_bin_pick(current_part);
        place_part(current_part);
        if (PAIRED(current_part) && !current_part->connection.links[1]) {
            if (current_part->type == 22) other = create_part(55);
            else other = create_part(22);
            current_part->connection.paths.live[1] = current_part->connection.paths.saved[1] = other;
            other->connection.paths.live[1] = other->connection.paths.saved[1] = current_part;
            other->position = current_part->position;
            current_part = other;
            tool = DRAG;
            outline_style = 1;
        } else tool = 0;
    } else outline_style = 1;

    if (!CLICK) {
        mark_moving_part(current_part);
        mark_part(current_part, 0);
    }
}

void drag_keys(void)
{
    register int type = current_part->type, horizontal;

    switch (type) {
    case 2: case 99: case 100: case 101: case 102: case 126:
        horizontal = 1;
        break;
    default: horizontal = 0;
    }
    switch ((unsigned)scan_code) {
    case 0x2d:
        if (current_part->flags & 0x400) flip_horizontal();
        break;
    case 0x15:
        if (current_part->flags & 0x200) flip_vertical();
        break;
    case 0x0d: case 0x4e:
        if (current_part->default_size.y <= current_part->default_size.x || horizontal) {
            if (current_part->default_size.x < part_types[type]->max_size.x) {
                current_part->default_size.x += 16;
            } else break;
        } else {
            if (current_part->default_size.y < part_types[type]->max_size.y) {
                current_part->default_size.y += 16;
            } else break;
        }
        part_types[type]->resize(current_part);
        finish_part(current_part);
        flag_part(current_part, 2);
        mark_connections(current_part, 3);
        break;
    case 0x0c: case 0x4a:
        if (current_part->default_size.y <= current_part->default_size.x || horizontal) {
            if (current_part->default_size.x > part_types[type]->min_size.x) {
                current_part->default_size.x -= 16;
            } else break;
        } else {
            if (current_part->default_size.y > part_types[type]->min_size.y) {
                current_part->default_size.y -= 16;
            } else break;
        }
        part_types[type]->resize(current_part);
        finish_part(current_part);
        flag_part(current_part, 2);
        mark_connections(current_part, 3);
        break;
    }
}

void start_drag(void)
{
    PartPtr first;
    Rope *rope;
    register Belt *belt;

    grab_x = pointer_x - current_part->position.x + origin_x;
    grab_y = pointer_y - current_part->position.y + origin_y;
    if ((belt = current_part->buffer) != 0) first = belt->first;
    mark_connections(current_part, 3);
    mark_part(current_part, 3);
    if (current_part->type == BELT) {
        disconnect_belt(current_part);
    } else if (current_part->type == ROPE || current_part->type == CORD) {
        rope = current_part->ropes[0];
        rope_end = rope->last->connection.links[rope->last_slot];
        disconnect_rope(current_part, 0);
    } else return_to_bin(current_part);
    if (current_part->type == BELT) {
        belt->first = first;
        first->flags2 |= 2;
        first->saved_flags2 = first->flags2;
        first->buffer = belt;
    }
    tool = DRAG;
}

void remove_current_part(void)
{
    PartPtr original;

    mark_connections(current_part, 3);
    mark_part(current_part, 3);
    switch (current_part->type) {
    case BELT:
        disconnect_belt(current_part);
        discard_part(current_part);
        break;
    case ROPE: case CORD:
        disconnect_rope(current_part, 1);
        discard_part(current_part);
        break;
    case 22: case 55:
        if (current_part->connection.links[1]) {
            original = current_part;
            current_part = current_part->connection.links[1];
            mark_connections(current_part, 3);
            mark_part(current_part, 3);
            remove_goal();
            current_part->connection.links[1] = 0;
            return_to_bin(current_part);
            discard_selection();
            current_part = original;
        }
        remove_goal();
        current_part->connection.links[1] = 0;
        return_to_bin(current_part);
        discard_selection();
        break;
    default:
        remove_goal();
        return_to_bin(current_part);
        discard_selection();
    }
    tool = 0;
}

void flip_horizontal(void)
{
    part_types[current_part->type]->flip(current_part, 1);
    current_part->saved_flags2 = current_part->flags2;
}

void flip_vertical(void)
{
    part_types[current_part->type]->flip(current_part, 2);
    current_part->saved_flags2 = current_part->flags2;
}

void rotate_part(void)
{
    register int done = 0;

    while (!done) {
        part_types[current_part->type]->flip(current_part, 15);
        current_part->saved_flags2 = current_part->flags2;
        if (!overlaps_part(current_part) &&
            (!current_part->buffer || belt_active(current_part->buffer)))
            done = 1;
    }
}

void resize_selection(void)
{
    register int changed;

    resize_origin = current_part->position;
    resize_size = current_part->default_size;
    if (tool & RESIZING) {
        changed = 0;
        switch (tool) {
        case RESIZING | 3: changed = resize_left(); break;
        case RESIZING | 4: changed = resize_right(); break;
        case RESIZING | 5: changed = resize_top(); break;
        case RESIZING | 6: changed = resize_bottom(); break;
        }
        if (changed) {
            part_types[current_part->type]->resize(current_part);
            finish_part(current_part);
            mark_connections(current_part, 3);
            mark_part(current_part, 3);
            flag_part(current_part, 2);
        }
        if (CLICK) {
            tool = 0;
            current_part = 0;
            if (menu_edit) show_panel();
        }
    } else if (CLICK) {
        tool |= RESIZING;
        remember_turn_edit();
        hide_panel();
    }
}

/* Rebuild the geometry before testing each candidate against its neighbors. */
#define TRY_SIZE() do { \
    part_types[current_part->type]->resize(current_part); \
    finish_part(current_part); \
    part_types[current_part->type]->reset(current_part); \
} while (0)

int resize_left(void)
{
    int old, minimum, maximum, changed = 0, restored;
    register int pos, size;

    old = current_part->position.x;
    pos = (pointer_x & ~15) + origin_x - 8;
    minimum = part_types[current_part->type]->min_size.x;
    maximum = part_types[current_part->type]->max_size.x;
    size = current_part->default_size.x + (old - pos);
    if (size > maximum) {
        pos += size - maximum;
        size = maximum;
    } else if (size < minimum) {
        pos -= minimum - size;
        size = minimum;
    }
    if (old != pos) {
        current_part->position.x = pos;
        current_part->default_size.x = size;
        TRY_SIZE();
        restored = 0;
        while (overlaps_part(current_part) && !restored) {
            current_part->position.x += 16;
            current_part->default_size.x -= 16;
            if (current_part->default_size.x < minimum) {
                current_part->position.x = resize_origin.x;
                current_part->default_size.x = resize_size.x;
                restored = 1;
            }
            TRY_SIZE();
        }
        if (current_part->position.x != old) {
            current_part->saved_position.x = current_part->position.x;
            changed = 1;
        }
    }
    return changed;
}

int resize_right(void)
{
    int old, maximum, changed = 0, restored;
    register int size, minimum;

    old = current_part->default_size.x;
    size = (pointer_x & ~15) + origin_x + 8 - current_part->position.x;
    minimum = part_types[current_part->type]->min_size.x;
    maximum = part_types[current_part->type]->max_size.x;
    if (size > maximum) size = maximum;
    else if (size < minimum) size = minimum;
    if (old != size) {
        current_part->default_size.x = size;
        TRY_SIZE();
        restored = 0;
        while (overlaps_part(current_part) && !restored) {
            current_part->default_size.x -= 16;
            if (current_part->default_size.x < minimum) {
                current_part->default_size.x = resize_size.x;
                restored = 1;
            }
            TRY_SIZE();
        }
        if (current_part->default_size.x != old) changed = 1;
    }
    return changed;
}

int resize_top(void)
{
    int old, minimum, maximum, changed = 0, restored;
    register int pos, size;

    old = current_part->position.y;
    pos = (pointer_y & ~15) + origin_y - 8;
    if (OFFSET_GRID(current_part)) pos += 11;
    minimum = part_types[current_part->type]->min_size.y;
    maximum = part_types[current_part->type]->max_size.y;
    size = current_part->default_size.y + (old - pos);
    if (size > maximum) {
        pos += size - maximum;
        size = maximum;
    } else if (size < minimum) {
        pos -= minimum - size;
        size = minimum;
    }
    if (old != pos) {
        current_part->position.y = pos;
        current_part->default_size.y = size;
        TRY_SIZE();
        restored = 0;
        while (overlaps_part(current_part) && !restored) {
            current_part->position.y += 16;
            current_part->default_size.y -= 16;
            if (current_part->default_size.y < minimum) {
                current_part->position.y = resize_origin.y;
                current_part->default_size.y = resize_size.y;
                restored = 1;
            }
            TRY_SIZE();
        }
        if (current_part->position.y != old) {
            current_part->saved_position.y = current_part->position.y;
            changed = 1;
        }
    }
    return changed;
}

int resize_bottom(void)
{
    int old, maximum, changed = 0, restored;
    register int size, minimum;

    old = current_part->default_size.y;
    /* The bottom handle also uses origin_x in the original. */
    size = (pointer_y & ~15) + origin_x + 8 - current_part->position.y;
    minimum = part_types[current_part->type]->min_size.y;
    maximum = part_types[current_part->type]->max_size.y;
    if (size > maximum) size = maximum;
    else if (size < minimum) size = minimum;
    if (old != size) {
        current_part->default_size.y = size;
        TRY_SIZE();
        restored = 0;
        while (overlaps_part(current_part) && !restored) {
            current_part->default_size.y -= 16;
            if (current_part->default_size.y < minimum) {
                current_part->default_size.y = resize_size.y;
                restored = 1;
            }
            TRY_SIZE();
        }
        if (current_part->default_size.y != old) changed = 1;
    }
    return changed;
}

int can_edit_part(void)
{
    int allowed = 1;

    if (mode == 2 && current_part) {
        allowed = 0;
        if (!drag_b || current_part == drag_b ||
            (PAIRED(current_part) && current_part->connection.links[1] == drag_b) ||
            (drag_a && (current_part == drag_a ||
             (PAIRED(current_part) && current_part->connection.links[1] == drag_a))))
            allowed = 1;
    }
    return allowed;
}

void remember_turn_edit(void)
{
    if (mode == 2 && !drag_b && current_part != drag_a)
        drag_b = current_part;
}

void finish_turn_edit(void)
{
    unsigned saved_tool;

    if (current_part && mode == 2 && !timed_ticks) {
        if (tool == DRAG && overlaps_part(current_part)) {
            saved_tool = tool;
            tool = 8;
            remove_current_part();
            discard_selection();
            reset_view(0);
            tool = saved_tool;
        } else if (tool == DRAG) {
            buttons = 2;
            drag_selection();
        } else if (tool & RESIZING) {
            buttons = 2;
        }
        current_part = 0;
    }
}

int duplicate_part(void)
{
    PartPtr p, original;

    if (!current_part) return 0;
    if (mode != 1 && mode != 6) {
        for (p = head_c; p && p->type != current_part->type; p = p->next)
            ;
        if (!can_pick_from_bin() || !p) return 0;
    }
    play_sound(3200, 0, 1, 1);
    process_sounds();
    grab_x = current_part->size.x >> 1;
    grab_y = current_part->size.y >> 1;
    original = current_part;
    if (mode == 1 || mode == 6) {
        if ((p = create_part(current_part->type)) == 0) return 0;
        insert_part(p, &head_c, 0);
    }
    place_part(p);
    p->flags3 &= ~0x40;
    p->frame = original->frame;
    p->flags2 = original->flags2 & 0xafbd;
    p->saved_flags2 = p->flags2;
    p->default_size = original->default_size;
    part_types[p->type]->resize(p);
    p->saved_frame = p->frame;
    finish_part(p);
    switch (p->type) {
    case 27: case 127: case 136:
        p->span_a[0] = original->span_a[0];
        break;
    case 87:
        *(Material *)p->connection.aux = *(Material *)original->connection.aux;
        p->mass = original->mass;
        break;
    }
    part_types[p->type]->reset(p);
    hide_panel();
    current_part = p;
    tool = DRAG;
    return_to_bin(current_part);
    reset_view(0);
    remember_bin_pick(current_part);
    return 1;
}
