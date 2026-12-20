#include "behave.h"

/* 2354:844B | Type 71 */
void reset_71(PartPtr p)
{
    p->storage = part_types[71]->shared_storage[p->frame];
    vertex_angles(p);
}

/* 2354:8478 | Type 71 */
void draw_71(PartPtr p, int pass)
{
    asm mov si,word ptr [bp+0xa]
    _SI |= _SI;
    asm jz L848f
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x4
    asm jz L84c7
    asm jmp L8499
L848f:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x4
    asm jnz L84aa
L8499:
    asm push si
    asm push word ptr p[2]
    asm push word ptr p
    CALL(draw_sprite);
    asm add sp,0x6
    asm jmp L84c7
L84aa:
    asm les bx,dword ptr p
    asm add word ptr es:[bx+P_FRAME],0x5
    asm push si
    asm push word ptr p[2]
    asm push bx
    CALL(draw_sprite);
    asm add sp,0x6
    asm les bx,dword ptr p
    asm sub word ptr es:[bx+P_FRAME],0x5
L84c7:;
}
