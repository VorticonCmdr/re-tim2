#include "behave.h"

int turns_57[][4] = {{0,3,2,1}, {3,1,0,2}};

/* 2354:7152 | Type 57 */
int collide_57(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov si,es:[bx+P_EDGE]
    _SI |= _SI;
    asm jz L717b
    asm cmp si,0x7
    asm jnz L71be
L717b:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2_HI],0x10
    asm jnz L71be
    _SI |= _SI;
    asm jnz L7198
    asm les bx,dword ptr local[0]
    asm mov bx,es:[bx+P_FRAME]
    _BX += _BX;
    asm mov di,word ptr [turns_57+bx]
    asm jmp L71a5
L7198:
    asm les bx,dword ptr local[0]
    asm mov bx,es:[bx+P_FRAME]
    _BX += _BX;
    asm mov di,word ptr [turns_57+8+bx]
L71a5:
    asm push di
    asm push word ptr local[2]
    asm push word ptr local[0]
    asm push word ptr p[2]
    asm push word ptr p
    CALL(enter_pipe);
    asm add sp,0xa
    _AX ^= _AX;
    asm jmp L71c1
L71be:
    asm mov ax,0x1
L71c1:;
    return _AX;
}

/* 2354:71C5 | Type 57 */
void reset_57(PartPtr p)
{
    p->storage = part_types[p->type]->shared_storage[p->frame];
    vertex_angles(p);
}

/* 2354:71FD | Type 57 */
void flip_57(PartPtr p, int direction)
{
    if (direction == 15) {
        switch (p->frame) {
        case 0: p->frame = 2; break;
        case 1: p->frame = 0; break;
        case 2: p->frame = 3; break;
        case 3: p->frame = 1; break;
        }
    }
    p->saved_frame = p->frame;
    reset_57(p);
    finish_part(p);
    mark_part(p, 3);
    flag_part(p, 2);
}
