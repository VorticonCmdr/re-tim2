/* Overlay 61. Programmable part settings and live preview. */
#include "progpart.h"
#include "iface.h"
#include "sim.h"
#include "help.h"

#define PROGRAM_BOX 24000
#define PREVIEW 24001
#define PREVIOUS 24002
#define NEXT_CHOICE 24003
#define ACCEPT 24004
#define HELP 24079
#define CHOICE_STRINGS 11000
#define CANCEL_ID 65124U

#define MASS_TRACK 24054
#define MASS_KNOB 24064
#define BOUNCE_TRACK 24045
#define BOUNCE_KNOB 24062
#define DENSITY_TRACK 24036
#define DENSITY_KNOB 24063
#define FRICTION_TRACK 24076
#define FRICTION_KNOB 24077
#define FRAME_TRACK 24066
#define FRAME_KNOB 24073

/* Type 87 keeps its material properties in the four-word block
   copied by copy_part. Mass is stored in the part itself. */
typedef struct Material {
    int density, bounce, friction, acceleration;
} Material;

extern TextBox far choice_box;
extern PartChoice far part_choices[MAX_CHOICES];
extern int level_state, skip_marks, mouse_x;
extern int choice_offset, choice_result, choice_valid, choice_frame, choice_start;
extern unsigned choice_index, choice_count;
extern int choice_anim, choice_font, choice_type, choice_color, choice_char;
extern int mass_step, bounce_step, density_step, friction_step, shot_count, frame_step;
extern PartPtr choice_part;

void select_default_cursor(void);
int sprintf(char *, const char *, ...);
int load_animation(char *);
void free_animation(int);
void run_dialog(int *, void (*)(unsigned), int);
void close_dialog(int, int, WidgetPtr);
void update_mouse_bounds(int);
void release_strings(unsigned);
int far_number(Text);
unsigned far_length(const char far *);
int layout_text(Box, TextLayout far *, int);
void draw_text_box(Box);
void video_line(int, int, int, int);
int overlaps_part(PartPtr);
void ov64_70(PartPtr);

void program_event(unsigned);
void init_choices(PartPtr);
void apply_choice(PartPtr);
int update_choice(WidgetPtr, int);
void draw_choice(WidgetPtr);
int choice_slider(WidgetPtr, int);

unsigned char choice_colors[] = {
    0x1c, 0x41, 0x01, 0x90, 0x19, 0x09, 0x39, 0x83, 0x03, 0x37, 0xb3,
    0xb7, 0x0b, 0xbf, 0x23, 0xab, 0xa3, 0x72, 0x02, 0x2a, 0x0a, 0xaf,
    0xa7, 0x28, 0x62, 0x6a, 0xae, 0xbe, 0xef, 0x0e, 0x6e, 0x76, 0x06,
    0x0c, 0x4c, 0x04, 0x0d, 0x40, 0x05, 0x08, 0x63, 0x07, 0x7f, 0x0f
};
unsigned char choice_chars[] =
    "@!?$#*&+-=/\"',.: 0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz"
    "\xa0\x85\x83\x8e\x84\x80\x87\x82\x8a\x88\xa1\x8d\x8c\x8b\xa5"
    "\xa4\xa7\xa2\x95\x93\x99\x94\xe1\xa3\x97\x96\x9a\x81\xad\xa8";
int friction_steps[] = {0, 8, 12, 16, 24, 34, 46, 60, 78, 98, 128};
int bounce_steps[] = {0, 64, 96, 128, 144, 160, 192, 224, 256, 302, 396};
int density_steps[] = {1, 250, 750, 1100, 1200, 1500, 1800, 3000, 6000, 9000, 11000};
int mass_steps[] = {1, 2, 6, 10, 21, 50, 121, 151, 201, 1801, 28000};

