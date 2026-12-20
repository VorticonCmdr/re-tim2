/* 3AD7:066E. Bitmap chunks may use offsets into a shared pixel block
   or a stream of consecutive, byte-aligned VQT frames. */
#include "vqt.h"

#define VQT_FRAME 0xffff
#define SCALED_FRAME 0xfffd
#define LINEAR_FRAME 0xfffc

int read_headers(int, int *, Bitmap ***);
Bitmap **read_legacy_frames(int);
void release_frames(Bitmap **);
void set_frame_flag(Bitmap **, unsigned char);
void near set_format(unsigned, Bitmap **);
void draw_packed(Bitmap *, int, int, int);
void draw_scaled(Bitmap *, int, int);
void draw_planar(Bitmap *, int, int, int);
void tile_packed(Bitmap *, int, int, int, int, int);
void tile_planar(Bitmap *, int, int, int, int, int);

/* The two return values in AX avoid a redundant jump to the epilogue. */
#pragma warn -rvl
/* DI starts with the filename or open bank and ends with the bank
   number. SI holds the current frame with its segment-first address. */
#define file ((int)_DI)
#define frame ((Bitmap *)_SI)
#define SET_ADDRESS(addr) \
    asm mov ax,i; asm shl ax,1; asm mov bx,frames; _BX += _AX; \
    asm mov si,[bx]; asm mov ax,word ptr addr+2; asm mov [si],ax; \
    asm mov ax,word ptr addr; asm mov [si+2],ax

Bitmap **read_frames(char *name)
{
    Bitmap **frames;
    int count, i, opened;
    unsigned char huge *base, huge *pixels;
    long offset;
    volatile long size;
    int sequential;
    BankPosition saved, scan;

    _DI = (unsigned)name;
    frames = 0;
    base = 0;
    opened = 0;
    if (!is_bank(file)) {
        opened = 1;
        if ((_DI = open_bank((char *)_DI)) == 0) goto failed;
    }
    save_bank(&saved, file);
    if (find_chunk(file, "BMP:SCN:", 0) != -1L) {
        save_bank(&scan, file);
        restore_bank(&saved);
        if (!read_headers(file, &count, &frames)) goto failed;
        set_format(PACKED_FRAME, frames);
        restore_bank(&scan);
        sequential = 0;
    } else {
        if (find_chunk(file, "BMP:OFF:", 0) == -1L) goto legacy;
        resource_read(&sequential, 2, 1, file);
        restore_bank(&saved);
        if (!read_headers(file, &count, &frames)) goto failed;
        set_format(VQT_FRAME, frames);
        if (find_chunk(file, "BMP:VQT:", 0) == -1L) goto failed;
    }

    if (!sequential) {
        size = bank_size(file);
        if ((base = alloc_pixels(size, 0, 0)) == 0) goto failed;
        read_pixels(base, size, file);
        if (find_chunk(file, "BMP:OFF:", 0) == -1L) {
            free_pixels(base);
            goto failed;
        }
        for (i = 0; i < count; i++) {
            if (resource_read(&offset, 4, 1, file) != 1) {
                free_pixels(base);
                goto failed;
            }
            pixels = base + offset;
            SET_ADDRESS(pixels);
        }
        goto finish;
    }

    /* Sequential VQT has no per-frame offsets. Reserve one byte per pixel. */
    size = frame_bytes(frames, &i);
    if ((base = alloc_pixels(size, 0, 0)) == 0) goto failed;
    set_format(LINEAR_FRAME, frames);
    for (i = 0; i < count; i++) {
        SET_ADDRESS(base);
        base += (unsigned)(frame->width * frame->height);
    }
    expand_vqt(file, frames);
    /* Preserve the adjacent jumps left by the two nested branches. */
    asm jmp short finish
    goto finish;
legacy:
    frames = read_legacy_frames(file);
finish:
    count = count_frames(frames);
    if (find_chunk(file, "BMP:RLE:", 0) != -1L) set_frame_flag(frames, 16);
    find_chunk(file, "BMP:SCL:", 0);
    asm cmp dx,-1
    asm jne scaled
    asm cmp ax,-1
    asm je done
scaled:
    set_format(SCALED_FRAME, frames);
    asm jmp short done
    goto done;
failed:
    free_frames(frames);
    frames = 0;
done:
    if (opened) close_bank(file);
    _AX = (unsigned)frames;
}
#undef file
#undef frame
#undef SET_ADDRESS

void near set_format(unsigned format, register Bitmap **frames)
{
    while (*frames) {
        (*frames)->mask = format;
        frames++;
    }
}

void free_frames(Bitmap **frames)
{
    release_frames(frames);
}

int count_frames(Bitmap **frames)
{
    _CX = (unsigned)frames;
    _DX = 0;
    if (_CX) {
        goto test_entry;
next_entry:
        _DX++;
test_entry:
        _AX = _DX;
        asm shl ax,1
        _BX = _CX;
        _BX += _AX;
        asm cmp word ptr [bx],0
        asm jne next_entry
    }
    _AX = _DX;
}

/* Each case returns directly with SI and DI saved by the prologue. */
#define END_DRAW asm pop di; asm pop si; asm pop bp; asm retf
#define FRAME ((Bitmap *)_SI)
void draw_bitmap(Bitmap *frame, int x, int y, int flip)
{
    _SI = (unsigned)frame;
    _DI = x;
    if (port_enabled) {
        asm cmp di,port_right
        asm jg done
        _AX = _DI;
        asm add ax,[si+6]
        asm cmp ax,port_left
        asm jl done
        asm mov ax,y
        asm cmp ax,port_bottom
        asm jg done
        asm add ax,[si+8]
        asm cmp ax,port_top
        asm jl done
    }
    switch (FRAME->mask) {
    case VQT_FRAME:
        draw_vqt(FRAME, _DI, y, flip);
        END_DRAW;
    case PACKED_FRAME:
        draw_packed(FRAME, _DI, y, flip);
        END_DRAW;
    case SCALED_FRAME:
        draw_scaled(FRAME, _DI, y);
        END_DRAW;
    default:
        draw_planar(FRAME, _DI, y, flip);
    }
done:
    ;
}

void draw_tile(Bitmap *frame, int x, int y, int flip, int w, int h)
{
    _SI = (unsigned)frame;
    _DI = x;
    _AX = FRAME->pixels >> 4;
    _DX = FRAME->segment;
    _DX += _AX;
    FRAME->segment = _DX;
    FRAME->pixels &= 15;
    /* Both unsupported formats branch to the common exit. The two
       original case returns still occupy space next to the packed case. */
    asm mov ax,[si+4]
    asm cmp ax,SCALED_FRAME
    asm je done
    asm cmp ax,PACKED_FRAME
    asm je packed
    asm cmp ax,VQT_FRAME
    asm je done
    asm jmp short planar
    END_DRAW;
packed:
    tile_packed(FRAME, _DI, y, flip, w, h);
    END_DRAW;
    END_DRAW;
planar:
    tile_planar(FRAME, _DI, y, flip, w, h);
done:
    ;
}
