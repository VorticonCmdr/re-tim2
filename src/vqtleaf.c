/* 3AD7:0350. Transparent leaf decoder for direct bitmap draws. */
#include "vqt.h"

void multiply_long(void);
void shift_left_long(void);
unsigned char near palette_color(int);

/* DS:58F8. These callbacks follow draw_leaf's code fixups in the MZ table. */
void (*vqt_fill)(int, int, int, int) = fill_box;
void (*vqt_pixel)(int, int, int) = put_pixel;
BitReader get_bits = read_bits;

void near draw_leaf(int x, int y, unsigned w, unsigned h)
{
    int bottom, right;
    unsigned long area;
    unsigned char color, *dst;
    int colors, bits;
    unsigned char palette[256];

    /* The single-pixel and solid paths retain a second, unreachable
       epilogue after the early return in the original library. */
    if (!w) goto done;
    if (!h) goto done;
    if (w == 1 && h == 1) {
        if ((color = get_bits(8)) == 0 && !draw_zero) goto done;
        vqt_pixel(x, y, color);
        VQT_RETURN;
        VQT_RETURN;
    }

    /* Read ceil(log2(area)) bits, capped at eight. */
    asm mov ax,w
    asm mul word ptr h
    asm mov word ptr area,ax
    asm mov word ptr area+2,dx
    asm mov cx,8
    asm or dx,dx
    asm jnz measured
    asm or ah,ah
    asm jnz measured
    asm xor cx,cx
    asm dec al
    asm jz measured
measure:
    asm inc cx
    asm shr al,1
    asm jnz measure
measured:
    asm mov bits,cx
    get_bits(bits);
    asm xor cx,cx
    asm xor ah,ah
    asm mov colors,ax
    asm or al,al
    asm jz indexed
measure_index:
    asm inc cx
    asm shr al,1
    asm jnz measure_index
indexed:
    asm mov index_bits,cx
    colors++;
    /* Compare area * index_bits + 8 * colors against 8 * area.
       Both counts are 32-bit, even when the rectangle is small. */
    asm mov ax,index_bits
    asm cwd
    asm push ax
    asm push dx
    asm mov dx,word ptr area+2
    asm mov ax,word ptr area
    asm pop cx
    asm pop bx
    multiply_long();
    asm push ax
    asm mov ax,colors
    asm shl ax,1
    asm shl ax,1
    asm shl ax,1
    asm push dx
    asm cwd
    asm pop bx
    asm pop cx
    asm add cx,ax
    asm adc bx,dx
    asm mov dx,word ptr area+2
    asm mov ax,word ptr area
    asm push cx
    asm mov cl,3
    asm push bx
    shift_left_long();
    asm pop bx
    asm cmp bx,dx
    asm pop dx
    asm jae high_ok
    asm jmp short compressed
    asm nop
high_ok:
    asm jne raw
    asm cmp dx,ax
    asm jb compressed
raw:
    right = x + w;
    bottom = y + h;
    if (flipped_block) {
        index_bits = 8;
        next_color = get_bits;
        flipped_block(x, y, right, bottom);
        VQT_RETURN;
    }
    for (_DI = x; (int)_DI < right; _DI++)
        for (_SI = y; (int)_SI < bottom; _SI++)
            if ((color = read_bits(8)) != 0) put_pixel(_DI, _SI, color);
    VQT_RETURN;
compressed:
    if (colors == 1) {
        if ((pen_color = fill_color = get_bits(8)) == 0 && !draw_zero) goto done;
        vqt_fill(x, y, w, h);
        VQT_RETURN;
        VQT_RETURN;
    }
    vqt_palette = dst = palette;
    while (--colors >= 0) *dst++ = get_bits(8);
    right = x + w;
    bottom = y + h;
    if (flipped_block) {
        next_color = palette_color;
        flipped_block(x, y, right, bottom);
        VQT_RETURN;
    }
    for (_DI = x; (int)_DI < right; _DI++)
        for (_SI = y; (int)_SI < bottom; _SI++) {
            read_bits(index_bits);
            asm mov ah,0
            asm mov bx,vqt_palette
            asm add bx,ax
            asm mov al,[bx]
            if ((color = _AL) != 0) put_pixel(_DI, _SI, color);
        }
done:
    ;
}
