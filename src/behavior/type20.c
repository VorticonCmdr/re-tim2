#include "behave.h"

void detonate_19(PartPtr p);
void activate_55(PartPtr p);

/* 2354:26A3 | Type 20 */
int collide_20(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov ax,es:[bx+P_TYPE]
    asm cmp ax,0x37
    asm jz L270a
    asm jg L26d8
    asm cmp ax,0x4
    asm jz L26e4
    asm cmp ax,0x13
    asm jz L26fa
    asm cmp ax,0x15
    asm jz L271a
    asm jmp L2721
L26d8:
    asm cmp ax,0x4f
    asm jz L26ef
    asm cmp ax,0x6d
    asm jz L26ef
    asm jmp L2721
L26e4:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x1
    asm jmp L2721
L26ef:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x2
    asm jmp L2721
L26fa:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(detonate_19);
    asm add sp,0x4
    asm jmp L2721
L270a:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(activate_55);
    asm add sp,0x4
    asm jmp L2721
L271a:
    asm les bx,dword ptr local[0]
    asm dec word ptr es:[bx+P_VX]
L2721:
    asm mov ax,0x1
    return _AX;
}

/* 2354:2726 | Type 20 */
void reset_20(PartPtr p)
{
    int side = (p->flags2 & 0x10) ? 1 : 0;
    p->storage = part_types[20]->shared_storage[side];
    vertex_angles(p);
}

/* 2354:2763 | Type 20 */
void update_20(PartPtr p)
{
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jz L27a4
    asm push word ptr es:[bx+P_FRAME]
    asm push word ptr [part_anims+40]
    CALL(frame_end);
    asm add sp,0x4
    _AX |= _AX;
    asm jz L27a4
    asm les bx,dword ptr p
    asm dec word ptr es:[bx+P_FRAME]
    asm push 0x3
    asm push word ptr p[2]
    asm push bx
    CALL(mark_part);
    asm add sp,0x6
    asm les bx,dword ptr p
    asm or word ptr es:[bx+P_FLAGS2],0x2000
    return;
L27a4:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jnz L280d
    asm cmp word ptr es:[bx+P_VX],0x3000
    asm jnz L27bd
    CURRENT->flags2 &= ~0x10;
    asm jmp L27f5
L27bd:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_VX],0xd000
    asm jnz L27cf
    CURRENT->flags2 |= 0x10;
    asm jmp L27f5
L27cf:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_VERTEX_COUNT],0x0
    _AX ^= _AX;
    asm mov es:[bx+P_VY],ax
    asm mov es:[bx+P_VX],ax
    asm mov word ptr es:[bx+P_FRAME],0x1
    asm push word ptr p[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0x4
L27f5:
    asm push 0xc
    asm push 0x0
    asm push 0x18
    asm push 0x0
    asm push word ptr p[2]
    asm push word ptr p
    CALL(activate_nearby);
    asm add sp,0xc
    return;
L280d:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm push word ptr p[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0x4
}
