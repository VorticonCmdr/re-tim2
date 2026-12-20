/* 2F91:082A. Resource IDs hold one-based indices into the bitmap cache.
   A slot can stay registered while its pixel storage is evicted. */
#include "bitmap.h"

typedef struct BitmapSlot {
    FrameList list;
    int flags;
    unsigned count;
} BitmapSlot;

#define REGISTERED 8
typedef char check_slot_size[sizeof(BitmapSlot) == 8 ? 1 : -1];
extern BitmapSlot far bitmap_cache[CACHE_COUNT];
extern unsigned bitmap_limit;

int find_resource(char far *);
unsigned resource_index(int);
int add_resource(char far *, void far *, unsigned, int (*)(int));
int resource_refs(int, int);
void remove_resource(int, int);
char *resource_name(int);
int reclaim_memory(void);
int evict_bitmap(int);

int load_bitmap(char *name, int flags)
{
    unsigned i;
    int handle;

    if (!name) {
        bitmap_error = 2;
        return 0;
    }
    handle = find_resource(name);
    i = resource_index(handle) - 1;
    if (i >= CACHE_COUNT) {
        for (i = 0; i < CACHE_COUNT; i++)
            if (!bitmap_cache[i].flags) break;
        if (i >= CACHE_COUNT) {
            bitmap_error = 12;
            return 0;
        }
        handle = add_resource(name, 0, i + 1, evict_bitmap);
        if (!handle) return 0;
    } else
        resource_refs(handle, 1);
    bitmap_cache[i].flags = flags | REGISTERED;
    if (i >= bitmap_limit) bitmap_limit = i + 1;
    return handle;
}

int free_bitmap(int handle)
{
    int refs;
    unsigned i;

    refs = resource_refs(handle, -1);
    i = resource_index(handle) - 1;
    if (!refs && i < CACHE_COUNT) {
        remove_resource(handle, 1);
        bitmap_cache[i].flags = 0;
        bitmap_cache[i].count = 0;
    }
    return !refs;
}

int ensure_bitmap(int handle)
{
    FrameList list;
    int flags;
    char *name;
    unsigned i;

    i = resource_index(handle) - 1;
    if (i >= CACHE_COUNT || !bitmap_cache[i].flags) {
        bitmap_error = 13;
        return 0;
    }
    if (!bitmap_cache[i].list) {
        name = resource_name(handle);
        if (!name) {
            bitmap_error = 13;
            return 0;
        }
        list = 0;
        flags = bitmap_cache[i].flags & ~REGISTERED;
        while (!list) {
            name = resource_name(handle);
            list = read_bitmap(name, flags);
            if (!list && (bitmap_error == 2 || bitmap_error == 4 || !reclaim_memory()))
                return 0;
        }
        bitmap_cache[i].list = list;
        bitmap_cache[i].count = count_bitmaps(list);
    }
    return 1;
}

int evict_bitmap(int handle)
{
    unsigned i = resource_index(handle) - 1;
    if (i >= CACHE_COUNT || !bitmap_cache[i].list) return 0;
    dispose_frames(bitmap_cache[i].list);
    bitmap_cache[i].list = 0;
    return 1;
}

Bitmap far *get_bitmap(int handle, int frame)
{
    unsigned i = resource_index(handle) - 1;
    if (i >= CACHE_COUNT || !bitmap_cache[i].flags) {
        bitmap_error = 13;
        return 0;
    }
    if (!bitmap_cache[i].list && !ensure_bitmap(handle)) return 0;
    if (bitmap_cache[i].count <= frame) {
        bitmap_error = 14;
        return 0;
    }
    return bitmap_cache[i].list[frame];
}

unsigned bitmap_count(int handle)
{
    unsigned i = resource_index(handle) - 1;
    if (i >= CACHE_COUNT || !bitmap_cache[i].flags) {
        bitmap_error = 13;
        return 0;
    }
    if (!bitmap_cache[i].count) ensure_bitmap(handle);
    return bitmap_cache[i].count;
}
