/* 33D1:085A. Register a font by name and defer loading until selection. */
#include "text.h"
extern int active_font, bitmap_error;
int find_resource(char far *);
int resource_refs(int, int);
unsigned resource_index(int);
void set_resource_index(int, unsigned);
int reclaim_memory(void);
int open_output(char *, char *);
int close_output(int);
int read_font(char *);
void use_font(int);
void discard_font(int);
int font_slot_height(int);
int evict_font(int);

int load_font(register char *name)
{
    int handle;
    if (!name) return 0;
    handle = find_resource(name);
    if (handle)
        resource_refs(handle, 1);
    else {
        if (close_output(open_output(name, "rb"))) return 0;
        handle = add_resource(name, 0, 0, evict_font);
    }
    return handle;
}

void free_font(register int handle)
{
    if (!resource_refs(handle, -1)) {
        if (handle == active_font) active_font = 0;
        remove_resource(handle, 1);
    }
}

int select_font(register int handle)
{
    int old = active_font;
    int index;
    if (handle == -1) {
        active_font = 0;
        return old;
    }
    if (!resource_name(handle)) {
        bitmap_error = 18;
        return 0;
    }
    if (handle) {
        index = resource_index(handle);
        if (!index) {
            active_font = 0;
            bitmap_error = 0;
            while (!(index = read_font(resource_name(handle))) &&
                   bitmap_error != 2 && reclaim_memory()) ;
            if (!index) {
                if (old) select_font(old);
                bitmap_error = 18;
                return 0;
            }
        }
        use_font(index);
        set_resource_index(handle, index);
        active_font = handle;
    }
    return old;
}

int evict_font(register int handle)
{
    int index;
    if (handle == active_font) return 0;
    index = resource_index(handle);
    if (!index) return 0;
    discard_font(index);
    set_resource_index(handle, 0);
    return 1;
}

int font_height(register int handle)
{
    int old = active_font, height;
    select_font(handle);
    height = font_slot_height(resource_index(handle));
    select_font(old);
    return height;
}
