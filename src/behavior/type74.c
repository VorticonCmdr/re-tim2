#include "behave.h"

void activate_74(PartPtr p);

/* 2354:8777 | Type 74 */
int collide_74(PartPtr p)
{
    PartPtr other = p->neighbor;
    activate_74(other);
    return 1;
}

/* 2354:879F | Type 74 */
void update_74(PartPtr p)
{
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm or ax,es:[bx+P_NEIGHBOR_HI]
    asm jz L87d9
    asm mov ax,es:[bx+P_VX]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm push ax
    asm mov ax,es:[bx+P_VY]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm pop dx
    _DX += _AX;
    asm cmp dx,0x200
    asm jng L87d9
    asm push word ptr p[2]
    asm push bx
    CALL(activate_74);
    asm add sp,0x4
L87d9:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2_HI],0x20
    asm jnz L880b
    asm test byte ptr [render_flags],0x1
    asm jz L880b
    asm inc word ptr es:[bx+P_FRAME]
    asm push word ptr es:[bx+P_FRAME]
    asm push word ptr [part_anims+148]
    CALL(frame_end);
    asm add sp,0x4
    _AX |= _AX;
    asm jz L880b
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x1
L880b:;
}

/* 2354:880D | Type 74 */
void reset_74(PartPtr p)
{
    p->storage = part_types[74]->shared_storage[0];
    vertex_angles(p);
}

/* 2354:8831 */
void activate_74(PartPtr p)
{
    int local[2];
    asm push 0x29
    CALL(create_part);
    asm add sp,0x2
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    _AX |= _DX;
    asm jnz L884e
    asm jmp L88e2
L884e:
    asm push 0x0
    asm push offset head_a
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(insert_part);
    asm les bx,dword ptr local[0]
    CURRENT->flags |= 0x10;
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0xffdc
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_X],ax
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    asm add ax,0xfff2
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_Y],ax
    asm mov ax,es:[bx+P_X]
    asm cwd
    asm mov es:[bx+P_FIXED_X_HI],dx
    asm mov es:[bx+P_FIXED_X],ax
    asm mov dx,es:[bx+P_FIXED_X_HI]
    asm mov ax,es:[bx+P_FIXED_X]
    asm mov cl,0x9
    CALL(shift_left_long);
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_FIXED_X_HI],dx
    asm mov es:[bx+P_FIXED_X],ax
    asm mov ax,es:[bx+P_Y]
    asm cwd
    asm mov es:[bx+P_FIXED_Y_HI],dx
    asm mov es:[bx+P_FIXED_Y],ax
    asm mov dx,es:[bx+P_FIXED_Y_HI]
    asm mov ax,es:[bx+P_FIXED_Y]
    asm mov cl,0x9
    CALL(shift_left_long);
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_FIXED_Y_HI],dx
    asm mov es:[bx+P_FIXED_Y],ax
    asm push word ptr local[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0xc
L88e2:
    asm push 0x3
    asm push word ptr p[2]
    asm push word ptr p
    CALL(mark_part);
    asm add sp,0x6
    asm les bx,dword ptr p
    asm or word ptr es:[bx+P_FLAGS2],0x2000
    asm push 0x3
    asm push word ptr [part_anims+148]
    CALL(anim_start);
    asm add sp,0x4
    asm les bx,dword ptr p
    asm mov es:[bx+P_FRAME],ax
}
