#include "behave.h"

/* 2354:115C | Type 11 */
void reset_11(PartPtr p)
{
    asm les bx,dword ptr p
    asm mov byte ptr es:[bx+P_ANCHOR],0x1f
    asm mov byte ptr es:[bx+P_ANCHOR_Y],0x2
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

/* 2354:1191 | Type 11 */
void draw_11(PartPtr p, int pass)
{
    asm mov si,word ptr [bp+0xa]
    asm cmp si,0x2
    asm jnz L11a8
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x1
    asm jmp L11b1
L11a8:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x0
L11b1:
    asm push si
    asm push word ptr p[2]
    asm push word ptr p
    CALL(draw_sprite);
    asm add sp,0x6
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x0
}

/* 2354:11CC | Type 11 */
void pull_11(PartPtr p, PartPtr other, int slot, int direction, int distance, long force)
{
    asm mov si,word ptr [bp+0x10]
    asm les bx,dword ptr [bp+0xa]
    asm mov di,es:[bx+P_ROPE]
    asm cmp si,0x1
    asm jnz L11e7
    asm inc word ptr [di+0x18]
    _AX ^= _AX;
    asm jmp L1255
L11e7:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_TYPE],0x3
    asm jz L11f9
    asm cmp word ptr es:[bx+P_TYPE],0x8b
    asm jnz L1212
L11f9:
    asm les bx,dword ptr [bp+0xa]
    asm mov dx,es:[bx+P_FORCE_HI]
    asm mov ax,es:[bx+P_FORCE]
    asm cmp dx,word ptr [bp+0x16]
    asm jl L1236
    asm jg L1231
    asm cmp ax,word ptr [bp+0x14]
    asm jna L1236
    asm jmp L1231
L1212:
    asm les bx,dword ptr [bp+0xa]
    asm mov dx,es:[bx+P_FORCE_HI]
    asm mov ax,es:[bx+P_FORCE]
    asm add ax,es:[bx+P_FORCE]
    asm adc dx,es:[bx+P_FORCE_HI]
    asm cmp dx,word ptr [bp+0x16]
    asm jl L1236
    asm jg L1231
    asm cmp ax,word ptr [bp+0x14]
    asm jna L1236
L1231:
    asm mov ax,0x1
    asm jmp L1255
L1236:
    asm cmp si,0x2
    asm jnz L1253
    asm les bx,dword ptr [bp+0xa]
    asm sub word ptr es:[bx+P_Y],0x14
    asm inc word ptr es:[bx+P_STATE]
    asm push word ptr [bp+0xc]
    asm push bx
    CALL(finish_part);
    asm add sp,0x4
L1253:
    _AX ^= _AX;
L1255:;
}
