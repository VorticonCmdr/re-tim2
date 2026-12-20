#include "behave.h"

/* 2354:3F07 | Type 33 */
void reset_33(PartPtr p)
{
    int side = (p->flags2 & 0x10) ? 1 : 0;
    p->storage = part_types[33]->shared_storage[side];
    vertex_angles(p);
}

/* 2354:3F44 | Type 33 */
int collide_33(PartPtr p)
{
    int local[4];
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_TYPE],0x21
    asm jnz L3f90
    CURRENT->flags2 ^= 0x10;
    asm push word ptr p[2]
    asm push bx
    CALL(reset_33);
    asm add sp,0x4
    asm mov dx,word ptr p[2]
    asm mov ax,word ptr p
    asm mov word ptr local[6],dx
    asm mov word ptr local[4],ax
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov ax,es:[bx+P_IMPACT_ANGLE]
    asm add ax,0x8000
    _SI = _AX;
    asm jmp L3fb4
L3f90:
    asm mov dx,word ptr p[2]
    asm mov ax,word ptr p
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[6],dx
    asm mov word ptr local[4],ax
    asm mov si,es:[bx+P_IMPACT_ANGLE]
L3fb4:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0x4
    asm jz L3fcc
    asm cmp word ptr es:[bx+P_TYPE],0x4f
    asm jz L3fcc
    asm cmp word ptr es:[bx+P_TYPE],0x6d
    asm jnz L400c
L3fcc:
    asm les bx,dword ptr local[4]
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jnz L3fe8
    asm test si,0x8000
    asm jz L400c
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0x4f
    asm jnz L4003
    asm jmp L3ff8
L3fe8:
    asm test si,0x8000
    asm jnz L400c
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0x4f
    asm jnz L4003
L3ff8:
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0x2
    asm jmp L400c
L4003:
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0x1
L400c:
    asm mov ax,0x1
    return _AX;
}

/* 2354:4012 | Type 33 */
void update_33(PartPtr p)
{
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L4027
    asm mov word ptr es:[bx+P_VX],0x200
    asm jmp L4030
L4027:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_VX],0xfe00
L4030:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm push word ptr es:[bx+P_FRAME]
    asm push word ptr [part_anims+66]
    CALL(frame_end);
    asm add sp,0x4
    asm cmp ax,0xffff
    asm jnz L4055
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x0
L4055:;
}
