/* 3AD7:0D46. Expand a sequence of VQT frames into linear memory. */
#include "vqt.h"

long pixel_bytes(int, int);
extern unsigned char far *frame_scratch;
#define SCRATCH_SIZE 15028

/* This library keeps high words in AX during copies and comparisons,
   reversing Borland 4's usual DX:AX order for long values. */
#define LOAD_PAIR(value) \
    asm mov ax,word ptr value+2; asm mov dx,word ptr value
#define STORE_PAIR(value) \
    asm mov word ptr value+2,ax; asm mov word ptr value,dx
#define SUB_PAIR(value) \
    asm sub word ptr value,dx; asm sbb word ptr value+2,ax
#define FRAME ((Bitmap *)_SI)

void near expand_vqt(int file, Bitmap **frames)
{
    Bitmap **p;
    unsigned char far * volatile plane;
    unsigned char huge *src, huge *buffer;
    int paragraph, count;
    long left, size, bytes;
    unsigned largest, stride;
    FrameStream state;

    count = 0;
    p = frames;
    largest = 0;
    while (*p) {
        bytes = pixel_bytes((*p)->width, (*p)->height);
        if (largest < bytes) largest = bytes;
        p++;
    }

    /* Request the largest available buffer, capped by the chunk size.
       If the allocation fails, a shared block can hold small frames. */
    _AX = 0;
    asm push ax
    asm push ax
    asm mov ax,-1
    asm mov dx,-1
    asm push ax
    asm push dx
    asm call far ptr alloc_pixels
    asm add sp,8
    asm mov word ptr size+2,dx
    asm mov word ptr size,ax
    left = bank_size(file);
    LOAD_PAIR(left);
    asm cmp ax,word ptr size+2
    asm jg allocate_buffer
    asm jne fits
    asm cmp dx,word ptr size
    asm ja allocate_buffer
fits:
    LOAD_PAIR(left);
    STORE_PAIR(size);
    largest = 0;
allocate_buffer:
    if (largest > size || (buffer = alloc_pixels(size, 0, 0)) == 0) {
        if (!frame_scratch) goto done;
        if (largest > SCRATCH_SIZE) goto done;
        LOAD_PAIR(frame_scratch);
        STORE_PAIR(buffer);
        size = SCRATCH_SIZE;
        asm jmp short ready
        asm pop di
        asm pop si
        _SP = _BP;
        asm pop bp
        asm retn
    }
ready:
    vqt_stream = &state.stream;
    vqt_stream->bit = 0;
    LOAD_PAIR(buffer);
    asm mov [bx+6],ax
    asm mov [bx+4],dx
    asm push file
    asm push word ptr size+2
    asm push word ptr size
    asm push ax
    asm push dx
    asm call near ptr read_pixels
    asm add sp,10
    LOAD_PAIR(size);
    SUB_PAIR(left);
    p = frames;
    while ((_SI = (unsigned)*p) != 0) {
        /* Normalize the frame address, then set the plane and row tables. */
        _AX = FRAME->pixels >> 4;
        _DX = FRAME->segment;
        _DX += _AX;
        asm mov paragraph,dx
        asm mov ax,paragraph
        asm mov dx,[si+2]
        _DX &= 15;
        asm push dx
        asm cwd
        asm mov word ptr plane+2,ax
        asm pop ax
        asm mov word ptr plane,ax
        _AX = FRAME->width * FRAME->height;
        asm sar ax,1
        asm sar ax,1
        stride = _AX;
        for (_DI = 0; (int)_DI < 4; _DI++) {
            _AX = _DI;
            asm shl ax,1
            asm shl ax,1
            _BX = (unsigned)vqt_stream;
            _BX += _AX;
            LOAD_PAIR(plane);
            asm mov [bx+10],ax
            asm mov [bx+8],dx
            plane += stride;
        }
        for (paragraph = _DI = 0; FRAME->height > (int)_DI; _DI++) {
            _AX = _DI;
            asm shl ax,1
            _BX = (unsigned)vqt_stream;
            _BX += _AX;
            asm mov ax,paragraph
            asm mov [bx+24],ax
            paragraph += FRAME->width;
        }
        frame_tree(0, 0, FRAME->width, FRAME->height);

        /* The next frame starts at a byte boundary. When more input
           remains, slide the unused suffix down and refill the gap. */
        stride = (vqt_stream->bit + 7) >> 3;
        vqt_stream->bit = 0;
        asm mov ax,[bx+6]
        asm mov dx,[bx+4]
        STORE_PAIR(src);
        if (left) {
            plane = (unsigned char far *)(src + stride);
            copy_pixels(src, plane, size - stride);
            src += size - stride;
            bytes = stride < left ? stride : left;
            LOAD_PAIR(bytes);
            asm cmp ax,word ptr size+2
            asm jl refill
            asm jg clamp
            asm cmp dx,word ptr size
            asm jbe refill
clamp:
            LOAD_PAIR(size);
            STORE_PAIR(bytes);
refill:
            read_pixels(src, bytes, file);
            LOAD_PAIR(bytes);
            SUB_PAIR(left);
        } else vqt_stream->data = src + stride;
        p++;
        count++;
    }
    LOAD_PAIR(buffer);
    asm cmp ax,word ptr frame_scratch+2
    asm jne release
    asm cmp dx,word ptr frame_scratch
    asm je done
release:
    free_pixels(buffer);
done:
    ;
}
