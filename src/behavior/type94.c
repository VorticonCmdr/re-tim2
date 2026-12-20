#include "behave.h"

/* 2354:9F50 | Type 94 */
void reset_94(PartPtr p)
{
    p->storage = part_types[94]->shared_storage[p->frame];
    vertex_angles(p);
}

/* 2354:9F7D | Type 94 */
void flip_94(PartPtr p, int direction)
{
    asm cmp word ptr [bp+0xa],0xf
    asm jnz L9f9a
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm cmp word ptr es:[bx+P_FRAME],0x4
    asm jnz L9f9a
    asm mov word ptr es:[bx+P_FRAME],0x0
L9f9a:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm mov es:[bx+P_SAVED_FRAME],ax
    asm push word ptr p[2]
    asm push bx
    CALL(reset_94);
    asm push 0x3
    asm push word ptr p[2]
    asm push word ptr p
    CALL(mark_part);
    asm push 0x2
    asm push word ptr p[2]
    asm push word ptr p
    CALL(flag_part);
    asm add sp,0x10
}