void program_part(PartPtr p)
{
    char name[13];
    int order[] = {ACCEPT, PREVIOUS, NEXT_CHOICE, 24056, 24057, 24047, 24048,
                   24038, 24039, 24075, 24078, 24067, 24068, HELP, 0};

    if (!p) return;
    choice_type = p->type;
    choice_part = p;
    select_default_cursor();
    sprintf(name, "PROG%d.ITF", choice_type);
    if (!load_interface(name, 0)) return;
    widget_order(ACCEPT, ACCEPT, order);
    choice_anim = load_animation("PROGPART.ANM");
    choice_font = load_font("RMN8_40.FNT");
    bind_widget(PREVIEW, update_choice, draw_choice);
    bind_widget(MASS_TRACK, choice_slider, 0);
    bind_widget(MASS_KNOB, choice_slider, 0);
    bind_widget(BOUNCE_TRACK, choice_slider, 0);
    bind_widget(BOUNCE_KNOB, choice_slider, 0);
    bind_widget(DENSITY_TRACK, choice_slider, 0);
    bind_widget(DENSITY_KNOB, choice_slider, 0);
    bind_widget(FRICTION_TRACK, choice_slider, 0);
    bind_widget(FRICTION_KNOB, choice_slider, 0);
    bind_widget(FRAME_TRACK, choice_slider, 0);
    bind_widget(FRAME_KNOB, choice_slider, 0);
    enable_widget(PREVIEW, ALWAYS_CALL);
    enable_widget(HELP, 0x8000);
    string_table(CHOICE_STRINGS, "PROGPART.RES", 0);
    init_choices(p);
    if (p == current_part) current_part = 0;
    draw_field(PROGRAM_BOX);
    run_dialog(&choice_result, program_event, level_number);
    if ((unsigned)choice_result != CANCEL_ID) apply_choice(p);
    ov64_70(p);
    close_dialog(PROGRAM_BOX, 1, 0);
    unload_interface(0, level_number);
    release_strings(CHOICE_STRINGS);
    free_font(choice_font);
    free_animation(choice_anim);
}

#define SLIDER_BUTTONS(down, up, value, limit, knob) \
    case down: \
        if (value) { \
            value--; \
            choice_slider(find_widget(knob), 2); \
        } \
        break; \
    case up: \
        if (value < limit) { \
            value++; \
            choice_slider(find_widget(knob), 2); \
        } \
        break

void program_event(unsigned id)
{
    switch (id) {
    case CANCEL_ID:
        choice_result = CANCEL_ID;
        break;
    case PREVIOUS:
        switch (choice_type) {
        default:
            if (!choice_index) goto last_choice;
            choice_index--;
            goto preview;
        case 27:
            if (shot_count < 99) {
                shot_count++;
                set_widget_dirty(PREVIEW, 0, 2);
            }
            break;
        case 136:
            if (choice_char > 0) {
                choice_char--;
                set_widget_dirty(PREVIEW, 0, 2);
            }
            break;
        case 127:
            if (choice_color > 0) choice_color--;
            else choice_color = 43;
            set_widget_dirty(PREVIEW, 0, 2);
            break;
last_choice:
            while (choice_index < 15 && part_choices[choice_index + 1].frame != -1)
                choice_index++;
            goto preview;
        }
        break;
    case NEXT_CHOICE:
        switch (choice_type) {
        default:
            if (choice_index >= 15 || part_choices[choice_index + 1].frame == -1)
                goto first_choice;
            choice_index++;
            goto preview;
        case 27:
            if (shot_count) {
                shot_count--;
                set_widget_dirty(PREVIEW, 0, 2);
            }
            break;
        case 136:
            if (choice_char < 108) {
                choice_char++;
                set_widget_dirty(PREVIEW, 0, 2);
            }
            break;
        case 127:
            if (choice_color < 43) choice_color++;
            else choice_color = 0;
            set_widget_dirty(PREVIEW, 0, 2);
            break;
first_choice:
            choice_index = 0;
preview:
            update_choice(0, 0);
            break;
        }
        break;
    SLIDER_BUTTONS(24056, 24057, mass_step, 10, MASS_KNOB);
    SLIDER_BUTTONS(24047, 24048, bounce_step, 10, BOUNCE_KNOB);
    SLIDER_BUTTONS(24038, 24039, density_step, 10, DENSITY_KNOB);
    SLIDER_BUTTONS(24075, 24078, friction_step, 10, FRICTION_KNOB);
    SLIDER_BUTTONS(24067, 24068, frame_step, 5, FRAME_KNOB);
    case ACCEPT:
        if (choice_valid) choice_result = 1;
        else {
            update_mouse_bounds(PROGRAM_BOX);
            if (choice_type == 71) show_dialog(0, 31342, 31344, 0, 0);
            else if (choice_type == 4) show_dialog(0, 31343, 31344, 0, 0);
            draw_field(PROGRAM_BOX);
        }
        break;
    case HELP:
        update_mouse_bounds(PROGRAM_BOX);
        show_help(PROGRAM_BOX);
        draw_field(PROGRAM_BOX);
        break;
    }
}

