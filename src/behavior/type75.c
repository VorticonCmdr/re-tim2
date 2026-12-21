#include "behave.h"

signed char anchor_x_75[][5] = {{34,35,37,39,41}, {2,1,-1,-3,-5}};

void reset_72(PartPtr p);

/* 2354:8912 | Type 75 */
void reset_75(PartPtr p)
{
    _SI = _SI;  /* Preserve the original SI save and restore. */
    asm cmp word ptr [behavior_state+278],0x0
    asm jnz L8951
    asm push 0x3
    asm push word ptr [part_anims+150]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+278],ax
    asm push 0x2
    asm push word ptr [part_anims+150]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [part_frames+50],ax
    asm push -0x1
    asm push word ptr [part_anims+150]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+280],ax
L8951:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm sar ax,1
    _DI = _AX;
    asm cmp ax,0x4
    asm jng L8964
    asm mov di,0x4
L8964:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L8974
    asm mov al,byte ptr [anchor_x_75+5+di]
    asm jmp L897b
L8974:
    asm les bx,dword ptr p
    asm mov al,byte ptr [anchor_x_75+di]
L897b:
    asm mov es:[bx+P_ANCHOR],al
    asm les bx,dword ptr p
    asm mov byte ptr es:[bx+P_ANCHOR_Y],0x7
}

/* 2354:898B | Type 75 */
void update_75(PartPtr p)
{
    int local[5];
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L899f
    asm jmp L8bca
L899f:
    CURRENT->flags2 |= 0x40;
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+50]
    asm jl L89cf
    asm test byte ptr [render_flags],0x1
    asm jnz L89cf
    asm cmp word ptr es:[bx+P_FRAME],0x1b
    asm jnz L89c4
    asm mov word ptr es:[bx+P_FRAME],0x20
    asm jmp L89d6
L89c4:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x1b
    asm jmp L89d6
L89cf:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
L89d6:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+278]
    asm jnl L89ee
    asm push word ptr p[2]
    asm push bx
    CALL(reset_75);
    asm add sp,0x4
L89ee:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+278]
    asm jz L89fe
    asm jmp L8b74
L89fe:
    asm mov si,es:[bx+P_ROPE]
    asm push 0x48
    CALL(reuse_part);
    asm add sp,0x2
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    _AX |= _DX;
    asm jnz L8a19
    asm jmp L8b74
L8a19:
    asm push 0x0
    asm push offset head_b
    asm push dx
    asm push word ptr local[0]
    CALL(insert_part);
    asm add sp,0x8
    asm les bx,dword ptr local[0]
    CURRENT->flags |= 0x10;
    asm mov es:[bx+P_ROPE],si
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_LINK_HI]
    asm mov ax,es:[bx+P_LINK]
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_LINK_HI],dx
    asm mov es:[bx+P_LINK],ax
    asm mov dx,es:[bx+P_LINK_HI]
    asm mov ax,es:[bx+P_LINK]
    asm mov word ptr local[6],dx
    asm mov word ptr local[4],ax
    asm push dx
    asm push ax
    asm push word ptr p[2]
    asm push word ptr p
    CALL(link_slot);
    asm add sp,0x8
    asm mov word ptr local[8],ax
    asm cmp ax,0xffff
    asm jz L8a88
    asm shl ax,0x2
    asm les bx,dword ptr local[4]
    _BX += _AX;
    asm mov dx,word ptr local[2]
    asm mov ax,word ptr local[0]
    asm mov es:[bx+P_LINK_HI],dx
    asm mov es:[bx+P_LINK],ax
L8a88:
    asm mov dx,[si+0x6]
    asm mov ax,[si+0x4]
    asm cmp dx,word ptr p[2]
    asm jnz L8aa6
    asm cmp ax,word ptr p
    asm jnz L8aa6
    asm mov dx,word ptr local[2]
    asm mov ax,word ptr local[0]
    asm mov [si+0x6],dx
    asm mov [si+0x4],ax
    asm jmp L8ab2
L8aa6:
    asm mov dx,word ptr local[2]
    asm mov ax,word ptr local[0]
    asm mov [si+0xa],dx
    asm mov [si+0x8],ax
L8ab2:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L8ad0
    asm les bx,dword ptr local[0]
    CURRENT->flags2 |= 0x10;
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0xfffa
    asm jmp L8ada
L8ad0:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x1c
L8ada:
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_X],ax
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_X]
    asm mov es:[bx+P_PREV_X],ax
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
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_Y],ax
    asm mov es:[bx+P_PREV_Y],ax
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
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(reset_72);
    asm add sp,0x8
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_ROPE],0x0
    asm mov word ptr es:[bx+P_LINK_HI],0x0
    asm mov word ptr es:[bx+P_LINK],0x0
L8b74:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+280]
    asm jnz L8b88
    asm mov ax,word ptr [part_frames+50]
    asm mov es:[bx+P_FRAME],ax
L8b88:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+50]
    asm jl L8bbc
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L8ba6
    asm push -0x2
    asm push -0x20
    asm push 0x28
    asm push 0x19
    asm jmp L8bae
L8ba6:
    asm push -0x2
    asm push -0x20
    asm push 0xa
    asm push -0x5
L8bae:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(activate_nearby);
    asm add sp,0xc
L8bbc:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x4
L8bca:;
}

/* 2354:8BCD | Type 75 */
void flip_75(PartPtr p, int direction)
{
    if (direction)
        p->flags2 ^= 0x10;
    reset_75(p);
    finish_part(p);
    mark_connections(p, 3);
    mark_part(p, 3);
    flag_part(p, 2);
}

/* 2354:8C1F | Type 75 */
void pull_75(PartPtr p, PartPtr other, int slot, int direction, int distance, long force)
{
    asm mov dx,word ptr [bp+0x10]
    asm les bx,dword ptr [bp+0xa]
    asm mov si,es:[bx+P_ROPE]
    asm cmp dx,0x1
    asm jnz L8c39
    asm inc word ptr [si+0x18]
    _AX ^= _AX;
    asm jmp L8ca6
L8c39:
    asm and dx,0x8018
    _AX = _DX;
    asm and ax,0x7fff
    _CX = _AX;
    asm les bx,dword ptr [bp+0xa]
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jnz L8c73
    asm cmp cx,0x8
    asm jz L8c87
    asm cmp cx,0x10
    asm jnz L8c62
    asm les bx,dword ptr [bp+0xa]
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L8c87
L8c62:
    asm cmp dx,0x10
    asm jnz L8ca4
    asm les bx,dword ptr [bp+0xa]
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L8ca4
    asm jmp L8c9b
L8c73:
    asm cmp cx,0x10
    asm jz L8c87
    asm cmp cx,0x8
    asm jnz L8c8c
    asm les bx,dword ptr [bp+0xa]
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz L8c8c
L8c87:
    asm mov ax,0x1
    asm jmp L8ca6
L8c8c:
    asm cmp dx,0x8
    asm jnz L8ca4
    asm les bx,dword ptr [bp+0xa]
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L8ca4
L8c9b:
    asm les bx,dword ptr [bp+0xa]
    asm mov word ptr es:[bx+P_STATE],0x1
L8ca4:
    _AX ^= _AX;
L8ca6:;
}
