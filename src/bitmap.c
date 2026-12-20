/* 2F91:0002. Load into near memory, optionally expand or move the pixels
   to EMS, then pack the headers and their pointer table into one block. */
#include "bitmap.h"

extern signed char video_mode;
Bitmap **read_frames(char *);
int count_frames(Bitmap **);
void free(void *);
void far *allocate(unsigned long, int, int);
void deallocate(void far *);
void free_ems(void far *);
void release_memory(int);
void prepare_ems(int);
int create_ems(int);
void draw_bitmap(Bitmap *, int, int, int);
unsigned long pixel_bytes(int, int);
void expand_bitmap(Bitmap **);
FrameList pack_frames(Bitmap **, int);
void expand_banked(Bitmap **);
void bank_frames(Bitmap **);

FrameList read_bitmap(char *name, int flags)
{
    Bitmap **frames;
    FrameList list;

    bitmap_error = 0;
    frames = read_frames(name);
    if (!frames) {
        if (!bitmap_error) bitmap_error = 7;
        return 0;
    }
    if (flags & EXPAND) {
        if (flags & USE_EMS) expand_banked(frames);
        else expand_bitmap(frames);
    } else if (flags & USE_EMS)
        bank_frames(frames);
    list = pack_frames(frames, flags);
    return list;
}

/* The low byte of a banked segment selects the EMS handle. */
void dispose_frames(FrameList list)
{
    void far *pixels;
    Bitmap far *first;
    Bitmap copy;
    unsigned frame, bank;

    if (list) {
        copy = **list;
        first = &copy;
        frame = EMS_SEGMENT;
        bank = first->segment & 255;
        if (first->segment - bank == frame) {
            map_ems(bitmap_banks[bank]);
            pixels = ADDRESS(frame, first->pixels);
            free_ems(pixels);
            restore_ems();
        } else {
            pixels = ADDRESS(first->segment, first->pixels);
            deallocate(pixels);
        }
        deallocate(list);
    }
}

int count_bitmaps(FrameList list)
{
    int count = 0;
    if (list)
        while (*list++) count++;
    return count;
}

void blit_bitmap(Bitmap far *bmp, int x, int y, int flip)
{
    Bitmap copy;
    unsigned frame, bank;

    copy = *bmp;
    frame = EMS_SEGMENT;
    bank = copy.segment & 255;
    if (copy.segment - bank == frame) {
        map_ems(bitmap_banks[bank]);
        copy.segment = frame;
        draw_bitmap(&copy, x, y, flip);
        copy.segment = copy.segment + bank;
        restore_ems();
    } else
        draw_bitmap(&copy, x, y, flip);
}

void release_bitmap_banks(void)
{
    int i;
    for (i = 1; i < BANK_COUNT; i++)
        if (bitmap_banks[i]) {
            release_memory(bitmap_banks[i]);
            bitmap_banks[i] = 0;
        }
    restore_ems();
}

/* Explicit mode 15 keeps both switch tables indexed from 2 through 15. */
void expand_bitmap(Bitmap **frames)
{
    switch (video_mode) {
    case 2: case 11: case 12: case 13: case 14:
        expand_frames(frames);
        break;
    case 15: goto unsupported;
    default:
unsupported:
        bitmap_error = 1;
    }
}

FrameList pack_frames(Bitmap **frames, int flags)
{
    FrameList list, slot;
    Bitmap far *dst;
    Bitmap *src;
    unsigned count, size, i;

    if (!frames) return 0;
    count = count_frames(frames);
    size = count * (sizeof(Bitmap) + sizeof(*list)) + sizeof(*list);
    if (flags & 2) list = allocate(size, 1, 1);
    else list = allocate(size, 2, 1);
    if (!list) {
        /* Retain just the first header so dispose_frames can free the pixels. */
        size = sizeof(Bitmap) + 2 * sizeof(*list);
        list = allocate(size, 4, 1);
        *list = (Bitmap far *)(list + 2);
        **list = **frames;
        free(*frames);
        free(frames);
        dispose_frames(list);
        return 0;
    }
    src = *frames;
    slot = list;
    dst = (Bitmap far *)(list + count + 1);
    for (i = count; i; i--) {
        *slot++ = dst;
        *dst++ = *src++;
    }
    *slot++ = 0;
    free(*frames);
    free(frames);
    return list;
}

