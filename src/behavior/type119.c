#include "behave.h"

/* 2354:B039 | Type 119 */
int collide_119(PartPtr p)
{
    int local[3];
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_EDGE]
    asm mov word ptr local[0],ax
    asm cmp word ptr local[0],0x0
    asm jnz Lb086
    asm push 0x3
    asm push word ptr p[2]
    asm push bx
    CALL(mark_part);
    asm add sp,0x6
    asm les bx,dword ptr p
    asm or word ptr es:[bx+P_FLAGS2],0x2000
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[4],dx
    asm mov word ptr local[2],ax
    asm les bx,dword ptr local[2]
    asm cmp word ptr es:[bx+P_FRAME],0x8
    asm jnl Lb086
    asm add word ptr es:[bx+P_FRAME],0x8
Lb086:
    asm mov ax,0x1
    return _AX;
}

/* 2354:B08B | Type 119 */
void reset_119(PartPtr p)
{
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm mov bx,0x8
    asm cwd
    asm idiv bx
    _DX += _DX;
    asm mov bx,word ptr [part_types+238]
    asm add dx,[bx+0x46]
    _BX = _DX;
    asm mov ax,[bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_STORAGE],ax
    asm push word ptr p[2]
    asm push bx
    CALL(vertex_angles);
    asm add sp,0x4
}

/* 2354:B0BE | Type 119 */
void flip_119(PartPtr p, int direction)
{
    asm cmp word ptr [bp+0xa],0xf
    asm jnz Lb0db
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm cmp word ptr es:[bx+P_FRAME],0x8
    asm jnz Lb0db
    asm mov word ptr es:[bx+P_FRAME],0x0
Lb0db:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm mov es:[bx+P_SAVED_FRAME],ax
    asm push word ptr p[2]
    asm push bx
    CALL(reset_119);
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm push 0x3
    asm push word ptr p[2]
    asm push word ptr p
    CALL(mark_part);
    asm push 0x2
    asm push word ptr p[2]
    asm push word ptr p
    CALL(flag_part);
    asm add sp,0x14
}
