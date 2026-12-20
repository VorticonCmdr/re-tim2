#include "behave.h"

int offsets_55[] = {-20, 10};

void activate_55(PartPtr p);

/* 2354:6FC5 | Type 55 */
int collide_55(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm cmp word ptr es:[bx+P_TYPE],0x14
    asm jnz L6fef
    asm push dx
    asm push ax
    CALL(activate_55);
    asm add sp,0x4
L6fef:
    asm mov ax,0x1
    return _AX;
}

/* 2354:6FF4 | Type 55 */
void reset_55(PartPtr p)
{
    p->storage = part_types[55]->shared_storage[0];
    vertex_angles(p);
}

/* 2354:7018 | Type 55 */
void update_55(PartPtr p)
{
    if (p->state) {
        p->frame++;
        if (frame_end(part_anims[55], p->frame) == -1)
            activate_55(p);
        else
            finish_part(p);
    }
}

/* 2354:705E */
void activate_55(PartPtr p)
{
    int local[2];
    _SI ^= _SI;
    asm jmp L7118
L706a:
    asm push 0x29
    CALL(reuse_part);
    asm add sp,0x2
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    _AX |= _DX;
    asm jnz L7081
    asm jmp L7120
L7081:
    asm push 0x0
    asm push offset head_a
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(insert_part);
    asm les bx,dword ptr local[0]
    CURRENT->flags |= 0x10;
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_X],ax
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    _BX = _SI;
    _BX += _BX;
    asm sub ax,word ptr [offsets_55+bx]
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
    asm inc si
L7118:
    asm cmp si,0x2
    asm jnl L7120
    asm jmp L706a
L7120:
    asm push 0x3
    asm push word ptr p[2]
    asm push word ptr p
    CALL(mark_part);
    asm add sp,0x6
    asm les bx,dword ptr p
    asm or word ptr es:[bx+P_FLAGS2],0x2000
    asm push -0x1
    asm push word ptr [part_anims+110]
    CALL(anim_start);
    asm add sp,0x4
    asm dec ax
    asm les bx,dword ptr p
    asm mov es:[bx+P_FRAME],ax
}
