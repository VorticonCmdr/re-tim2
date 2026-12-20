/* 3908:0958. Edit widgets switch style when they acquire capture. */
#include "iface.h"

/* This module accesses the loader's DGROUP variable through ES. */
extern unsigned far interface_version;
extern EditState far edit_state;
int read_i16(int);
unsigned far_length(const char far *);
int insert_char(Text, char);
int delete_char(Text);
Text next_word(Text);
Text previous_word(Text, Text);
void draw_text_box(Box);
void draw_caret(Box, Text, int);
int layout_text(Box, TextLayout far *, int);
Text text_at_point(Box, int, int);
int full_line_count(Box);

void init_edit(WidgetPtr w, register int file)
{
    EditWidget far *edit = EDIT(w);
    edit->box.x = w->bounds.x;
    edit->box.y = w->bounds.y;
    edit->box.w = w->bounds.w;
    edit->box.h = w->bounds.h;
    if (edit->anim.count > 3) edit->anim.frame = 3;
    if (!file || interface_version <= 1100) {
        edit->box.color = 15;
        edit->box.text = "00000";
        edit->box.limit = far_length(edit->box.text) + 1;
        edit->box.flags |= CENTER_Y;
    } else {
        edit->active_style = read_i16(file);
        edit->active_color = read_i16(file);
        edit->box.style = read_i16(file);
        edit->box.x = read_i16(file);
        edit->box.y = read_i16(file);
        edit->box.w = read_i16(file);
        edit->box.h = read_i16(file);
        edit->box.flags = read_i16(file);
        edit->box.color = read_i16(file);
    }
}

#define KEY ((unsigned)key_code)
#define UPPER (KEY >= 'A' && KEY <= 'Z')
#define LOWER (KEY >= 'a' && KEY <= 'z')
#define NUMBER ((KEY >= '0' && KEY <= '9') || KEY == '-')
#define LETTER (UPPER || LOWER)
#define FILENAME (NUMBER || LETTER || KEY == '.' || KEY == '_')
#define PATHNAME (FILENAME || KEY == '\\' || KEY == ':')

