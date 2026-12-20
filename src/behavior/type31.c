#include "behave.h"

int delay_31 = 120;

/* 2354:39F3 | Type 31 */
int collide_31(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov cx,es:[bx+P_EDGE]
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L3a30
    asm mov bx,word ptr [part_types+62]
    asm mov ax,[bx+0x22]
    _AX -= _CX;
    asm add ax,0xfffe
    _CX = _AX;
    _AX |= _AX;
    asm jnl L3a30
    asm add cx,[bx+0x22]
L3a30:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_SPAN_A],0x0
    asm jnz L3a9a
    asm cmp cx,0x5
    asm jnl L3a6c
    asm mov word ptr es:[bx+P_SPAN_A],0x30
    asm mov word ptr es:[bx+P_STATE],0x0
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+116]
    asm jnl L3a60
    asm mov ax,word ptr [behavior_state+124]
    asm mov es:[bx+P_FRAME],ax
    asm jmp L3a9a
L3a60:
    asm les bx,dword ptr local[0]
    asm mov ax,word ptr [behavior_state+122]
    asm mov es:[bx+P_FRAME],ax
    asm jmp L3a9a
L3a6c:
    asm cmp cx,0x5
    asm jnz L3a9a
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+118]
    asm jl L3a9a
    asm cmp ax,word ptr [behavior_state+122]
    asm jnl L3a9a
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L3a90
    asm mov ax,0x800
    asm jmp L3a93
L3a90:
    asm mov ax,0xf800
L3a93:
    asm les bx,dword ptr p
    asm add es:[bx+P_VX],ax
L3a9a:
    asm mov ax,0x1
    return _AX;
}

/* 2354:3A9F | Type 31 */
void reset_31(PartPtr p)
{
    int local[1];
    asm cmp word ptr [behavior_state+114],0x0
    asm jnz L3b23
    asm push 0x3
    asm push word ptr [part_anims+62]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+114],ax
    asm push 0x4
    asm push word ptr [part_anims+62]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+116],ax
    asm push 0x9
    asm push word ptr [part_anims+62]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+118],ax
    asm push 0x5
    asm push word ptr [part_anims+62]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+120],ax
    asm push 0x7
    asm push word ptr [part_anims+62]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+122],ax
    asm push 0x8
    asm push word ptr [part_anims+62]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+124],ax
    asm push -0x1
    asm push word ptr [part_anims+62]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+126],ax
L3b23:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L3b32
    asm mov ax,0x1
    asm jmp L3b34
L3b32:
    _AX ^= _AX;
L3b34:
    asm mov word ptr local[0],ax
    _AX += _AX;
    asm mov bx,word ptr [part_types+62]
    asm add ax,[bx+0x46]
    _BX = _AX;
    asm mov ax,[bx]
    asm les bx,dword ptr p
    asm mov es:[bx+P_STORAGE],ax
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+116]
    asm jl L3b5c
    asm cmp ax,word ptr [behavior_state+124]
    asm jnz L3b7a
L3b5c:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L3b6a
    asm mov al,0x3
    asm jmp L3b6c
L3b6a:
    asm mov al,0x62
L3b6c:
    asm les bx,dword ptr p
    asm mov es:[bx+P_ANCHOR],al
    asm mov byte ptr es:[bx+P_ANCHOR_Y],0x42
    asm jmp L3b96
L3b7a:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L3b88
    asm mov al,0x9
    asm jmp L3b8a
L3b88:
    asm mov al,0x5c
L3b8a:
    asm les bx,dword ptr p
    asm mov es:[bx+P_ANCHOR],al
    asm mov byte ptr es:[bx+P_ANCHOR_Y],0x47
L3b96:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L3ba4
    asm mov al,0x47
    asm jmp L3ba6
L3ba4:
    asm mov al,0x22
L3ba6:
    asm les bx,dword ptr p
    asm mov es:[bx+P_HUB_X],al
    asm mov byte ptr es:[bx+P_HUB_Y],0x42
    asm mov word ptr es:[bx+P_RADIUS],0x7
    asm push word ptr p[2]
    asm push bx
    CALL(vertex_angles);
    asm add sp,0x4
}

