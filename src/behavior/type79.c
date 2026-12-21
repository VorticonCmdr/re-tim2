#include "behave.h"

/* 2354:8DF2 | Type 79 */
int collide_79(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm cmp word ptr es:[bx+P_TYPE],0x14
    asm jnz L8e1b
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0x2
L8e1b:
    asm mov ax,0x1
    return _AX;
}

/* 2354:8E20 | Type 79 */
void reset_79(PartPtr p)
{
    asm les bx,dword ptr p
    asm mov byte ptr es:[bx+P_CONTACT],0x11
    asm mov byte ptr es:[bx+P_CONTACT_Y],0x3b
    asm mov byte ptr es:[bx+P_ANCHOR],0x11
    asm mov byte ptr es:[bx+P_ANCHOR_Y],0x52
    asm mov si,word ptr [part_types+158]
    asm mov si,[si+0x46]
    asm mov ax,[si]
    asm mov es:[bx+P_STORAGE],ax
    asm push word ptr p[2]
    asm push bx
    CALL(vertex_angles);
    asm add sp,0x4
    asm cmp word ptr [behavior_state+284],0x0
    asm jnz L8ea2
    asm push 0x4
    asm push word ptr [part_anims+158]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+284],ax
    asm push 0x2
    asm push word ptr [part_anims+158]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+286],ax
    asm push 0x3
    asm push word ptr [part_anims+158]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+288],ax
    asm push -0x1
    asm push word ptr [part_anims+158]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+290],ax
L8ea2:;
}

/* 2354:8EA5 | Type 79 */
void update_79(PartPtr p)
{
    int local[5];
    _SI = _SI;  /* Preserve the original SI save and restore. */
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L8ec5
    asm cmp word ptr es:[bx+P_SPAN_B],0x14
    asm jng L8ec5
    asm mov word ptr es:[bx+P_STATE],0x1
L8ec5:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x2
    asm jz L8ed2
    asm jmp L909f
L8ed2:
    asm add word ptr es:[bx+P_VY],0x400
    asm cmp word ptr es:[bx+P_VY],0x2000
    asm jng L8ee6
    asm mov word ptr es:[bx+P_VY],0x2000
L8ee6:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+284]
    asm jl L8ef6
    asm jmp L9055
L8ef6:
    asm mov word ptr es:[bx+P_STORAGE],0x0
    asm mov ax,word ptr [behavior_state+284]
    asm mov es:[bx+P_FRAME],ax
    asm mov ax,es:[bx+P_ROPE]
    _DI = _AX;
    _AX |= _AX;
    asm jnz L8f11
    asm jmp L905c
L8f11:
    asm push 0x31
    CALL(reuse_part);
    asm add sp,0x2
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    _AX |= _DX;
    asm jnz L8f28
    asm jmp L905c
L8f28:
    asm push 0x0
    asm push offset head_b
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(insert_part);
    asm add sp,0x8
    asm les bx,dword ptr local[0]
    CURRENT->flags |= 0x10;
    asm mov es:[bx+P_ROPE],di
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
    asm jz L8f99
    asm shl ax,0x2
    asm les bx,dword ptr local[4]
    _BX += _AX;
    asm mov dx,word ptr local[2]
    asm mov ax,word ptr local[0]
    asm mov es:[bx+P_LINK_HI],dx
    asm mov es:[bx+P_LINK],ax
L8f99:
    asm mov dx,[di+0x6]
    asm mov ax,[di+0x4]
    asm cmp dx,word ptr p[2]
    asm jnz L8fc4
    asm cmp ax,word ptr p
    asm jnz L8fc4
    asm mov dx,word ptr local[2]
    asm mov ax,word ptr local[0]
    asm mov [di+0x6],dx
    asm mov [di+0x4],ax
    asm les bx,dword ptr local[0]
    asm mov ax,[di+0x1e]
    asm mov es:[bx+P_X],ax
    asm mov ax,[di+0x20]
    asm jmp L8fdd
L8fc4:
    asm mov dx,word ptr local[2]
    asm mov ax,word ptr local[0]
    asm mov [di+0xa],dx
    asm mov [di+0x8],ax
    asm les bx,dword ptr local[0]
    asm mov ax,[di+0x22]
    asm mov es:[bx+P_X],ax
    asm mov ax,[di+0x24]
L8fdd:
    asm mov es:[bx+P_Y],ax
    asm les bx,dword ptr local[0]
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
    asm add sp,0x4
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_ROPE],0x0
    asm mov word ptr es:[bx+P_LINK_HI],0x0
    asm mov word ptr es:[bx+P_LINK],0x0
    asm jmp L905c
L9055:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
L905c:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+290]
    asm jl L908f
    asm mov ax,word ptr [behavior_state+288]
    asm mov es:[bx+P_FRAME],ax
    asm cmp word ptr es:[bx+P_Y],0x190
    asm jng L908f
    asm push 0x3
    asm push word ptr p[2]
    asm push bx
    CALL(mark_part);
    asm add sp,0x6
    asm les bx,dword ptr p
    asm or word ptr es:[bx+P_FLAGS2],0x2000
L908f:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x4
    asm jmp L9103
L909f:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x1
    asm jnz L9103
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+284]
    asm jl L90ce
    asm test byte ptr [render_flags],0x1
    asm jz L90c6
    asm mov word ptr es:[bx+P_FRAME],0x1
    asm jmp L90ce
L90c6:
    asm les bx,dword ptr p
    asm sub word ptr es:[bx+P_FRAME],0x2
L90ce:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x4
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_VY],0xf800
    asm jng L90ed
    asm sub word ptr es:[bx+P_VY],0x200
L90ed:
    asm push 0x3e
    asm push 0x31
    asm push 0x15
    asm push 0xd
    asm push word ptr p[2]
    asm push word ptr p
    CALL(activate_nearby);
    asm add sp,0xc
L9103:;
}

/* 2354:9107 | Type 79 */
void pull_79(PartPtr p, PartPtr other, int slot, int direction, int distance, long force)
{
    asm les bx,dword ptr [bp+0xa]
    asm mov si,es:[bx+P_ROPE]
    asm cmp word ptr [bp+0x10],0x1
    asm jnz L911f
    asm inc word ptr [si+0x18]
    _AX ^= _AX;
    asm jmp L917a
L911f:
    asm les bx,dword ptr [bp+0xa]
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L9173
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_TYPE],0x3
    asm jz L913b
    asm cmp word ptr es:[bx+P_TYPE],0x8b
    asm jnz L9154
L913b:
    asm les bx,dword ptr [bp+0xa]
    asm mov dx,es:[bx+P_FORCE_HI]
    asm mov ax,es:[bx+P_FORCE]
    asm cmp dx,word ptr [bp+0x16]
    asm jl L9178
    asm jg L9173
    asm cmp ax,word ptr [bp+0x14]
    asm jna L9178
    asm jmp L9173
L9154:
    asm les bx,dword ptr [bp+0xa]
    asm mov dx,es:[bx+P_FORCE_HI]
    asm mov ax,es:[bx+P_FORCE]
    asm add ax,es:[bx+P_FORCE]
    asm adc dx,es:[bx+P_FORCE_HI]
    asm cmp dx,word ptr [bp+0x16]
    asm jl L9178
    asm jg L9173
    asm cmp ax,word ptr [bp+0x14]
    asm jna L9178
L9173:
    asm mov ax,0x1
    asm jmp L917a
L9178:
    _AX ^= _AX;
L917a:;
}