int edit_event(WidgetPtr w, int event)
{
    EditWidget far *edit = EDIT(w);
    Box box = &edit->box;
    Text pos;
    int changed;
    unsigned lines;
    int direction;
    TextRect r;
    TextLayout layout;
    register unsigned flags;
    register int move;

    if (!box->text) return 0;
    if (event == 2) {
        w->dirty = 2;
        capture = 0;
        box->font = edit_state.saved_font;
        box->color = edit_state.saved_color;
        box->style = edit_state.saved_style;
        return NOTIFY;
    }
    if ((buttons & 6) || event == 3) {
        if (!event) return edit_event(w, 2);
        if (capture != w) {
            edit_state.saved_font = box->font;
            edit_state.saved_color = box->color;
            edit_state.saved_style = box->style;
            box->font = edit->active_font;
            box->color = edit->active_color;
            box->style = edit->active_style;
            edit_state.pos = 0;
            edit_state.update[0] = 2;
            layout_text(box, 0, 1);
            capture = w;
        }
        edit_state.old_pos = edit_state.pos;
        if (event == 3) {
            edit_state.pos = pos = edit->box.text;
            if (far_length(pos) >= caret_limit) edit_state.pos += caret_limit;
            else edit_state.pos += far_length(pos);
        } else edit_state.pos = text_at_point(box, pointer_x, pointer_y);
        caret_bounds(box, edit_state.pos, &r);
        edit_state.caret_x = r.x;
        edit_state.caret_y = r.y;
        edit_state.caret_height = r.h;
        edit_state.caret_update = 2;
        w->dirty = 2;
    }
    if (capture != w) return 0;
    if (edit->anim.count > 3) {
        if (++edit->anim.frame >= edit->anim.count) edit->anim.frame = 3;
        w->dirty = 2;
    }
    changed = 0;
    move = 1;
    pos = edit_state.pos;
    direction = 0;
    switch ((unsigned)scan_code) {
    case 15:                        /* Tab */
    case 28:                        /* Enter */
        w->dirty = 2;
        box->font = edit_state.saved_font;
        box->color = edit_state.saved_color;
        box->style = edit_state.saved_style;
        capture = 0;
        return NOTIFY;
    case 71:                        /* Home, Page Up */
    case 73:
        pos = box->text;
        break;
    case 79:                        /* End, Page Down */
    case 81:
        pos = box->text + far_length(box->text);
        break;
    case 72:                        /* Up */
        edit_state.caret_y--;
        goto vertical;
    case 80:                        /* Down */
        edit_state.caret_y += edit_state.caret_height;
vertical:
        pos = text_at_point(box, edit_state.caret_x, edit_state.caret_y);
        move = -1;
        break;
    case 75:                        /* Left */
        if (modifiers & 1) pos = previous_word(box->text, pos);
        else if (box->text < pos) {
            pos--;
            direction = -1;
        }
        break;
    case 77:                        /* Right */
        if (modifiers & 1) pos = next_word(pos);
        else if (*pos) {
            pos++;
            direction = 1;
        }
        break;
    case 14:                        /* Backspace */
        if (modifiers & 1) {
            while (delete_char(box->text)) ;
            edit_state.pos = pos = box->text;
            goto deleted;
        }
        if (box->text >= pos) break;
        pos--;
        edit_state.pos = pos;
        /* fall through */
    case 83:                        /* Delete */
        delete_char(pos);
deleted:
        layout_text(box, 0, 1);
        edit_state.update[1] = 2;
        w->dirty = 2;
        changed = 1;
        break;
    default:
        move = 0;
        if (KEY >= ' ' && far_length(box->text) + 1 < box->limit) {
            flags = box->flags;
            if (flags & 4) key_code = LOWER ? KEY - 32 : KEY;
            else if (flags & 8) key_code = UPPER ? KEY + 32 : KEY;
            if ((flags & 0xf0) &&
                !((flags & 0x10) && NUMBER) &&
                !((flags & 0x20) && LETTER) &&
                !((flags & 0x40) && FILENAME) &&
                !((flags & 0x80) && PATHNAME))
                key_code = 0;
            if (key_code == '-' && (flags & 0x10) &&
                (box->text != pos || *box->text == '-')) key_code = 0;
            if (!key_code) break;
            insert_char(pos, key_code);
            pos++;
            edit_state.update[1] = 2;
            w->dirty = 2;
            move = 1;
            changed = 1;
            lines = full_line_count(box);
            layout_text(box, &layout, 0);
            /* Undo an insertion which pushes the caret outside the box,
               allowing a single space at a word wrap. */
            if (box->w < layout.width || (unsigned)layout.count < lines ||
                caret_bounds(box, pos, &r) == 2 ||
                (box->x == r.x && key_code == ' ') ||
                box->x + box->w <= r.x || box->y + box->h <= r.y) {
                if ((unsigned)layout.count >= lines && box->text + 1 < pos &&
                    pos[-1] == ' ' && pos[-2] != ' ' && box->y + box->h >= r.y + r.h)
                    direction = 1;
                else {
                    pos--;
                    delete_char(pos);
                    layout_text(box, 0, 1);
                }
            }
        }
    }
    if (move) {
        if (caret_bounds(box, pos, &r) == 2) {
            if (direction == -1) {
                while (box->text < pos && (unsigned char)pos[-1] <= ' ') pos--;
            } else {
                while (*pos && (unsigned char)*pos <= ' ') pos++;
            }
            caret_bounds(box, pos, &r);
        }
        while (box->text < pos &&
               (box->x + box->w <= r.x || box->y + box->h < r.y + r.h)) {
            pos--;
            caret_bounds(box, pos, &r);
        }
        edit_state.caret_y = r.y;
        edit_state.caret_height = r.h;
        if (move > 0) edit_state.caret_x = r.x;
    }
    if (edit_state.pos != pos) {
        edit_state.old_pos = edit_state.pos;
        edit_state.pos = pos;
        edit_state.caret_update = 2;
        w->dirty = 2;
    }
    if (changed && (box->flags & 1)) return NOTIFY;
    return STOP_DISPATCH;
}

#define DRAW_FRAME(n) draw_anim(handle, n, w->bounds.x + edit->anim.x, \
                                w->bounds.y + edit->anim.y, 0)

void draw_edit(WidgetPtr w)
{
    EditWidget far *edit = EDIT(w);
    Box box = &edit->box;
    register int handle = edit->anim.animation;
    register int start = edit->anim.start;
    if (capture != w) {
        DRAW_FRAME(start);
        draw_text_box(&edit->box);
    } else {
        if (edit_state.update[0]) {
            DRAW_FRAME(start + 1);
            draw_text_box(&edit->box);
            edit_state.update[0]--;
            if (edit_state.update[1]) edit_state.update[1]--;
        } else if (edit_state.update[1]) {
            DRAW_FRAME(start + 2);
            draw_text_box(&edit->box);
            edit_state.update[1]--;
        }
        if (edit->anim.frame > 3) DRAW_FRAME(edit->anim.frame + start);
        if (edit_state.caret_update) draw_caret(box, edit_state.old_pos, 2);
        draw_caret(box, edit_state.pos, 0);
    }
}

Text get_edit_text(int id)
{
    WidgetPtr w = find_widget(id);
    if (!w || w->type != EDIT_WIDGET) return 0;
    return EDIT(w)->box.text;
}

int set_edit_text(int id, Text text, unsigned limit)
{
    WidgetPtr w = find_widget(id);
    EditWidget far *edit;
    if (!w || w->type != EDIT_WIDGET) return 0;
    edit = EDIT(w);
    edit->box.text = text;
    edit->box.limit = limit;
    w->dirty = 2;
    return 1;
}

int set_edit_font(int id, int font)
{
    WidgetPtr w = find_widget(id);
    if (!w || w->type != EDIT_WIDGET) return 0;
    EDIT(w)->active_font = font;
    EDIT(w)->box.font = font;
    return 1;
}