void init_choices(PartPtr p)
{
    register int i;
    register Material *material;
    Text line, label;
    PartChoice far *choice;
    int type, count;

    for (i = 0; i < MAX_CHOICES; i++) part_choices[i].frame = -1;
    i = 1;
    count = 0;
    choice_index = 0;
    choice_valid = 1;
    choice = part_choices;
    /* Each row starts with three four-byte fields. Only rows with
       text after those fields keep a string index for the label. */
    while (count < MAX_CHOICES && (line = get_string(CHOICE_STRINGS + i)) != 0) {
        type = far_number(line);
        if (type == choice_type) {
            label = line + 12;
            while (*label && (unsigned char)*label <= ' ') label++;
            choice->frame = anim_start(part_anims[type], far_number(line + 4));
            choice->preview_tag = far_number(line + 8);
            choice->label = *label ? i : 0;
            if (p->saved_frame == choice->frame) choice_index = count;
            count++;
            choice++;
        }
        i++;
    }
    switch (choice_type) {
    case 27:
        shot_count = p->span_a[0];
        break;
    /* The original assumes the saved character or color is present
       and checks the index only after finding a match. */
    case 136:
        for (choice_char = 0; choice_chars[choice_char] != p->span_a[0]; choice_char++)
            ;
        if (choice_char >= 109) choice_char = 0;
        break;
    case 127:
        for (choice_color = 0; choice_colors[choice_color] != p->span_a[0]; choice_color++)
            ;
        if (choice_color >= 43) choice_color = 0;
        break;
    case 87:
        material = p->connection.aux;
        for (mass_step = 0; mass_step < 10; mass_step++)
            if (p->mass <= mass_steps[mass_step]) break;
        for (bounce_step = 0; bounce_step < 10; bounce_step++)
            if (bounce_steps[bounce_step] >= material->bounce) break;
        for (density_step = 0; density_step < 10; density_step++)
            if (density_steps[density_step] >= material->density) break;
        for (friction_step = 0; friction_step < 10; friction_step++)
            if (friction_steps[friction_step] >= material->friction) break;
        break;
    case 108:
        frame_step = 5 - choice_index;
        break;
    }
    update_choice(0, 0);
    update_choice(find_widget(PREVIEW), 0);
    choice_slider(find_widget(MASS_KNOB), 2);
    choice_slider(find_widget(BOUNCE_KNOB), 2);
    choice_slider(find_widget(DENSITY_KNOB), 2);
    choice_slider(find_widget(FRICTION_KNOB), 2);
    choice_slider(find_widget(FRAME_KNOB), 2);
}

