/* 2F91:0BC8. Expand packed frames into four color planes and a mask. */
#include "bitmap.h"

extern unsigned char expand_in_ems;
void far *alloc_pixels(long, int, int);
void free_pixels(void far *);
void decode_planar(void far *, void far *, int, int);

int expand_ems(Bitmap **frames)
{
    int result;
    expand_in_ems = 1;
    result = expand_frames(frames);
    expand_in_ems = 0;
    return result;
}

int expand_frames(Bitmap **frames)
{
    long size;
    int stride, extra;
    unsigned char far *block, far *dst, far *original, far *src;
    Bitmap *bmp;
    int bytes;

    if (!frames) return 0;
    if ((*frames)->mask != PACKED_FRAME) return 2;
    size = frame_bytes(frames, &extra);
    if (expand_in_ems) {
        if (size >= 65536L) return -1;
        block = allocate_ems(size, 0, 1);
    } else
        block = alloc_pixels(size, 0, 1);
    if (!block) return 0;
    bmp = *frames;
    original = ADDRESS(bmp->segment, bmp->pixels);
    dst = block;
    while ((bmp = *frames++) != 0) {
        bytes = bmp->width / 2 * bmp->height;
        stride = bytes + bytes / 4;
        src = ADDRESS(bmp->segment, bmp->pixels);
        bmp->segment = (unsigned)((unsigned long)dst >> 16);
        bmp->pixels = (unsigned)dst;
        bmp->mask = bmp->pixels + bytes;
        decode_planar(dst, src, bmp->width, bmp->height);
        if (expand_in_ems) dst += stride;
        else *(unsigned char huge **)&dst += stride;
    }
    free_pixels(original);
    return 1;
}
