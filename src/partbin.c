/* Overlay 53. Parts bin, run controls and two-player round transitions. */
#include "backdrop.h"
#include "puzzdisp.h"
#include "level.h"
#include "progress.h"
#include "partbin.h"
#include "turns.h"
#include "sound.h"
#include "panel.h"
#include "help.h"

#define BIN_ID 11015
#define BIN_SLOTS 10
#define RUN 0x2000
#define WON 0x0200
#define BACKGROUND 0x1000

extern int far inventory_order[];
extern InventorySlot far inventory_slots[];
extern int field_right, state_6716, bin_color, bin_mode;
extern int bin_count, bin_group, bin_space, bin_page, bin_height, panel_height;
extern int icon_banks[10], small_font, bitmap_flags, pick_background;
extern unsigned char text_mode, text_color;
extern int level_state, turn, player, timed_ticks, timer_active;
extern int match_length;
extern int round_index, match_index, grab_x, grab_y;
extern int valentines, st_patricks, halloween, christmas;
extern unsigned render_flags;
extern PartPtr drag_a, drag_b, drag_c;

void paint_clipped(Rect far *);
void mark_screen(int);
void update_mouse_bounds(int);
void end_run(void);
void run_machine(void);
int show_match_result(int);
int setup_match(void);
unsigned random_word(void);
PartPtr create_part(int);
void insert_part(PartPtr, PartPtr *, int);
int load_bitmap(char *, int);
int free_bitmap(int);
unsigned bitmap_count(int);
int sprintf(char *, const char *, ...);
int measure_near_text(char *);
void draw_near_text(char *, int, int);
int toupper(int);
void show_puzzle_solved(void);

unsigned char bin_text = 5;
int bin_target = -1;
int bin_controls[] = {11003, 11004, 11005, 11007, 11008, 11010, 11009, 11011, 11012, 11013};

void open_bin(void)
{
    unsigned saved;
    int i;
    int order[] = {11003, 11004, 11013, 11012, 11008, 11007, 11005,
                   BIN_ID, 11010, 11001, 11002, 11011, 11009, 0};

    if (!bin_group) {
        saved = level_number;
        level_number = 4200;
        bin_group = load_interface("PARTSBIN.ITF", 0);
        level_number = saved;
        if (bin_group) {
            bind_widget(BIN_ID, bin_input, 0);
            find_widget(BIN_ID)->draw = draw_bin;
            for (i = 0; i < 10; i++)
                enable_widget(bin_controls[i], 0x8000);
            enable_widget(BIN_ID, ALWAYS_CALL);
            field_right = clip_right = 559;
            bin_text = 5;
            bin_color = 11;
            bin_height = find_widget(BIN_ID)->bounds.h;
            panel_height = find_widget(11014)->bounds.h;
            widget_order(11009, 11016, order);
            configure_bin();
            reset_view(1);
        }
    }
}

void close_bin(void)
{
    Rect bounds;

    if (bin_group) {
        widget_bounds(11000, 0, &bounds);
        unload_interface(0, bin_group);
        bin_group = 0;
        field_right = clip_right = 567;
        paint_clipped(&bounds);
    }
}

int earlier_type(int a, int b)
{
    int far *p;

    for (p = inventory_order; *p != -1; ++p) {
        if (*p == a) return a;
        if (*p == b) return b;
    }
    return a;
}

void configure_bin(void)
{
    enable_widget(11005, DISABLED);
    enable_widget(11007, DISABLED);
    enable_widget(11008, DISABLED);
    enable_widget(11010, DISABLED);
    enable_widget(11013, DISABLED);
    enable_widget(11012, DISABLED);
    find_widget(BIN_ID)->bounds.h = bin_height;
    find_widget(11014)->bounds.h = panel_height;
    switch (mode) {
    case 0:
        clear_widget_flags(11005, DISABLED);
        set_widget_dirty(11005, 0, 2);
        break;
    case 1:
    case 8:
        clear_widget_flags(11007, DISABLED);
        set_widget_dirty(11007, 0, 2);
        bin_mode = 6;
        state_6716 = 6;
        break;
    case 2:
        clear_widget_flags(11008, DISABLED);
        clear_widget_flags(11010, DISABLED);
        set_widget_dirty(11008, 0, 2);
        set_widget_dirty(11010, 0, 2);
        find_widget(BIN_ID)->bounds.h = bin_height - 30;
        find_widget(11014)->bounds.h = panel_height - 30;
        reset_view(1);
        break;
    case 4:
        clear_widget_flags(11013, DISABLED);
        set_widget_dirty(11013, 0, 2);
        break;
    case 6:
        clear_widget_flags(11012, DISABLED);
        set_widget_dirty(11012, 0, 2);
        state_6716 = 6;
        break;
    }
    if (render_flags & 2) {
        clear_widget_flags(11009, DISABLED);
        enable_widget(11011, DISABLED);
    } else {
        clear_widget_flags(11011, DISABLED);
        enable_widget(11009, DISABLED);
    }
}

