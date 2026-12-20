/* 3AD7:000F. Read VQT frames directly, with clipping and optional flips. */
#include "vqt.h"

void near draw_tree(int, int, int, int);
void near draw_leaf(int, int, int, int);
void near flip_x(int, int, int, int);
void near flip_y(int, int, int, int);
void near flip_xy(int, int, int, int);

void (*vqt_fill)(int, int, int, int) = fill_box;
void (*vqt_pixel)(int, int, int) = put_pixel;
BitReader get_bits = read_bits;

BitStream *open_vqt(unsigned char huge *data)
{
    if (vqt_busy) return 0;
    vqt_busy = 1;
    asm mov ax,word ptr data+2
    asm mov dx,word ptr data
    asm mov word ptr vqt_input+6,ax
    asm mov word ptr vqt_input+4,dx
    vqt_input.bit = 0;
    return &vqt_input;
}

void close_vqt(void)
{
    vqt_busy = 0;
}

unsigned char near palette_color(int bits)
{
    get_bits(bits);
    asm mov ah,0
    asm mov bx,vqt_palette
    asm add bx,ax
    asm mov al,[bx]
    return _AL;
}

void near draw_flipped(int x, int y, int w, int h)
{
    int saved;
    asm test word ptr vqt_flip,2
    asm jz forward_x
    reverse_x = 1;
    goto check_y;
forward_x:
    reverse_x = 0;
check_y:
    asm test word ptr vqt_flip,1
    asm jz forward_y
    reverse_y = 1;
    goto select;
forward_y:
    reverse_y = 0;
select:
    if (reverse_x) {
        if (reverse_y) {
            flipped_block = flip_xy;
            goto selected;
        }
        flipped_block = flip_x;
        asm jmp short selected
    } else {
        if (reverse_y) flipped_block = flip_y;
        else flipped_block = 0;
    }
selected:
    saved = (signed char)fill_style;
    fill_style = 1;
    draw_tree(x, y, w, h);
    fill_style = saved;
}

#define QUADRANT(flag, x, y, w, h) \
    if (children & flag) draw_tree(x, y, w, h); \
    else draw_leaf(x, y, w, h)

void near draw_tree(int x, int y, int w, int h)
{
    int left_w, right_w, top_h, bottom_h, left, top, right, bottom;
    unsigned char children;
    asm mov si,x
    asm mov di,y
    if (w && h) {
        left = top = 0;
        right = left_w = w >> 1;
        right_w = (w + 1) >> 1;
        bottom = top_h = h >> 1;
        bottom_h = (h + 1) >> 1;
        if (reverse_x) {
            left = right_w;
            right = 0;
        }
        if (reverse_y) {
            top = bottom_h;
            bottom = 0;
        }
        children = get_bits(4);
        QUADRANT(8, (int)_SI + left, (int)_DI + top, left_w, top_h);
        QUADRANT(4, (int)_SI + right, (int)_DI + top, right_w, top_h);
        QUADRANT(2, (int)_SI + left, (int)_DI + bottom, left_w, bottom_h);
        if (children & 1) {
            draw_tree((int)_SI + right, (int)_DI + bottom, right_w, bottom_h);
            VQT_RETURN;
        }
        draw_leaf((int)_SI + right, (int)_DI + bottom, right_w, bottom_h);
    }
}

#define FLIPPED_PIXELS(x_loop, y_loop) \
    register int y, x; \
    unsigned char color; \
    for (x_loop) \
        for (y_loop) \
            if ((color = next_color(index_bits)) != 0 || draw_zero) \
                vqt_pixel(x, y, color)

void near flip_x(int left, int top, int right, int bottom)
{
    FLIPPED_PIXELS(x = right - 1; x >= left; x--, y = top; y < bottom; y++);
}

void near flip_y(int left, int top, int right, int bottom)
{
    FLIPPED_PIXELS(x = left; x < right; x++, y = bottom - 1; y >= top; y--);
}

void near flip_xy(int left, int top, int right, int bottom)
{
    FLIPPED_PIXELS(x = right - 1; x >= left; x--, y = bottom - 1; y >= top; y--);
}
