#include "behave.h"

/* 2354:7289 | Type 59 */
int collide_59(PartPtr p)
{
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_TYPE],0x3b
    asm jnz L72d4
    asm mov si,es:[bx+P_IMPACT_ANGLE]
    _SI |= _SI;
    asm jz L72a6
    asm cmp si,0x8000
    asm jnz L72b1
L72a6:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x2
    asm jmp L72c6
L72b1:
    asm cmp si,0x4000
    asm jz L72bd
    asm cmp si,0xc000
    asm jnz L72d4
L72bd:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x1
L72c6:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x4
L72d4:
    asm mov ax,0x1
    return _AX;
}

/* 2354:72DA | Type 59 */
void reset_59(PartPtr p)
{
    p->storage = part_types[p->type]->shared_storage[0];
    vertex_angles(p);
}

/* 2354:7305 | Type 59 */
void update_59(PartPtr p)
{
    if (p->frame) {
        p->frame = 0;
        finish_part(p);
    }
}
