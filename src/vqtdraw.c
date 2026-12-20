/* 3AD7:0595. Select the video driver's pixel writer for interior frames. */
#include "vqt.h"

extern void (*fast_pixel)(int, int, int);
void near draw_flipped(int, int, int, int);

void draw_vqt(Bitmap *bmp, int x, int y, int flip)
{
    unsigned char huge *pixels;
    unsigned char enabled, pen, fill;
    int paragraph;
    register int w, h;

    pen = pen_color;
    fill = fill_color;
    enabled = port_enabled;
    /* Convert the header to a normalized segment and low four offset bits. */
    asm mov bx,bmp
    asm mov ax,[bx+2]
    asm mov cl,4
    asm shr ax,cl
    asm mov dx,[bx]
    asm add dx,ax
    asm mov paragraph,dx
    asm mov ax,paragraph
    asm mov dx,[bx+2]
    asm and dx,15
    asm push dx
    asm cwd
    asm mov word ptr pixels+2,ax
    asm pop ax
    asm mov word ptr pixels,ax
    /* Preserve the original call. DX still holds the sign extension
       from CWD, so ordinary DOS addresses start on a paragraph boundary. */
    asm push word ptr pixels+2
    asm push dx
    asm call far ptr open_vqt
    asm add sp,4
    if ((vqt_stream = (BitStream *)_AX) != 0) {
        w = bmp->width;
        h = bmp->height;
        if (x >= port_left && y >= port_top && x + w <= port_right && y + h <= port_bottom) {
            asm mov ax,word ptr fast_pixel+2
            asm mov dx,word ptr fast_pixel
            asm mov word ptr vqt_pixel+2,ax
            asm mov word ptr vqt_pixel,dx
        } else {
            vqt_pixel = put_pixel;
            port_enabled = 1;
        }
        draw_zero = 0;
        vqt_flip = flip;
        draw_flipped(x, y, w, h);
        close_vqt();
    }
    port_enabled = enabled;
    pen_color = pen;
    fill_color = fill;
}