/* 2354:3BC6 | Type 31 */
void update_31(PartPtr p)
{
    int local[2];
    asm push word ptr p[2]
    asm push word ptr p
    CALL(belt_partner);
    asm add sp,0x4
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    _AX |= _DX;
    asm jz L3c19
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS2_HI],0x8
    asm jnz L3c19
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+118]
    asm jl L3c10
    asm cmp ax,word ptr [behavior_state+122]
    asm jnl L3c10
    asm mov ax,es:[bx+P_STATE]
    _AX += _AX;
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_STATE],ax
    asm jmp L3c19
L3c10:
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0x0
L3c19:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_SPAN_A],0x0
    asm jz L3c98
    asm dec word ptr es:[bx+P_SPAN_A]
    asm cmp word ptr es:[bx+P_SPAN_A],0x0
    asm jnz L3c63
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+124]
    asm jl L3c3e
    asm jmp L3cf7
L3c3e:
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L3c4d
    asm mov word ptr es:[bx+P_STATE],0x1
    asm jmp L3c56
L3c4d:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0xffff
L3c56:
    asm les bx,dword ptr p
    asm mov ax,word ptr [behavior_state+120]
    asm mov es:[bx+P_FRAME],ax
    asm jmp L3d27
L3c63:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+124]
    asm jnz L3c7e
    asm mov ax,word ptr [behavior_state+122]
    asm mov es:[bx+P_FRAME],ax
    asm jmp L3d27
L3c7e:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+126]
    asm jz L3c8e
    asm jmp L3d27
L3c8e:
    asm mov ax,word ptr [behavior_state+124]
    asm mov es:[bx+P_FRAME],ax
    asm jmp L3d27
L3c98:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz L3cce
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+116]
    asm jnl L3cb4
    asm mov ax,word ptr [behavior_state+116]
    asm dec ax
    asm mov es:[bx+P_FRAME],ax
L3cb4:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+122]
    asm jnz L3d27
    asm mov ax,word ptr [behavior_state+120]
    asm mov es:[bx+P_FRAME],ax
    asm jmp L3d27
L3cce:
    asm test byte ptr [render_flags],0x1
    asm jz L3d27
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jz L3d02
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+116]
    asm jnl L3d27
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+116]
    asm jnz L3d27
L3cf7:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x0
    asm jmp L3d27
L3d02:
    asm dec word ptr [delay_31]
    asm cmp word ptr [delay_31],0x0
    asm jnl L3d27
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    CALL(random_word);
    asm mov bx,0xc8
    _DX ^= _DX;
    asm div bx
    asm add dx,0x28
    asm mov word ptr [delay_31],dx
L3d27:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,es:[bx+P_PREV_FRAME]
    asm jz L3d4a
    asm push word ptr p[2]
    asm push bx
    CALL(reset_31);
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x8
L3d4a:;
}

/* 2354:3D4C | Type 31 */
void flip_31(PartPtr p, int direction)
{
    if (direction)
        p->flags2 ^= 0x10;
    reset_31(p);
    finish_part(p);
    mark_connections(p, 3);
    mark_part(p, 3);
    flag_part(p, 2);
}

/* 2354:3D9E | Type 31 */
void pull_31(PartPtr p, PartPtr other, int slot, int direction, int distance, long force)
{
    asm mov dx,word ptr [bp+0x10]
    asm les bx,dword ptr [bp+0xa]
    asm mov si,es:[bx+P_ROPE]
    asm cmp dx,0x1
    asm jnz L3db8
    asm inc word ptr [si+0x18]
    _AX ^= _AX;
    asm jmp L3e25
L3db8:
    asm and dx,0x8006
    _AX = _DX;
    asm and ax,0x7fff
    _CX = _AX;
    asm cmp cx,0x2
    asm jz L3df7
    asm cmp cx,0x4
    asm jnz L3dfc
    asm les bx,dword ptr [bp+0xa]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+124]
    asm jnz L3de3
    asm mov ax,word ptr [behavior_state+122]
    asm mov es:[bx+P_FRAME],ax
    asm jmp L3dfc
L3de3:
    asm les bx,dword ptr [bp+0xa]
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L3df7
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+116]
    asm jl L3dfc
L3df7:
    asm mov ax,0x1
    asm jmp L3e25
L3dfc:
    asm cmp dx,0x4
    asm jnz L3e23
    asm les bx,dword ptr [bp+0xa]
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L3e23
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L3e1a
    asm mov word ptr es:[bx+P_STATE],0x1
    asm jmp L3e23
L3e1a:
    asm les bx,dword ptr [bp+0xa]
    asm mov word ptr es:[bx+P_STATE],0xffff
L3e23:
    _AX ^= _AX;
L3e25:;
}
