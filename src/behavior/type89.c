#include "behave.h"

signed char anchor_x_89[][9] = {{80,80,84,88,92,96,92,88,84}, {2,2,-2,-6,-10,-14,-10,-6,-2}};
int offsets_89[][3] = {{8,4,0}, {75,79,83}};

void activate_6(PartPtr p);
void activate_15(PartPtr p);

/* 2354:98F3 | Type 89 */
int collide_89(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jnz L994a
    asm les bx,dword ptr p
    asm mov cx,es:[bx+P_EDGE]
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L993d
    asm mov bx,word ptr [part_types+178]
    asm mov ax,[bx+0x22]
    _AX -= _CX;
    asm add ax,0xfffe
    _CX = _AX;
    _AX |= _AX;
    asm jnl L993d
    asm add cx,[bx+0x22]
L993d:
    _CX |= _CX;
    asm jnz L994a
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0x1
L994a:
    asm mov ax,0x1
    return _AX;
}

/* 2354:994F | Type 89 */
void reset_89(PartPtr p)
{
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L9962
    asm mov ax,0x2
    asm jmp L9964
L9962:
    _AX ^= _AX;
L9964:
    _SI = _AX;
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x3
    asm jng L9971
    asm inc si
L9971:
    _AX = _SI;
    _AX += _AX;
    asm mov bx,word ptr [part_types+178]
    asm add ax,[bx+0x46]
    _BX = _AX;
    asm mov ax,[bx]
    asm les bx,dword ptr p
    asm mov es:[bx+P_STORAGE],ax
    asm push word ptr p[2]
    asm push bx
    CALL(vertex_angles);
    asm add sp,0x4
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L99b4
    asm mov bx,es:[bx+P_FRAME]
    asm mov al,byte ptr [anchor_x_89+9+bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_ANCHOR],al
    asm mov byte ptr es:[bx+P_HUB_X],0x25
    asm jmp L99cb
L99b4:
    asm les bx,dword ptr p
    asm mov bx,es:[bx+P_FRAME]
    asm mov al,byte ptr [anchor_x_89+bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_ANCHOR],al
    asm mov byte ptr es:[bx+P_HUB_X],0x2d
L99cb:
    asm les bx,dword ptr p
    asm mov byte ptr es:[bx+P_ANCHOR_Y],0xc
    asm mov byte ptr es:[bx+P_HUB_Y],0x1f
    asm mov word ptr es:[bx+P_RADIUS],0x7
    asm push word ptr es:[bx+P_ROPE]
    CALL(update_rope);
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x6
}

/* 2354:99F8 | Type 89 */
void flip_89(PartPtr p, int direction)
{
    if (direction)
        p->flags2 ^= 0x10;
    reset_89(p);
    mark_part(p, 3);
    mark_connections(p, 3);
    flag_part(p, 2);
}

/* 2354:9A3F | Type 89 */
void pull_89(PartPtr p, PartPtr other, int slot, int direction, int distance, long force)
{
    asm mov dx,word ptr [bp+0x10]
    asm cmp dx,0x1
    asm jnz L9a58
    asm les bx,dword ptr [bp+0xa]
    asm mov bx,es:[bx+P_ROPE]
    asm inc word ptr [bx+0x18]
    _AX ^= _AX;
    return;
L9a58:
    _DX &= 0x18;
    asm les bx,dword ptr [bp+0xa]
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L9a6c
    asm cmp dx,0x8
    asm jnz L9a7a
    asm jmp L9a71
L9a6c:
    asm cmp dx,0x10
    asm jnz L9a7a
L9a71:
    asm les bx,dword ptr [bp+0xa]
    asm mov word ptr es:[bx+P_STATE],0x1
L9a7a:
    _AX ^= _AX;
}

/* 2354:9A7E | Type 89 */
void update_89(PartPtr p)
{
    int local[10];
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L9a9a
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jnz L9a9a
    asm jmp L9cf7
L9a9a:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm cmp word ptr es:[bx+P_FRAME],0x6
    asm jg L9aab
    asm jmp L9b9c
L9aab:
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L9ade
    asm push 0x12
    asm push 0x7
    asm mov bx,es:[bx+P_FRAME]
    _BX += _BX;
    asm mov ax,offset offsets_89+6
    asm add ax,0xfff2
    _BX += _AX;
    asm push word ptr [bx]
    asm push 0x40
    asm push 0x1000
    asm push word ptr p[2]
    asm push word ptr p
    CALL(find_in_box);
    asm add sp,0xe
    asm mov di,0x1000
    asm jmp L9b0b
L9ade:
    asm push 0x12
    asm push 0x7
    asm push 0x14
    asm les bx,dword ptr p
    asm mov bx,es:[bx+P_FRAME]
    _BX += _BX;
    asm mov ax,offset offsets_89
    asm add ax,0xfff2
    _BX += _AX;
    asm push word ptr [bx]
    asm push 0x1000
    asm push word ptr p[2]
    asm push word ptr p
    CALL(find_in_box);
    asm add sp,0xe
    asm mov di,0xf000
L9b0b:
    asm les bx,dword ptr p
    asm jmp L9b81
L9b10:
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS_HI],0x10
    asm jz L9b3d
    asm add es:[bx+P_VX],di
    asm push word ptr local[2]
    asm push bx
    CALL(limit_velocity);
    asm add sp,0x4
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0x36
    asm jnz L9b7e
    asm mov word ptr es:[bx+P_SPAN_A],0x1
    asm jmp L9b7e
