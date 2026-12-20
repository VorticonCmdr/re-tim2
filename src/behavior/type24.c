#include "behave.h"

/* 2354:2C3A | Type 24 */
void reset_24(PartPtr p)
{
    int side = (p->flags2 & 0x10) ? 1 : 0;
    p->storage = part_types[24]->shared_storage[side];
    vertex_angles(p);
}

/* 2354:2C77 | Type 24 */
void update_24(PartPtr p)
{
    int local[5];
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L2c8c
    asm jmp L2e16
L2c8c:
    asm test byte ptr [render_flags],0x1
    asm jnz L2ca5
    asm cmp word ptr es:[bx+P_FRAME],0x2
    asm jz L2cd5
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x2
    asm jmp L2cde
L2ca5:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jnz L2cb7
    asm mov word ptr es:[bx+P_FRAME],0x2
    asm jmp L2cbe
L2cb7:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
L2cbe:
    asm les bx,dword ptr p
    asm push word ptr es:[bx+P_FRAME]
    asm push word ptr [part_anims+48]
    CALL(frame_end);
    asm add sp,0x4
    _AX |= _AX;
    asm jz L2cde
L2cd5:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x1
L2cde:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L2d10
    asm push word ptr es:[bx+P_HEIGHT]
    asm push 0x0
    asm mov ax,es:[bx+P_WIDTH]
    asm add ax,0x100
    asm push ax
    asm push word ptr es:[bx+P_WIDTH]
    asm push 0x3000
    asm push word ptr p[2]
    asm push bx
    CALL(find_in_box);
    asm add sp,0xe
    asm mov word ptr local[8],0x1000
    asm jmp L2d32
L2d10:
    asm les bx,dword ptr p
    asm push word ptr es:[bx+P_HEIGHT]
    asm push 0x0
    asm push 0x0
    asm push 0xff00
    asm push 0x3000
    asm push word ptr p[2]
    asm push bx
    CALL(find_in_box);
    asm add sp,0xe
    asm mov word ptr local[8],0xf000
L2d32:
    asm les bx,dword ptr p
    asm jmp L2df9
L2d38:
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS_HI],0x20
    asm jz L2d6e
    asm cmp word ptr es:[bx+P_TYPE],0x28
    asm jz L2d4c
    asm jmp L2df6
L2d4c:
    asm mov ax,es:[bx+P_SEPARATION_X]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm cmp ax,0xc8
    asm jl L2d5e
    asm jmp L2df6
L2d5e:
    asm mov word ptr es:[bx+P_STATE],0x1
    asm mov word ptr es:[bx+P_SPAN_B],0x14
    asm jmp L2df6
L2d6e:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_SEPARATION_X]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm mov dx,0x100
    _DX -= _AX;
    _DI = _DX;
    asm push dx
    asm push word ptr local[8]
    CALL(signed_product);
    asm add sp,0x4
    asm mov word ptr local[6],dx
    asm mov word ptr local[4],ax
    asm mov cl,0x8
    CALL(shift_right_long);
    asm mov word ptr local[6],dx
    asm mov word ptr local[4],ax
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_MASS]
    asm cwd
    asm push dx
    asm push ax
    asm push word ptr local[6]
    asm push word ptr local[4]
    CALL(divide_long);
    _SI = _AX;
    asm les bx,dword ptr local[0]
    asm add es:[bx+P_VX],si
    asm push word ptr local[2]
    asm push bx
    CALL(limit_velocity);
    asm add sp,0x4
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0x2d
    asm jz L2de4
    asm cmp word ptr es:[bx+P_TYPE],0x4e
    asm jz L2de4
    asm cmp word ptr es:[bx+P_TYPE],0x8a
    asm jnz L2df6
L2de4:
    asm les bx,dword ptr local[0]
    _AX ^= _AX;
    asm mov es:[bx+P_SPAN_B],ax
    asm mov es:[bx+P_STATE],ax
    asm mov es:[bx+P_FRAME],ax
L2df6:
    asm les bx,dword ptr local[0]
L2df9:
    asm mov dx,es:[bx+P_EFFECT_NEXT_HI]
    asm mov ax,es:[bx+P_EFFECT_NEXT]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov ax,word ptr local[0]
    asm or ax,word ptr local[2]
    asm jz L2e14
    asm jmp L2d38
L2e14:
    asm jmp L2e1f
L2e16:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x0
L2e1f:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x4
}

/* 2354:2E31 | Type 24 */
void flip_24(PartPtr p, int direction)
{
    if (direction)
        p->flags2 ^= 0x10;
    reset_24(p);
    mark_part(p, 3);
    flag_part(p, 2);
}
