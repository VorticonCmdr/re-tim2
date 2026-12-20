#ifndef TIM2_VQT_H
#define TIM2_VQT_H
#include "bitmap.h"

/* A direct draw needs only the stream prefix. Expanded frames also
   supply four plane pointers and a table of scanline offsets. */
typedef struct BitStream {
    long bit;
    unsigned char huge *data;
} BitStream;

typedef struct FrameStream {
    BitStream stream;
    unsigned char far *plane[4];
    unsigned row[200];
} FrameStream;

/* The 8086 decoder inlines the near return at several exits. */
#define VQT_RETURN asm pop di; asm pop si; asm mov sp,bp; asm pop bp; asm retn

typedef unsigned char (near *BitReader)(int);
typedef void (near *BlockReader)(int, int, int, int);
extern BitStream *vqt_stream;
extern int vqt_busy, vqt_flip, reverse_x, reverse_y, index_bits, draw_zero;
extern BitStream vqt_input;
extern unsigned char *vqt_palette;
extern BitReader get_bits, next_color;
extern BlockReader flipped_block;
extern void (*vqt_pixel)(int, int, int), (*vqt_fill)(int, int, int, int);
unsigned char near read_bits(int);
BitStream *open_vqt(unsigned char huge *);
void close_vqt(void);
void draw_vqt(Bitmap *, int, int, int);
void near screen_tree(int, int, int, int);
void near frame_tree(int, int, int, int);
void near copy_pixels(void far *, const void far *, unsigned);

typedef char check_stream_size[sizeof(FrameStream) == 424 ? 1 : -1];

/* Bank snapshots are opaque until the chunk reader in 0ADD is rebuilt. */
typedef struct BankPosition {
    unsigned char state[68];
} BankPosition;

void put_pixel(int, int, int);
int open_bank(char *);
void close_bank(int);
int is_bank(int);
void save_bank(BankPosition *, int);
void restore_bank(BankPosition *);
long bank_size(int);
long find_chunk(int, char *, int);
void far *alloc_pixels(long, int, int);
void free_pixels(void far *);
unsigned resource_read(void *, unsigned, unsigned, int);
void near read_pixels(unsigned char huge *, long, int);
void near expand_vqt(int, Bitmap **);
#endif