L9b3d:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_TYPE]
    asm cmp ax,0x6
    asm jz L9b65
    asm cmp ax,0xf
    asm jz L9b55
    asm cmp ax,0x4e
    asm jz L9b75
    asm jmp L9b7e
L9b55:
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(activate_15);
    asm add sp,0x4
    asm jmp L9b7e
L9b65:
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(activate_6);
    asm add sp,0x4
    asm jmp L9b7e
L9b75:
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0x1
L9b7e:
    asm les bx,dword ptr local[0]
L9b81:
    asm mov dx,es:[bx+P_EFFECT_NEXT_HI]
    asm mov ax,es:[bx+P_EFFECT_NEXT]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov ax,word ptr local[0]
    asm or ax,word ptr local[2]
    asm jz L9b9c
    asm jmp L9b10
L9b9c:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x9
    asm jl L9ba9
    asm jmp L9cda
L9ba9:
    asm push word ptr p[2]
    asm push bx
    CALL(reset_89);
    asm add sp,0x4
    asm push word ptr p[2]
    asm push word ptr p
    CALL(belt_partner);
    asm add sp,0x4
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    _AX |= _DX;
    asm jz L9c14
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x2
    asm jl L9bdd
    asm cmp word ptr es:[bx+P_FRAME],0x7
    asm jng L9be8
L9bdd:
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0x0
    asm jmp L9c14
L9be8:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L9c04
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS2_HI],0x8
    asm jnz L9c14
    asm mov word ptr es:[bx+P_STATE],0xfffe
    asm jmp L9c14
L9c04:
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS2_HI],0x8
    asm jnz L9c14
    asm mov word ptr es:[bx+P_STATE],0x2
L9c14:
    asm mov word ptr local[18],0xffff
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_ROPE]
    _SI = _AX;
    _AX |= _AX;
    asm jnz L9c29
    asm jmp L9cf7
L9c29:
    asm mov dx,[si+0x6]
    asm mov ax,[si+0x4]
    asm cmp dx,word ptr p[2]
    asm jnz L9c43
    asm cmp ax,word ptr p
    asm jnz L9c43
    asm mov word ptr local[16],0x0
    asm mov al,[si+0x15]
    asm jmp L9c4b
L9c43:
    asm mov word ptr local[16],0x1
    asm mov al,[si+0x14]
L9c4b:
    asm mov ah,0x0
    asm mov word ptr local[14],ax
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FORCE_HI],0x0
    asm jl L9c70
    asm jg L9c63
    asm cmp word ptr es:[bx+P_FORCE],0x0
    asm jna L9c70
L9c63:
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_FORCE_HI]
    asm mov ax,es:[bx+P_FORCE]
    asm jmp L9c82
L9c70:
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_FORCE_HI]
    asm mov ax,es:[bx+P_FORCE]
    asm neg dx
    asm neg ax
    asm sbb dx,0x0
L9c82:
    asm mov word ptr local[10],dx
    asm mov word ptr local[8],ax
    asm push word ptr local[18]
    asm push word ptr local[16]
    asm push si
    CALL(rope_direction);
    asm add sp,0x6
    asm mov word ptr local[12],ax
    asm push si
    asm push word ptr p[2]
    asm push word ptr p
    CALL(rope_partner);
    asm add sp,0x6
    asm mov word ptr local[6],dx
    asm mov word ptr local[4],ax
    asm push word ptr local[10]
    asm push word ptr local[8]
    asm push 0x0
    asm push word ptr local[12]
    asm push word ptr local[14]
    asm push dx
    asm push ax
    asm push word ptr p[2]
    asm push word ptr p
    asm les bx,dword ptr local[4]
    asm mov bx,es:[bx+P_TYPE]
    _BX += _BX;
    asm mov bx,word ptr [part_types+bx]
    asm call dword ptr [bx+0x14]
    asm add sp,0x12
    asm jmp L9cf7
L9cda:
    asm les bx,dword ptr p
    _AX ^= _AX;
    asm mov es:[bx+P_SPAN_A],ax
    asm mov es:[bx+P_STATE],ax
    asm mov es:[bx+P_FRAME],ax
    asm push word ptr p[2]
    asm push bx
    CALL(reset_89);
    asm add sp,0x4
L9cf7:;
}