void apply_choice(PartPtr p)
{
    register Material *material;

    switch (choice_type) {
    case 27:
        p->span_a[0] = shot_count;
        break;
    case 136:
        p->span_a[0] = choice_chars[choice_char];
        break;
    case 127:
        p->span_a[0] = choice_colors[choice_color];
        break;
    case 87:
        material = p->connection.aux;
        material->friction = friction_steps[friction_step];
        material->bounce = bounce_steps[bounce_step];
        material->density = density_steps[density_step];
        p->mass = mass_steps[mass_step];
        /* Fall through to the frame selection. */
    default:
        if (part_choices[choice_index].frame == p->frame) return;
        p->frame = part_choices[choice_index].frame;
        p->saved_frame = p->frame;
        break;
    }
    part_types[choice_type]->reset(p);
    finish_part(p);
    level_state = 1;
}

int update_choice(WidgetPtr w, int event)
{
    int start, tag;
    register int i;

    (void)event;
    if (!w) {
        tag = part_choices[choice_index].preview_tag;
        choice_start = anim_start(choice_anim, tag);
        choice_frame = 0;
        choice_count = 1;
        start = choice_start;
        while (!frame_end(choice_anim, start + choice_count)) choice_count++;
        set_widget_dirty(PREVIEW, 0, 2);
        /* These two parts change shape. Test the new frame in place
           with redraw marking suspended. */
        if (choice_type == 71 || choice_type == 4) {
            skip_marks = 1;
            apply_choice(choice_part);
            choice_valid = !overlaps_part(choice_part);
            skip_marks = 0;
        }
    } else {
        if (++choice_frame >= choice_count) choice_frame = 0;
        if (choice_count > 2) w->dirty = 2;
    }
    if (choice_type == 136 && key_code) {
        for (i = 0; i < 110; i++) {
            if (choice_chars[i] == key_code) {
                choice_char = i;
                w->dirty = 2;
                break;
            }
        }
    }
    return 0;
}

void draw_choice(WidgetPtr w)
{
    int x, y, frame;
    char text[10];

    if (!w || (w->flags & DISABLED)) return;
    port_left = w->bounds.x;
    port_right = w->bounds.x + w->bounds.w - 1;
    port_top = w->bounds.y + 6;
    port_bottom = w->bounds.y + w->bounds.h - 2;
    if (choice_type == 27 || choice_type == 136) {
        if (choice_type == 27) sprintf(text, "%d", shot_count);
        else sprintf(text, "%c", choice_chars[choice_char]);
        pen_color = fill_color = 0;
        fill_style = 1;
        fill_box(w->bounds.x + 6, w->bounds.y + 5, w->bounds.w - 10, w->bounds.h - 6);
        choice_box.text = text;
        choice_box.limit = far_length(text) + 1;
        choice_box.x = w->bounds.x + 2;
        choice_box.y = w->bounds.y + 1;
        choice_box.w = w->bounds.w;
        choice_box.h = w->bounds.h;
        choice_box.font = choice_font;
        choice_box.style = 0;
        choice_box.flags = CENTER_X | CENTER_Y;
        choice_box.color = 15;
        layout_text(&choice_box, 0, 1);
        draw_text_box(&choice_box);
        select_font(-1);
    } else if (choice_type == 127) {
        pen_color = fill_color = choice_colors[choice_color];
        fill_style = 1;
        fill_box(w->bounds.x + 6, w->bounds.y + 6, w->bounds.w - 10, w->bounds.h - 7);
    } else {
        x = w->bounds.x + w->bounds.w / 2 - 148;
        y = w->bounds.y + w->bounds.h / 2 - 93;
        frame = (choice_frame >= 0 ? choice_frame : 0) + choice_start;
        draw_anim(choice_anim, frame, x, y, 0);
    }
    if (!choice_valid) {
        pen_color = 0;
        video_line(w->bounds.x + 7, w->bounds.y + 8,
                   w->bounds.x + w->bounds.w - 6, w->bounds.y + w->bounds.h - 3);
        video_line(w->bounds.x + 7, w->bounds.y + w->bounds.h - 3,
                   w->bounds.x + w->bounds.w - 6, w->bounds.y + 8);
        pen_color = 12;
        video_line(w->bounds.x + 7, w->bounds.y + 7,
                   w->bounds.x + w->bounds.w - 6, w->bounds.y + w->bounds.h - 4);
        video_line(w->bounds.x + 7, w->bounds.y + w->bounds.h - 4,
                   w->bounds.x + w->bounds.w - 6, w->bounds.y + 7);
    }
    reset_clip();
}

