/* 35E3:0003. Registration reads the bitmap names from TAG:. The first
   request for a frame loads the ANM: data and resolves its bitmap IDs. */
#include "bitmap.h"
#include "sound.h"

#define ANIM_TAGS 0x5fc1
#define MAX_BITMAPS 64
#define FLIP_X 2
#define FLIP_Y 1

enum {
    END_FRAME, END_ANIMATION, ANIM_BITMAP, ANIM_BOX, ANIM_LINE,
    ANIM_PLAY, ANIM_STOP
};

typedef struct AnimFrame {
    int x, y, w, h;
    int far *commands;
} AnimFrame;

typedef struct AnimTag {
    unsigned frame, id;
} AnimTag;

typedef struct Animation {
    unsigned far *order;
    AnimFrame far *frames;
    AnimTag far *tags;
    unsigned count;
    int width, height;
} Animation;

typedef char check_animation_size[sizeof(Animation) == 18 ? 1 : -1];
typedef char check_frame_size[sizeof(AnimFrame) == 12 ? 1 : -1];
typedef char check_tag_size[sizeof(AnimTag) == 4 ? 1 : -1];

extern unsigned far command_words[7];
extern int bitmap_flags, anim_retry;
int find_resource(char far *);
int add_resource(char far *, void far *, unsigned, int (*)(int));
void remove_resource(int, int);
int resource_refs(int, int);
void lock_resource(int);
void unlock_resource(int);
char *resource_name(int);
void far *resource_data(int);
void set_resource_data(int, void far *);
int reclaim_memory(void);
int open_bank(char *);
void close_bank(int);
long find_chunk(int, char *, int);
unsigned clear_tags(unsigned);
unsigned read_tags(unsigned, int, char *);
char far * far *tag_names(unsigned);
char *tag_name(unsigned, unsigned);
char far *far_copy_n(char far *, const char far *, unsigned);
int load_bitmap(char *, int);
int free_bitmap(int);
void far *allocate(unsigned long, int, int);
void deallocate(void far *);
int evict_animation(int);
Animation far *animation_data(int);
int animation_bitmaps(int, int *);

int load_animation(char *name)
{
    int file;
    char far * far *names;
    char path[13];
    int i, handle;

    handle = find_resource(name);
    if (handle) resource_refs(handle, 1);
    else {
        file = open_bank(name);
        if (!file) return 0;
        handle = add_resource(name, 0, 0, evict_animation);
        clear_tags(ANIM_TAGS);
        read_tags(ANIM_TAGS, file, "TAG:");
        close_bank(file);
        names = tag_names(ANIM_TAGS);
        if (names) {
            for (i = 0; i < MAX_BITMAPS && names[i]; i++) {
                far_copy_n(path, names[i], 13);
                load_bitmap(path, bitmap_flags);
            }
            deallocate(names);
        }
        clear_tags(ANIM_TAGS);
    }
    return handle;
}

int evict_animation(int handle)
{
    Animation far *anim = resource_data(handle);
    int bitmaps[MAX_BITMAPS];
    unsigned i;
    if (!anim) return 0;
    animation_bitmaps(handle, bitmaps);
    for (i = 0; i < MAX_BITMAPS; i++)
        if (bitmaps[i]) free_bitmap(bitmaps[i]);
    deallocate(anim);
    set_resource_data(handle, 0);
    return 1;
}

void free_animation(int handle)
{
    int bitmaps[MAX_BITMAPS];
    int i;
    if (!resource_refs(handle, -1)) {
        if (animation_bitmaps(handle, bitmaps))
            for (i = 0; i < MAX_BITMAPS; i++)
                if (bitmaps[i]) resource_refs(bitmaps[i], -1);
        remove_resource(handle, 1);
    }
}

#define FRAME_AT(a, n) ((a)->order ? (a)->frames + (a)->order[n] : (a)->frames + (n))

void draw_commands(AnimFrame far *, int, int, int);

int draw_anim(register int handle, register int index, int x, int y, int flip)
{
    Animation far *anim = animation_data(handle);
    AnimFrame far *frame;
    int left, top;
    if (!anim || anim->count <= index) return 0;
    frame = FRAME_AT(anim, index);
    left = x + ((flip & FLIP_X) ? anim->width - frame->x - frame->w : frame->x);
    top = y + ((flip & FLIP_Y) ? anim->height - frame->y - frame->h : frame->y);
    bitmap_error = 0;
    lock_resource(handle);
    draw_commands(frame, left, top, flip);
    unlock_resource(handle);
    if (bitmap_error == 7) {
        if (!anim_retry++) {
            while (reclaim_memory()) ;
            return draw_anim(handle, index, x, y, flip);
        }
        anim_retry = 0;
        return 0;
    }
    anim_retry = 0;
    return 1;
}

/* The tag list ends with a zero pair. A query for -1 returns the
   logical frame count, including repeated frames in the order table. */
int frame_end(int handle, register int index)
{
    Animation far *anim = animation_data(handle);
    AnimTag far *tag;
    if (!anim || anim->count <= index || !anim->tags) return -1;
    tag = anim->tags;
    while (tag->id && tag->frame != index) tag++;
    return tag->id;
}

int anim_start(int handle, register int id)
{
    Animation far *anim = animation_data(handle);
    AnimTag far *tag;
    if (id == -1) return anim ? anim->count : 0;
    if (!anim || !anim->tags) return 0;
    tag = anim->tags;
    while (tag->id && tag->id != id) tag++;
    return tag->frame;
}

int anim_bounds(int handle, register int index, Rect far *r)
{
    Animation far *anim = animation_data(handle);
    AnimFrame far *frame;
    if (!anim || !r || anim->count <= index) return 0;
    frame = FRAME_AT(anim, index);
    r->x = frame->x;
    r->y = frame->y;
    r->w = frame->w;
    r->h = frame->h;
    return 1;
}
