#include "behave.h"

/* 2354:20BC | Type 17 */
void reset_17(PartPtr p)
{
    asm les bx,dword ptr p
    asm mov byte ptr es:[bx+P_ANCHOR],0x12
    asm mov byte ptr es:[bx+P_ANCHOR_Y],0x1
    asm mov bx,es:[bx+P_TYPE]
    _BX += _BX;
    asm mov bx,word ptr [part_types+bx]
    asm mov bx,[bx+0x46]
    asm mov ax,[bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_STORAGE],ax
    asm push word ptr p[2]
    asm push bx
    CALL(vertex_angles);
    asm add sp,0x4
}

/* 2354:20F1 | Type 17 */
void draw_17(PartPtr p, int pass)
{
    asm mov si,word ptr [bp+0xa]
    asm cmp si,0x2
    asm jnz L2108
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x1
    asm jmp L2111
L2108:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x0
L2111:
    asm push si
    asm push word ptr p[2]
    asm push word ptr p
    CALL(draw_sprite);
    asm add sp,0x6
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x0
}

/* 2354:212C | Type 17 */
void pull_17(PartPtr p, PartPtr other, int slot, int direction, int distance, long force)
{
    asm les bx,dword ptr [bp+0xa]
    asm mov si,es:[bx+P_ROPE]
    asm cmp word ptr [bp+0x10],0x1
    asm jnz L2144
    asm inc word ptr [si+0x18]
    _AX ^= _AX;
    asm jmp L2195
L2144:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_TYPE],0x3
    asm jz L2156
    asm cmp word ptr es:[bx+P_TYPE],0x8b
    asm jnz L216f
L2156:
    asm les bx,dword ptr [bp+0xa]
    asm mov dx,es:[bx+P_FORCE_HI]
    asm mov ax,es:[bx+P_FORCE]
    asm cmp dx,word ptr [bp+0x16]
    asm jl L2193
    asm jg L218e
    asm cmp ax,word ptr [bp+0x14]
    asm jna L2193
    asm jmp L218e
L216f:
    asm les bx,dword ptr [bp+0xa]
    asm mov dx,es:[bx+P_FORCE_HI]
    asm mov ax,es:[bx+P_FORCE]
    asm add ax,es:[bx+P_FORCE]
    asm adc dx,es:[bx+P_FORCE_HI]
    asm cmp dx,word ptr [bp+0x16]
    asm jl L2193
    asm jg L218e
    asm cmp ax,word ptr [bp+0x14]
    asm jna L2193
L218e:
    asm mov ax,0x1
    asm jmp L2195
L2193:
    _AX ^= _AX;
L2195:;
}