int choice_slider(WidgetPtr w, int event)
{
    WidgetPtr knob, track;
    int limit, knob_id, track_id, travel, changes_frame = 0;
    register int *value;
    register int x;

    if (!w) return 0;
    /* Keep comparisons in AX until the jump table for 24066..24077.
       Each JA reuses the flags from the preceding equality test. */
    _AX = w->id;
    if (_AX == MASS_KNOB) goto mass;
    asm ja upper
    if (_AX == MASS_TRACK) goto mass;
    asm ja middle
    switch (_AX) {
    case DENSITY_TRACK: goto density;
    case BOUNCE_TRACK: goto bounce;
    default: return 0;
    }
middle:
    switch (_AX) {
    case BOUNCE_KNOB: goto bounce;
    case DENSITY_KNOB: goto density;
    default: return 0;
    }
upper:
    switch (_AX -= FRAME_TRACK) {
mass:
        value = &mass_step;
        knob_id = MASS_KNOB;
        track_id = MASS_TRACK;
        limit = 10;
        break;
bounce:
        value = &bounce_step;
        knob_id = BOUNCE_KNOB;
        track_id = BOUNCE_TRACK;
        limit = 10;
        break;
density:
        value = &density_step;
        knob_id = DENSITY_KNOB;
        track_id = DENSITY_TRACK;
        limit = 10;
        break;
    case FRICTION_TRACK - FRAME_TRACK: case FRICTION_KNOB - FRAME_TRACK:
        value = &friction_step;
        knob_id = FRICTION_KNOB;
        track_id = FRICTION_TRACK;
        limit = 10;
        break;
    case 0: case FRAME_KNOB - FRAME_TRACK:
        value = &frame_step;
        knob_id = FRAME_KNOB;
        track_id = FRAME_TRACK;
        limit = 5;
        changes_frame = 1;
        break;
    default:
        return 0;
    }
    if ((knob = find_widget(knob_id)) == 0 || (track = find_widget(track_id)) == 0)
        return 0;
    travel = track->bounds.w - knob->bounds.w - 10;
    if (event == 2) {
        redraw_rect(&knob->bounds, 1);
        redraw_rect(&knob->bounds, 2);
        knob->bounds.x = track->bounds.x + (unsigned long)*value * travel / limit;
        knob->dirty = 2;
        track->dirty = 2;
        if (changes_frame) {
            choice_index = 5 - frame_step;
            update_choice(0, 0);
        }
        return 0;
    }
    if (knob != capture) {
        choice_offset = w == track ? knob->bounds.w / 2 : mouse_x - knob->bounds.x;
        capture = knob;
    }
    x = (!buttons ? mouse_x : pointer_x) - choice_offset;
    if (track->bounds.x > x) x = track->bounds.x;
    if (track->bounds.x + travel < x) x = track->bounds.x + travel;
    /* Read the knob center and snap its left edge to the selected step. */
    *value = (long)(x - track->bounds.x + knob->bounds.w / 2) * limit / travel;
    x = track->bounds.x + (unsigned long)*value * travel / limit;
    if (knob->bounds.x != x) {
        redraw_rect(&knob->bounds, 1);
        redraw_rect(&knob->bounds, 2);
        knob->bounds.x = x;
        knob->dirty = 2;
        track->dirty = 2;
    }
    if (changes_frame) {
        choice_index = 5 - frame_step;
        update_choice(0, 0);
    }
    if (!buttons) {
        capture = 0;
        return NOTIFY;
    }
    return STOP_DISPATCH;
}