/* The round limit uses unsigned comparisons and a logical right shift. */
#define MAJORITY ((unsigned)match_length / 2 + 1)
#define REPLAY_ROUND() do { \
    end_run();              \
    draw_field(0);          \
    present_frame();        \
    action = RUN;           \
    run_machine();          \
} while (0)

void bin_event(int id)
{
    PartPtr p;
    Rect r;
    int result, previous;
    register int i, completed = 0;
    int old_turn = turn;

    switch (id) {
    case 11001:
        --bin_page;
        reset_view(0);
        break;
    case 11002:
        ++bin_page;
        reset_view(0);
        break;
    case 11009:
    case 11011:
        if (mode == 1 || mode == 6) {
            if (pick_background)
                pick_background = 0;
            else {
                if (render_flags & 2) {
                    for (i = 0; i < 2; i++) {
                        for (p = i ? head_b : head_a; p && !(p->flags3 & BACKGROUND); p = p->next)
                            ;
                        if (p) break;
                    }
                    if (p) {
                        render_flags &= ~2;
                        goto update_buttons;
                    }
                } else
                    render_flags |= 2;
                pick_background = 1;
            }
            reset_view(1);
        } else
            render_flags ^= 2;
update_buttons:
        if (render_flags & 2) {
            clear_widget_flags(11009, DISABLED);
            set_widget_dirty(11009, 0, 2);
            enable_widget(11011, DISABLED);
        } else {
            clear_widget_flags(11011, DISABLED);
            set_widget_dirty(11011, 0, 2);
            enable_widget(11009, DISABLED);
        }
        mark_screen(3);
        break;
    case 11004:
        menu_edit = !menu_edit;
        if (menu_edit) show_panel();
        else hide_panel();
        break;
    case 11010:
        timed_ticks = 0;
        break;
    case 11003:
        result = 0;
        action = RUN;
        hide_panel();
        draw_field(1);
        run_machine();
        if (action != WON || mode != 2) {
            if (mode == 1 || mode == 6 || mode == 8) {
                if (action == WON)
                    show_dialog(0, 31178, 31107, 0, 0);
            } else {
                while (action == WON) {
                    completed = 1;
                    reset_clip();
                    draw_widgets(11003);
                    use_clip();
                    r.x = r.y = 0;
                    r.w = port_right + 1;
                    r.h = port_bottom + 1;
                    redraw_rect(&r, 1);
                    present_frame();
                    update_mouse_bounds(0);
                    show_puzzle_solved();
                    if (action == RUN) {
                        end_run();
                        draw_field(0);
                        present_frame();
                        run_machine();
                        action = WON;
                    }
                }
            }
            end_run();
            if (menu_edit) show_panel();
            wait_release();
            draw_field(0);
            action = IDLE;
            if (completed && old_turn != turn) {
                mark_screen(1);
                show_puzzle_title();
                draw_field(0);
            }
            break;
        }
        timer_active = 0;
        if (player) score_b++;
        else score_a++;
        if (score_a + score_b < (unsigned)match_length &&
            MAJORITY > score_a && MAJORITY > score_b) {
            if (MAJORITY == score_a + 1) {
                while (!show_match_result(1)) REPLAY_ROUND();
                goto resume_timer;
            } else if (MAJORITY == score_b + 1) {
                while (!show_match_result(0)) REPLAY_ROUND();
resume_timer:
                end_run();
                timer_active = 1;
            } else {
                while (show_dialog(0, 31117, 31119, 31118, 0)) REPLAY_ROUND();
                goto resume_timer;
            }
        } else {
            player = score_b > (unsigned)score_a ? 1 : 0;
            while (show_dialog(0, 31120, 31119, 31121, 0)) REPLAY_ROUND();
            end_run();
            update_mouse_bounds(0);
            result = setup_match();
        }
        record_solution();
        if (result != 2) {
            round_index = 0;
            drag_a = drag_b = 0;
            timed_ticks = 0;
            previous = match_index;
            while (previous == match_index)
                match_index = random_word() % bin_size(5);
            load_level(next_puzzle(5), 2);
            if (menu_edit) show_panel();
            wait_release();
            mark_screen(1);
            show_puzzle_title();
            draw_field(0);
            action = IDLE;
        } else
            goto return_to_menu;
        break;
    case 11012:
        if (tool == 9 || (tool & 0x8000)) break;
        if (show_dialog(0, 31136, 31114, 31115, 0)) {
            reset_tutorial();
return_to_menu:
            mode = 7;
        } else
            draw_field(0);
        break;
    case 11007:
        /* Preserve the three short jumps to the shared exit at 080E.
           BCC otherwise folds them into the preceding conditions. */
        if (level_state && !modal_a && !modal_b && (head_b || head_a)) {
            if (!show_dialog(0, 31136, 31114, 31115, 0)) goto redraw;
            asm jmp short return_to_menu
        }
    case 11005:
    case 11008:
    case 11013:
        if (modal_a && modal_b) {
            asm jmp short return_to_menu
        }
        if (show_dialog(0, 31146, 31114, 31115, 0)) {
            asm jmp short return_to_menu
        }
redraw:
        draw_field(0);
        break;
    }
}

