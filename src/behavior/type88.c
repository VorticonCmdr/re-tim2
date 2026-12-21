#include "behave.h"

/* 2354:975E | Type 88 */
int collide_88(PartPtr p)
{
    int local[3];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov si,es:[bx+P_EDGE]
    _SI |= _SI;
    asm jz L9786
    asm cmp si,0x4
    asm jnz L97b0
L9786:
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(pipe_direction);
    asm add sp,0x4
    asm mov word ptr local[4],ax
    asm push ax
    asm push word ptr local[2]
    asm push word ptr local[0]
    asm push word ptr p[2]
    asm push word ptr p
    CALL(enter_pipe);
    asm add sp,0xa
    _AX ^= _AX;
    asm jmp L97b3
L97b0:
    asm mov ax,0x1
L97b3:;
    return _AX;
}

/* 2354:97B6 | Type 88 */
void reset_88(PartPtr p)
{
    asm cmp word ptr [part_frames+56],0x0
    asm jnz L97e2
    asm push 0x15
    asm push word ptr [part_anims+176]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [part_frames+56],ax
    asm push -0x1
    asm push word ptr [part_anims+176]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+328],ax
L97e2:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+56]
    asm jnl L9800
    asm mov bx,es:[bx+P_TYPE]
    _BX += _BX;
    asm mov bx,word ptr [part_types+bx]
    asm mov bx,[bx+0x46]
    asm mov ax,[bx]
    asm jmp L9813
L9800:
    asm les bx,dword ptr p
    asm mov bx,es:[bx+P_TYPE]
    _BX += _BX;
    asm mov bx,word ptr [part_types+bx]
    asm mov bx,[bx+0x46]
    asm mov ax,[bx+0x2]
L9813:
    asm les bx,dword ptr p
    asm mov es:[bx+P_STORAGE],ax
    asm push word ptr p[2]
    asm push word ptr p
    CALL(vertex_angles);
    asm add sp,0x4
}

/* 2354:982B | Type 88 */
void update_88(PartPtr p)
{
    if (render_flags & 1) {
        if (++p->frame == part_frames[28]) p->frame = 1;
        else if (p->frame == behavior_state[164]) p->frame = part_frames[28] + 1;
    }
}

/* 2354:9865 | Type 88 */
void flip_88(PartPtr p, int direction)
{
    asm cmp word ptr [bp+0xa],0xf
    asm jnz L98b5
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+56]
    asm jnl L9898
    asm mov ax,word ptr [part_frames+56]
    asm mov es:[bx+P_FRAME],ax
    asm test byte ptr es:[bx+P_FLAGS2],0x20
    asm jnz L988e
    CURRENT->flags2 |= 0x10;
L988e:
    asm les bx,dword ptr p
    CURRENT->flags2 &= ~0x20;
    asm jmp L98b5
L9898:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x0
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L98ad
    CURRENT->flags2 |= 0x20;
L98ad:
    asm les bx,dword ptr p
    CURRENT->flags2 &= ~0x10;
L98b5:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm mov es:[bx+P_SAVED_FRAME],ax
    asm push word ptr p[2]
    asm push bx
    CALL(reset_88);
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm push 0x3
    asm push word ptr p[2]
    asm push word ptr p
    CALL(mark_part);
    asm push 0x2
    asm push word ptr p[2]
    asm push word ptr p
    CALL(flag_part);
    asm add sp,0x14
}
