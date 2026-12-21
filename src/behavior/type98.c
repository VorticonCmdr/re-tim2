#include "behave.h"

/* 2354:A241 | Type 98 */
int collide_98(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov di,es:[bx+P_EDGE]
    _DI |= _DI;
    asm jnz La26a
    asm mov si,0x2
    asm jmp La28a
La26a:
    asm cmp di,0x5
    asm jnz La274
    asm mov si,0x1
    asm jmp La28a
La274:
    asm cmp di,0xa
    asm jnz La27e
    asm mov si,0x3
    asm jmp La28a
La27e:
    asm cmp di,0xe
    asm jnz La287
    _SI ^= _SI;
    asm jmp La28a
La287:
    asm mov si,0x4
La28a:
    asm cmp si,0x4
    asm jz La2a8
    asm push si
    asm push word ptr local[2]
    asm push word ptr local[0]
    asm push word ptr p[2]
    asm push word ptr p
    CALL(enter_pipe);
    asm add sp,0xa
    _AX ^= _AX;
    asm jmp La2ab
La2a8:
    asm mov ax,0x1
La2ab:;
    return _AX;
}

/* 2354:A2AF | Type 98 */
void reset_98(PartPtr p)
{
    p->storage = part_types[p->type]->shared_storage[0];
    vertex_angles(p);
}
