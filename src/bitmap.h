#ifndef TIM2_BITMAP_H
#define TIM2_BITMAP_H

#include "field.h"
#include "ems.h"

typedef Bitmap far * far *FrameList;
typedef struct BitmapSlot {
    FrameList list;
    int flags;
    unsigned count;
} BitmapSlot;

#define BANK_COUNT 50
#define CACHE_COUNT 500
#define PACKED_FRAME 0xfffe
#define USE_EMS 1
#define EXPAND 4

/* A frame stores its segment first, unlike a Borland far pointer. */
#define ADDRESS(seg, off) ((unsigned char far *)(((unsigned long)(seg) << 16) + (off)))
#define LINEAR(b, field) (((unsigned long)(b)->segment << 4) + (b)->field)

typedef char check_bitmap_size[sizeof(Bitmap) == 10 ? 1 : -1];
typedef char check_slot_size[sizeof(BitmapSlot) == 8 ? 1 : -1];

#ifndef DEFINE_BITMAP_STATE
extern int far bitmap_banks[BANK_COUNT];
extern BitmapSlot far bitmap_cache[CACHE_COUNT];
#endif
extern int bitmap_error;
extern unsigned long bitmap_needed;
extern long (*frame_bytes)(Bitmap **, int *);

Bitmap **read_frames(char *);
void free_frames(Bitmap **);
int count_frames(Bitmap **);
void draw_bitmap(Bitmap *, int, int, int);
void draw_tile(Bitmap *, int, int, int, int, int);
FrameList read_bitmap(char *, int);
void dispose_frames(FrameList);
int count_bitmaps(FrameList);
int expand_frames(Bitmap **);
int expand_ems(Bitmap **);
#endif
