#include "behave.h"

/* 2354:522B | Type 39 */
int collide_39(PartPtr p)
{
    int local[3];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[4],dx
    asm mov word ptr local[2],ax
    asm mov ax,es:[bx+P_EDGE]
    asm mov word ptr local[0],ax
    asm cmp word ptr local[0],0x0
    asm jz L5255
    asm jmp L52df
L5255:
    asm test byte ptr es:[bx+P_FLAGS2_HI],0x10
    asm jz L525f
    asm jmp L52df
L525f:
    asm les bx,dword ptr local[2]
    asm mov word ptr es:[bx+P_STATE],0x1
    asm mov word ptr es:[bx+P_FRAME],0x0
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_NEIGHBOR_HI],0x0
    asm mov word ptr es:[bx+P_NEIGHBOR],0x0
    CURRENT->flags &= ~0x1;
    asm mov ax,es:[bx+P_Y]
    asm cwd
    asm mov es:[bx+P_FIXED_Y_HI],dx
    asm mov es:[bx+P_FIXED_Y],ax
    asm mov dx,es:[bx+P_FIXED_Y_HI]
    asm mov ax,es:[bx+P_FIXED_Y]
    asm mov cl,0x9
    CALL(shift_left_long);
    asm les bx,dword ptr p
    asm mov es:[bx+P_FIXED_Y_HI],dx
    asm mov es:[bx+P_FIXED_Y],ax
    asm les bx,dword ptr local[2]
    asm cmp word ptr es:[bx+P_FRAME],0x3
    asm jg L52db
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_VY]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    _DX ^= _DX;
    _DX -= _AX;
    asm mov es:[bx+P_VY],dx
    asm sub word ptr es:[bx+P_VY],0x800
    asm push word ptr p[2]
    asm push bx
    CALL(limit_velocity);
    asm add sp,0x4
L52db:
    _AX ^= _AX;
    return _AX;
L52df:
    asm mov ax,0x1
    return _AX;
}

/* 2354:52E4 | Type 39 */
void reset_39(PartPtr p)
{
    if (!behavior_state[82])
        behavior_state[82] = anim_start(part_anims[39], 4);
    p->storage = part_types[39]->shared_storage[0];
    vertex_angles(p);
}

/* 2354:5320 | Type 39 */
void update_39(PartPtr p)
{
    if (p->state && p->frame != behavior_state[82]) {
        if (++p->frame == behavior_state[82]) p->state = 0;
        finish_part(p);
    }
}
