/* 3908:000A. The type list precedes the widget records so the whole
   interface can be allocated as one block before reading any widget. */
#include "iface.h"

extern unsigned far widget_type_count;
extern WidgetClass far widget_types[];
extern unsigned interface_version;
extern int bitmap_error, interface_count;
int open_bank(char *);
void close_bank(int);
long find_chunk(int, char *, int);
signed char read_i8(int);
unsigned read_u16(int);
int read_i16(int);
unsigned read_string(int, char far *, unsigned);
int load_animation(char *);
void free_animation(int);
void far *allocate(unsigned long, int, int);
void deallocate(void far *);

int load_interface(char *name, int index)
{
    WidgetPtr w, first;
    WidgetAnim far *anim;
    int handle;
    char far *data;
    unsigned count, bytes, type, tag;
    int frame, animated;
    char path[80];
    register int file;
    register unsigned i;

    if ((file = open_bank(name)) == 0) {
        bitmap_error = 2;
        return 0;
    }
    if (find_chunk(file, "ITF:", index) == -1L ||
        read_i8(file) != 'T' || read_i8(file) != 'B') {
        bitmap_error = 4;
        close_bank(file);
        return 0;
    }
    interface_version = read_u16(file);
    read_string(file, path, 80);
    count = read_u16(file);
    if (interface_version > 1103) {
        close_bank(file);
        return 0;
    }
    handle = load_animation(path);
    bytes = count * sizeof(Widget);
    for (i = count; i; i--) {
        type = read_u16(file);
        if (widget_type_count <= type) {
            bitmap_error = 17;
            close_bank(file);
            free_animation(handle);
            return 0;
        }
        bytes += widget_types[type].size;
    }
    data = allocate(bytes, 11, 1);
    if (!data) {
        close_bank(file);
        free_animation(handle);
        return 0;
    }
    level_number += 100;
    first = (WidgetPtr)data;
    for (i = count; i; i--) {
        w = (WidgetPtr)data;
        w->type = read_u16(file);
        w->id = read_u16(file);
        w->cursor = read_u16(file);
        w->bounds.x = read_u16(file);
        w->bounds.y = read_u16(file);
        w->bounds.w = read_u16(file);
        w->bounds.h = read_u16(file);
        w->group = level_number;
        w->draw = widget_types[w->type].draw;
        w->callback = widget_types[w->type].callback;
        w->dirty = 2;
        if (!w->cursor) w->cursor = -3;
        anim = ANIM(w);
        animated = interface_version >= 1103 ? read_u16(file) : 1;
        tag = read_u16(file);
        anim->animation = 0;
        anim->start = tag == 0xffff ? 0 : tag;
        if (tag && handle && animated) {
            frame = anim_start(handle, tag);
            anim->start = frame;
            anim->animation = handle;
            anim->count = 1;
            while (!frame_end(handle, ++frame)) anim->count++;
        }
        if (interface_version >= 1102) {
            anim->x = read_i16(file);
            anim->y = read_i16(file);
        } else {
            anim->x = -w->bounds.x;
            anim->y = -w->bounds.y;
        }
        if (widget_types[w->type].load) widget_types[w->type].load(w, file);
        data += widget_types[w->type].size + sizeof(Widget);
        w->prev = (WidgetPtr)data;
    }
    w->prev = 0;
    close_bank(file);
    first->flags |= 2;
    add_widget(first);
    interface_count++;
    return level_number;
}

int unload_interface(int id, unsigned group)
{
    WidgetPtr list, p;
    WidgetAnim far *anim;
    register int handle;
    if (!group) {
        list = find_widget(id);
        if (!list) return 0;
        group = list->group;
    }
    list = remove_widget(0, group);
    if (!list) return 0;
    p = list;
    handle = 0;
    while (p && !handle) {
        anim = ANIM(p);
        handle = anim->animation;
        if (handle) free_animation(handle);
        p = p->prev;
    }
    /* Only the first widget in each allocation has flag 2. */
    p = find_group(list, 0, 2);
    while ((list = p) != 0) {
        p = list->sibling;
        deallocate(list);
        interface_count--;
    }
    if (group == level_number) level_number -= 100;
    return 1;
}

/* Mode zero visits the group. Recursive calls with -1 keep the
   accumulated bounds across successive widgets. */
int widget_bounds(int id, int mode, Rect far *r)
{
    WidgetPtr w;
    WidgetAnim far *anim;
    int handle;
    Rect box;
    if (!r) return 0;
    if (mode != -1) {
        r->x = r->y = 0;
        r->w = r->h = 0;
    }
    w = find_widget(id);
    if (!w) return 0;
    if (!mode) {
        w = next_widget(0, w->group);
        while (w) {
            widget_bounds(w->id, -1, r);
            w = next_widget(w->id, w->group);
        }
    } else {
        anim = ANIM(w);
        handle = anim->animation;
        if (!handle) return 0;
        box.x = box.y = box.w = box.h = 0;
        anim_bounds(handle, anim->start + anim->frame, &box);
        if (box.w && box.h) {
            box.x += w->bounds.x + anim->x;
            box.y += w->bounds.y + anim->y;
            if (!r->w || !r->h) {
                r->x = box.x;
                r->y = box.y;
                r->w = box.w;
                r->h = box.h;
            }
            if (r->x > box.x) {
                r->w += r->x - box.x;
                r->x = box.x;
            }
            if (r->y > box.y) {
                r->h += r->y - box.y;
                r->y = box.y;
            }
            if (r->w + r->x < box.x + box.w) r->w = box.x + box.w - r->x;
            if (r->y + r->h < box.y + box.h) r->h = box.y + box.h - r->y;
        }
    }
    return 1;
}

int set_widget_frame(int id, int start)
{
    WidgetPtr w = find_widget(id);
    if (w) ANIM(w)->start = start;
    return w ? 1 : 0;
}

void draw_widget_frame(WidgetPtr w)
{
    WidgetAnim far *anim = ANIM(w);
    int frame;
    register int handle = anim->animation;
    if (handle && anim->count && !(w->flags & DISABLED)) {
        frame = anim->start + anim->frame;
        draw_anim(handle, frame, w->bounds.x + anim->x, w->bounds.y + anim->y, 0);
    }
}