/* Build pages from the full catalog in edit modes, or groups of
   identical parts in the puzzle's stock list. */
void reset_view(int first)
{
    InventorySlot far *slot;
    PartPtr p, group;
    Bitmap far *bmp;
    WidgetPtr w;
    int y, space, height, page, index, catalog;
    register int count, type;

    w = find_widget(BIN_ID);
    if (!w) return;
    if (first) bin_page = 0;
    if (bin_target != -1) bin_page = -1;
    p = group = head_c;
    page = 0;
    catalog = mode == 1 || mode == 6;
    index = 0;
    do {
        bin_count = 0;
        slot = inventory_slots;
        y = w->bounds.y;
        space = w->bounds.h;
        while ((catalog ? inventory_order[index] != -1 : p != 0) &&
               space > 0 && bin_count < BIN_SLOTS) {
            if (catalog) {
                type = inventory_order[index];
                count = 1;
                index++;
            } else {
                type = p->type;
                count = 0;
                group = p;
                while (p && p->type == type) {
                    count += p != current_part ? 1 : 0;
                    p = p->next;
                }
            }
            if ((pick_background && !(part_types[type]->flags3 & BACKGROUND)) ||
                (!pick_background && (part_types[type]->flags3 & BACKGROUND)) ||
                (pick_background && !(render_flags & 4) && (part_types[type]->flags3 & 0x80)))
                count = 0;
            if (catalog) {
                switch (type) {
                case 33: if (!valentines) count = 0; break;
                case 65: if (!st_patricks) count = 0; break;
                case 32: if (!halloween) count = 0; break;
                case 34: if (!christmas) count = 0; break;
                }
            }
            if (count && (bmp = part_icon(type)) != 0) {
                slot->type = type;
                slot->count = count;
                slot->bounds.x = (w->bounds.w - bmp->width) / 2 + w->bounds.x;
                slot->bounds.y = y;
                slot->bounds.w = bmp->width;
                slot->bounds.h = bmp->height;
                slot++;
                bin_count++;
                height = bmp->height + 15;
                y += height;
                space -= height;
                if (bin_target == type && space >= 0) {
                    bin_page = page;
                    bin_target = -1;
                }
            }
        }
        /* Retry the last icon on the next page if it did not fit. */
        if (space < 0) {
            index--;
            bin_count--;
            slot--;
            space += height;
            p = group;
        }
        /* A negative page selects the last page. Scrolling past the
           last page restarts the scan at the first part. */
        if (bin_page < 0 && (catalog ? inventory_order[index] == -1 : p == 0))
            bin_page = page;
        else if (page != bin_page && (catalog ? inventory_order[index] == -1 : p == 0)) {
            bin_page = 0;
            page = -1;
            p = head_c;
            index = 0;
        }
        page++;
    } while (page - 1 != bin_page);
    bin_space = space;
    bin_target = -1;
    set_widget_dirty(BIN_ID, 0, 2);
}