void expand_banked(Bitmap **frames)
{
    int (*expand)(Bitmap **);
    Bitmap **p;
    int bank, result;

    switch (video_mode) {
    case 2: case 11: case 12: case 13: case 14:
        expand = expand_ems;
        break;
    case 15: goto unsupported;
    default:
unsupported:
        bitmap_error = 1;
        return;
    }
    result = 0;
    for (bank = 1; bank < BANK_COUNT && !result && bitmap_banks[bank]; bank++) {
        map_ems(bitmap_banks[bank]);
        result = expand(frames);
        if (result < 0 || result > 1) {
            restore_ems();
            if (result == 2) bank_frames(frames);
            return;
        }
    }
    if (!result && bank < BANK_COUNT) {
        prepare_ems(4);
        bitmap_banks[bank] = create_ems(4);
        if (bitmap_banks[bank]) {
            map_ems(bitmap_banks[bank]);
            result = expand(frames);
            if (result != 1) {
                release_memory(bitmap_banks[bank]);
                bitmap_banks[bank] = 0;
                if (result == 2) bank_frames(frames);
                result = 0;
            }
        }
    } else bank--;
    restore_ems();
    if (!result) {
        bitmap_needed = 65536L;
        bitmap_error = 8;
        return;
    }
    for (p = frames; *p; p++)
        (*p)->segment += bank;
}

void bank_frames(Bitmap **frames)
{
    unsigned long base, last, pixels, mask, size;
    unsigned char far *block, far *src, far *dst, far *original;
    unsigned segment, offset;
    int bank, extra;
    Bitmap **p;

    if ((*frames)->mask == PACKED_FRAME) {
        base = LINEAR(*frames, pixels);
        for (p = frames; p[1]; p++) ;
        last = LINEAR(*p, pixels);
        size = last - base + pixel_bytes((*p)->width, (*p)->height) * 3 / 2;
    } else
        size = frame_bytes(frames, &extra);
    if (size > 65500UL) {
        bitmap_error = 5;
        return;
    }
    block = 0;
    for (bank = 1; bank < BANK_COUNT && !block && bitmap_banks[bank]; bank++) {
        map_ems(bitmap_banks[bank]);
        block = allocate_ems(size, 0, 0);
    }
    if (!block && bank < BANK_COUNT) {
        prepare_ems(4);
        bitmap_banks[bank] = create_ems(4);
        if (bitmap_banks[bank]) {
            map_ems(bitmap_banks[bank]);
            block = allocate_ems(size, 0, 0);
            if (!block) {
                release_memory(bitmap_banks[bank]);
                bitmap_banks[bank] = 0;
            }
        }
    } else bank--;
    if (!block) {
        restore_ems();
        bitmap_needed = size;
        bitmap_error = 8;
        return;
    }
    dst = block;
    src = ADDRESS((*frames)->segment, (*frames)->pixels);
    while (size--) *dst++ = *src++;
    restore_ems();

    /* Rebase every frame from its physical address in the old allocation. */
    segment = EMS_SEGMENT + bank;
    offset = (unsigned)block;
    original = ADDRESS((*frames)->segment, (*frames)->pixels);
    base = LINEAR(*frames, pixels);
    for (p = frames; *p; p++) {
        pixels = LINEAR(*p, pixels);
        mask = LINEAR(*p, mask);
        (*p)->segment = segment;
        (*p)->pixels = pixels - base + offset;
        if ((*frames)->mask != PACKED_FRAME)
            (*p)->mask = mask - base + offset;
    }
    deallocate(original);
}
