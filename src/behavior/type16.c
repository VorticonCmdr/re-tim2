#include "behave.h"

int threshold_16 = 2;

/* 2354:1E58 | Type 16 */
int collide_16(PartPtr p)
{
    PartPtr other = p->neighbor;
    int edge = p->edge;
    if (other->flags2 & 0x10) {
        if ((edge = part_types[16]->vertex_count - edge - 2) < 0)
            edge += part_types[16]->vertex_count;
    }
    if (!edge || edge == 2) other->state = 1;
    return 1;
}

/* 2354:1EAC | Type 16 */
void reset_16(PartPtr p)
{
    int frame = ((p->flags2 & 0x10) ? 3 : 0) + p->frame;
    p->storage = part_types[16]->shared_storage[frame];
    vertex_angles(p);
}

/* 2354:1EF0 | Type 16 */
void flip_16(PartPtr p, int direction)
{
    if (direction)
        p->flags2 ^= 0x10;
    reset_16(p);
    finish_part(p);
    mark_part(p, 3);
    flag_part(p, 2);
}

/* 2354:1F35 | Type 16 */
void update_16(PartPtr p)
{
    int local[6];
    asm les bx,dword ptr p
    CURRENT->flags2 |= 0x40;
    asm cmp word ptr es:[bx+P_STATE],0x1
    asm jz L1f4f
    asm jmp L2095
L1f4f:
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [threshold_16]
    asm jnz L1f5c
    asm jmp L2095
L1f5c:
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_HEIGHT]
    asm sar ax,1
    asm mov word ptr local[8],ax
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L1f95
    asm add ax,0xa
    asm push ax
    asm mov ax,word ptr local[8]
    asm add ax,0xfffa
    asm push ax
    asm push 0x0
    asm push -0x80
    asm push 0x3000
    asm push word ptr p[2]
    asm push bx
    CALL(find_in_box);
    asm add sp,0xe
    asm mov word ptr local[10],0xec00
    asm jmp L1fc6
L1f95:
    asm mov ax,word ptr local[8]
    asm add ax,0xa
    asm push ax
    asm mov ax,word ptr local[8]
    asm add ax,0xfffa
    asm push ax
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_WIDTH]
    asm add ax,0x80
    asm push ax
    asm push word ptr es:[bx+P_WIDTH]
    asm push 0x3000
    asm push word ptr p[2]
    asm push bx
    CALL(find_in_box);
    asm add sp,0xe
    asm mov word ptr local[10],0x1400
L1fc6:
    asm les bx,dword ptr p
    asm jmp L207a
L1fcc:
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS_HI],0x10
    asm jnz L1fd9
    asm jmp L2060
L1fd9:
    asm mov ax,es:[bx+P_SEPARATION_X]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm mov dx,0x100
    _DX -= _AX;
    _DI = _DX;
    asm push dx
    asm push word ptr local[10]
    CALL(signed_product);
    asm add sp,0x4
    asm mov word ptr local[6],dx
    asm mov word ptr local[4],ax
    asm mov cl,0x7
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
    asm jz L204c
    asm cmp word ptr es:[bx+P_TYPE],0x4e
    asm jz L204c
    asm cmp word ptr es:[bx+P_TYPE],0x8a
    asm jnz L2077
L204c:
    asm les bx,dword ptr local[0]
    _AX ^= _AX;
    asm mov es:[bx+P_SPAN_B],ax
    asm mov es:[bx+P_STATE],ax
    asm mov es:[bx+P_FRAME],ax
    asm jmp L2077
L2060:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0x28
    asm jnz L2077
    asm mov word ptr es:[bx+P_STATE],0x1
    asm mov word ptr es:[bx+P_SPAN_B],0x14
L2077:
    asm les bx,dword ptr local[0]
L207a:
    asm mov dx,es:[bx+P_EFFECT_NEXT_HI]
    asm mov ax,es:[bx+P_EFFECT_NEXT]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov ax,word ptr local[0]
    asm or ax,word ptr local[2]
    asm jz L2095
    asm jmp L1fcc
L2095:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,es:[bx+P_PREV_FRAME]
    asm jz L20b8
    asm push word ptr p[2]
    asm push bx
    CALL(reset_16);
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x8
L20b8:;
}