int bin_input(WidgetPtr w, int event)
{
    InventorySlot far *slot;
    PartPtr part;
    Rect r;
    int remaining, cursor, catalog;
    register int found, type;

    if (!event || mode == 3) return 0;
    catalog = mode == 1 || mode == 6;
    found = 0;
    type = -1;
    part = 0;
    for (slot = inventory_slots, remaining = bin_count;
         remaining && !found; slot++, remaining--) {
        if (slot->bounds.x <= pointer_x && slot->bounds.x + slot->bounds.w > pointer_x &&
            slot->bounds.y <= pointer_y && slot->bounds.y + slot->bounds.h > pointer_y) {
            if (catalog) {
                type = slot->type;
                found = 1;
            } else {
                for (part = head_c; part && part->type != slot->type; part = part->next)
                    ;
                if (part) {
                    type = part->type;
                    found = 1;
                }
            }
        }
    }
    if (!can_pick_from_bin()) {
        part = 0;
        type = -1;
        found = 0;
        if (buttons & 6) {
            play_sound(3620, 0, 1, 1);
            process_sounds();
            show_dialog(0, 31153, 31107, 0, 600);
            draw_field(0);
        }
    } else if (tool & 0x8000) {
        part = 0;
        type = -1;
        found = 0;
    }
    cursor = found ? 4 : 0;
    if (tool == 9) {
        switch (current_part->type) {
        case 8: cursor = 5; break;
        case 10: cursor = 6; break;
        case 76: cursor = 38; break;
        }
    }
    cursor_mode(cursor, w->id);
    if (found && (buttons & 6)) {
        play_sound(3611, 0, 1, 1);
        process_sounds();
        if (catalog) {
            part = create_part(type);
            if (part) insert_part(part, &head_c, 0);
        }
        current_part = part;
        remember_bin_pick(part);
        if (current_part) {
            switch (current_part->type) {
            case 18: case 36: case 70: case 91:
            case 92: case 93: case 95: case 117:
                anim_bounds(part_anims[current_part->type], current_part->frame, &r);
                grab_x = r.w / 2 + r.x;
                grab_y = r.h / 2 + r.y;
                break;
            default:
                grab_x = current_part->size.x >> 1;
                grab_y = current_part->size.y >> 1;
            }
            current_part->saved_position.x = current_part->position.x = -100;
            current_part->saved_position.y = current_part->position.y = -100;
            tool = 9;
            reset_view(0);
            hide_panel();
            buttons = other_buttons = 0;
        }
    }
    return 0;
}

void draw_bin(WidgetPtr w)
{
    InventorySlot far *slot;
    Bitmap far *bmp;
    int y;
    char label[6];
    register int n, x;

    if (backdrop_active) return;
    port_enabled = 1;
    text_mode = 1;
    text_color = bin_text;
    pen_color = fill_color = bin_color;
    select_font(small_font);
    fill_box(w->bounds.x, w->bounds.y, w->bounds.w, w->bounds.h);
    for (slot = inventory_slots, n = bin_count; n; slot++, n--) {
        if ((bmp = part_icon(slot->type)) != 0)
            blit_bitmap(bmp, slot->bounds.x, slot->bounds.y, 0);
        if (mode != 1 && mode != 6) {
            sprintf(label, "%d", slot->count);
            x = (slot->bounds.w - measure_near_text(label)) / 2 + slot->bounds.x;
            y = slot->bounds.y + slot->bounds.h + 4;
            draw_near_text(label, x, y);
            draw_near_text(label, x + 1, y);
        }
    }
    select_font(-1);
}

int can_pick_from_bin(void)
{
    int allowed = 1;
    if (mode == 2 && drag_a) allowed = 0;
    return allowed;
}

void commit_bin_pick(PartPtr p)
{
    if (mode == 2 && !drag_a && p == drag_c) {
        drag_a = p;
        drag_c = 0;
    }
}

void remember_bin_pick(PartPtr p)
{
    if (mode == 2 && !drag_c)
        drag_c = p;
}

/* The ten sheets form one icon sequence. Type -1 releases them all. */
Bitmap far *part_icon(register int type)
{
    register int i;
    int count;
    char name[14];

    if (type == -1) {
        for (i = 0; i < 10; ++i) {
            free_bitmap(icon_banks[i]);
            icon_banks[i] = 0;
        }
        return 0;
    }
    if (!icon_banks[0]) {
        for (i = 0; i < 10; ++i) {
            sprintf(name, "icons%d.bmp", i + 1);
            icon_banks[i] = load_bitmap(name, bitmap_flags);
        }
    }
    for (i = 0; i < 10; ++i) {
        count = bitmap_count(icon_banks[i]);
        if (type < count) return get_bitmap(icon_banks[i], type);
        type -= count;
    }
    return get_bitmap(icon_banks[0], 0);
}

void bin_shortcut(void)
{
    if (mode != 1 && mode != 6) return;
    bin_target = -1;
    if (!pick_background) {
        switch (toupper(key_code)) {
        case 'B': bin_target = 0; break;
        case 'W': bin_target = 125; break;
        case 'P': bin_target = 46; break;
        case 'I': bin_target = 101; break;
        case 'A': bin_target = 105; break;
        case 'O': bin_target = 119; break;
        case 'R': bin_target = 10; break;
        case 'F': bin_target = 138; break;
        case 'E': bin_target = 107; break;
        case 'L': case 'S': case 'Z': bin_target = 92; break;
        case 'M': bin_target = 6; break;
        case 'C': bin_target = 12; break;
        case 'G': bin_target = 14; break;
        }
    } else {
        switch (toupper(key_code)) {
        case 'H': bin_target = 268; break;
        case 'W': bin_target = 206; break;
        case 'S': bin_target = 168; break;
        case 'C': bin_target = 133; break;
        case 'O': bin_target = 110; break;
        case 'B': bin_target = 127; break;
        }
    }
    if (bin_target != -1) reset_view(0);
}
