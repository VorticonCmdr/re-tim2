/* 30FC:000C. Clip a stippled rectangle and alternate the VGA bit mask
   at each scanline. Mode zero clears pixels and other modes set them. */
#include "field.h"
void setup_vga(void);

void stipple_rect(int x, int y, int w, int h, int mode)
{
    unsigned char mask;
    unsigned char far *dst;
    int skip;

    w += x % 8 - w % 8;
    x -= x % 8;
    if (port_enabled) {
        if (x < port_left) {
            w -= port_left - x;
            x = port_left;
        }
        if (x + w - 1 > port_right) w = port_right - x + 1;
        if (y < port_top) {
            h -= port_top - y;
            y = port_top;
        }
        if (y + h - 1 > port_bottom) h = port_bottom - y + 1;
    }
    if (x < 0) { w += x; x = 0; }
    if (x + w > screen_width) w = screen_width - x;
    if (y < 0) { h += y; y = 0; }
    if (y + h > screen_height) h = screen_height - y;
    if (w < 1 || h < 1) return;
    dst = (unsigned char far *)(((unsigned long)draw_page << 16) |
             (unsigned)(((long)y * screen_width + x) / 8));
    w = (w + 7) / 8;
    skip = screen_width / 8 - w;
    mask = y & 1 ? 0x55 : 0xaa;
    setup_vga();
    if (!mode) {
        asm les di,dst
        asm mov dx,3ceh
        asm mov ah,mask
        asm mov al,0
        asm mov bx,h
clear_row:
        asm mov al,8
        asm out dx,ax
        asm xor ah,0ffh
        asm xor al,al
        asm mov cx,w
clear_byte:
        asm and es:[di],al
        asm inc di
        asm loop clear_byte
        asm add di,skip
        asm dec bx
        asm jnz clear_row
    } else {
        asm les di,dst
        asm mov dx,3ceh
        asm mov ah,mask
        asm mov bx,h
set_row:
        asm mov al,8
        asm out dx,ax
        asm xor ah,0ffh
        asm mov al,15
        asm mov cx,w
set_byte:
        asm or es:[di],al
        asm inc di
        asm loop set_byte
        asm add di,skip
        asm dec bx
        asm jnz set_row
    }
}
