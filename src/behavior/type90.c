#include "behave.h"

signed char anchor_x_90[][9] = {{3,3,6,10,11,10,6,3,-1}, {66,66,63,56,55,56,60,63,67}};

/* 2354:9CFB | Type 90 */
void reset_90(PartPtr p)
{
    int local[1];
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x20
    asm jz L9d10
    asm mov ax,0x1
    asm jmp L9d12
L9d10:
    _AX ^= _AX;
L9d12:
    asm mov word ptr local[0],ax
    _AX += _AX;
    asm mov bx,word ptr [part_types+180]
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
    asm test byte ptr es:[bx+P_FLAGS2],0x20
    asm jz L9d56
    asm mov bx,es:[bx+P_FRAME]
    asm mov al,byte ptr [anchor_x_90+9+bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_ANCHOR_Y],al
    asm mov byte ptr es:[bx+P_HUB_Y],0xc
    asm jmp L9d6d
L9d56:
    asm les bx,dword ptr p
    asm mov bx,es:[bx+P_FRAME]
    asm mov al,byte ptr [anchor_x_90+bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_ANCHOR_Y],al
    asm mov byte ptr es:[bx+P_HUB_Y],0x39
L9d6d:
    asm les bx,dword ptr p
    asm mov byte ptr es:[bx+P_ANCHOR],0xb
    asm mov byte ptr es:[bx+P_HUB_X],0xa
    asm mov word ptr es:[bx+P_RADIUS],0x7
    asm push word ptr es:[bx+P_ROPE]
    CALL(update_rope);
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x6
}

/* 2354:9D99 | Type 90 */
void flip_90(PartPtr p, int direction)
{
    asm cmp word ptr [bp+0xa],0x0
    asm jz L9daa
    asm les bx,dword ptr p
    CURRENT->flags2 ^= 0x20;
L9daa:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(reset_90);
    asm push 0x3
    asm push word ptr p[2]
    asm push word ptr p
    CALL(mark_connections);
    asm push 0x3
    asm push word ptr p[2]
    asm push word ptr p
    CALL(mark_part);
    asm push 0x3
    asm push word ptr p[2]
    asm push word ptr p
    CALL(mark_connections);
    asm push 0x2
    asm push word ptr p[2]
    asm push word ptr p
    CALL(flag_part);
    asm add sp,0x1c
}

/* 2354:9DED | Type 90 */
void update_90(PartPtr p)
{
    int local[6];
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L9e02
    asm jmp L9f2f
L9e02:
    asm mov ax,es:[bx+P_FRAME]
    asm mov word ptr local[4],ax
    asm test byte ptr es:[bx+P_FLAGS2],0x20
    asm jz L9e19
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jng L9e23
    asm jmp L9e2c
L9e19:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jng L9e2c
L9e23:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm jmp L9e33
L9e2c:
    asm les bx,dword ptr p
    asm dec word ptr es:[bx+P_FRAME]
L9e33:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x9
    asm jnz L9e40
    asm jmp L9f15
L9e40:
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jnz L9e4a
    asm jmp L9f15
L9e4a:
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jnl L9e56
    asm add word ptr es:[bx+P_FRAME],0x9
L9e56:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x20
    asm jz L9e73
    asm mov bx,es:[bx+P_FRAME]
    asm mov al,byte ptr [anchor_x_90+9+bx]
    asm mov bx,word ptr local[4]
    asm cmp al,byte ptr [anchor_x_90+9+bx]
    asm jng L9e8c
    asm jmp L9e87
L9e73:
    asm les bx,dword ptr p
    asm mov bx,es:[bx+P_FRAME]
    asm mov al,byte ptr [anchor_x_90+bx]
    asm mov bx,word ptr local[4]
    asm cmp al,byte ptr [anchor_x_90+bx]
    asm jng L9e8c
L9e87:
    asm mov di,0x1
    asm jmp L9e8e
L9e8c:
    _DI ^= _DI;
L9e8e:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_ROPE]
    _SI = _AX;
    _AX |= _AX;
    asm jnz L9e9e
    asm jmp L9f22
L9e9e:
    asm mov dx,[si+0x6]
    asm mov ax,[si+0x4]
    asm cmp dx,word ptr p[2]
    asm jnz L9eb8
    asm cmp ax,word ptr p
    asm jnz L9eb8
    asm mov word ptr local[10],0x0
    asm mov al,[si+0x15]
    asm jmp L9ec0
L9eb8:
    asm mov word ptr local[10],0x1
    asm mov al,[si+0x14]
L9ec0:
    asm mov ah,0x0
    asm mov word ptr local[8],ax
    asm push di
    asm push word ptr local[10]
    asm push si
    CALL(rope_direction);
    asm add sp,0x6
    asm mov word ptr local[6],ax
    asm push si
    asm push word ptr p[2]
    asm push word ptr p
    CALL(rope_partner);
    asm add sp,0x6
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm push 0x88b
    asm push 0x8000
    asm push 0x0
    asm push word ptr local[6]
    asm push word ptr local[8]
    asm push dx
    asm push ax
    asm push word ptr p[2]
    asm push word ptr p
    asm les bx,dword ptr local[0]
    asm mov bx,es:[bx+P_TYPE]
    _BX += _BX;
    asm mov bx,word ptr [part_types+bx]
    asm call dword ptr [bx+0x14]
    asm add sp,0x12
    asm jmp L9f22
L9f15:
    asm les bx,dword ptr p
    _AX ^= _AX;
    asm mov es:[bx+P_STATE],ax
    asm mov es:[bx+P_FRAME],ax
L9f22:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(reset_90);
    asm add sp,0x4
L9f2f:;
}

/* 2354:9F33 | Type 90 */
void pull_90(PartPtr p, PartPtr other, int slot, int direction, int distance, long force)
{
    asm les bx,dword ptr [bp+0xa]
    asm mov si,es:[bx+P_ROPE]
    asm cmp word ptr [bp+0x10],0x1
    asm jnz L9f4b
    asm inc word ptr [si+0x18]
    _AX ^= _AX;
    asm jmp L9f4d
L9f4b:
    _AX ^= _AX;
L9f4d:;
}
