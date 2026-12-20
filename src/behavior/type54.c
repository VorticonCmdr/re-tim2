#include "behave.h"

int steps_54[] = {2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2};
int offsets_54[] = {5, 2, 11, 5, 4, 4, 8, 10, 3};

/* 2354:68BD | Type 54 */
int collide_54(PartPtr p)
{
    int local[4];
    asm les bx,dword ptr p
    asm mov si,es:[bx+P_IMPACT_ANGLE]
    asm cmp word ptr es:[bx+P_TYPE],0x36
    asm jnz L68f1
    asm mov dx,word ptr p[2]
    asm mov ax,word ptr p
    asm mov word ptr local[6],dx
    asm mov word ptr local[4],ax
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm jmp L691a
L68f1:
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[6],dx
    asm mov word ptr local[4],ax
    asm mov dx,word ptr p[2]
    asm mov ax,word ptr p
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm les bx,dword ptr local[4]
    asm mov word ptr es:[bx+P_SPAN_A],0x1
L691a:
    asm les bx,dword ptr local[4]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+48]
    asm jnl L692a
    asm jmp L69c6
L692a:
    asm cmp ax,word ptr [behavior_state+210]
    asm jl L6933
    asm jmp L69c6
L6933:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0x27
    asm jnz L6940
    asm jmp L69f0
L6940:
    asm lea ax,[si-0x4000]
    asm test ah,0x80
    asm jnz L694c
    asm jmp L69f0
L694c:
    asm les bx,dword ptr local[4]
    asm cmp word ptr es:[bx+P_VY],0x1000
    asm jnl L6978
    asm mov ax,es:[bx+P_VX]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm cmp ax,0xc00
    asm jnl L6978
    asm mov ax,es:[bx+P_SAVED_FRAME]
    asm mov es:[bx+P_FRAME],ax
    _AX |= _AX;
    asm jz L699d
    asm inc word ptr es:[bx+P_FRAME]
    asm jmp L699d
L6978:
    asm les bx,dword ptr local[4]
    asm mov ax,word ptr [behavior_state+210]
    asm mov es:[bx+P_FRAME],ax
    asm cmp word ptr es:[bx+P_VY],0x1c00
    asm jng L6993
    asm mov word ptr es:[bx+P_SPAN_B],0x1
    asm jmp L699d
L6993:
    asm les bx,dword ptr local[4]
    asm mov word ptr es:[bx+P_SPAN_B],0x0
L699d:
    _SI |= _SI;
    asm jnz L69f0
    asm les bx,dword ptr local[4]
    asm mov word ptr es:[bx+P_VY],0x0
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0x5
    asm jnz L69bb
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L69f0
L69bb:
    asm les bx,dword ptr local[4]
    asm mov word ptr es:[bx+P_VX],0x0
    asm jmp L69f0
L69c6:
    asm les bx,dword ptr local[4]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+216]
    asm jz L69fe
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L69e2
    asm cmp si,0xe000
    asm jnl L69fe
    asm jmp L69e8
L69e2:
    asm cmp si,0x2000
    asm jng L69fe
L69e8:
    asm les bx,dword ptr local[4]
    CURRENT->flags2 ^= 0x10;
L69f0:
    asm push word ptr local[6]
    asm push word ptr local[4]
    CALL(finish_part);
    asm add sp,0x4
L69fe:
    asm mov ax,0x1
    return _AX;
}

/* 2354:6A04 | Type 54 */
void reset_54(PartPtr p)
{
    asm cmp word ptr [behavior_state+204],0x0
    asm jz L6a11
    asm jmp L6abb
L6a11:
    asm push 0x14
    asm push word ptr [part_anims+108]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+200],ax
    asm push 0x19
    asm push word ptr [part_anims+108]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+202],ax
    asm push 0x3
    asm push word ptr [part_anims+108]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+204],ax
    asm push 0xf
    asm push word ptr [part_anims+108]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+206],ax
    asm push 0x10
    asm push word ptr [part_anims+108]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+208],ax
    asm push 0x8
    asm push word ptr [part_anims+108]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [part_frames+48],ax
    asm push 0x9
    asm push word ptr [part_anims+108]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+210],ax
    asm push 0xb
    asm push word ptr [part_anims+108]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+212],ax
    asm push 0x33
    asm push word ptr [part_anims+108]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+214],ax
    asm push -0x1
    asm push word ptr [part_anims+108]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+216],ax
L6abb:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm mov es:[bx+P_SPAN_A],ax
    asm mov word ptr es:[bx+P_STATE],0x0
    asm mov bx,es:[bx+P_TYPE]
    _BX += _BX;
    asm mov bx,word ptr [part_types+bx]
    asm mov bx,[bx+0x46]
    asm push bx
    asm mov bx,word ptr p
    asm cmp ax,word ptr [behavior_state+216]
    asm jnz L6ae9
    asm mov ax,0x1
    asm jmp L6aeb
L6ae9:
    _AX ^= _AX;
L6aeb:
    _AX += _AX;
    asm pop bx
    _BX += _AX;
    asm mov ax,[bx]
    asm les bx,dword ptr p
    asm mov es:[bx+P_STORAGE],ax
    asm push word ptr p[2]
    asm push bx
    CALL(vertex_angles);
    asm add sp,0x4
}

/* 2354:6B08 | Type 54 */
void update_54(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+48]
    asm jl L6b20
    asm jmp L6e48
L6b20:
    asm mov dx,word ptr p[2]
    asm mov ax,word ptr p
    asm add ax,0x9a
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov ax,es:[bx+P_FLAGS3]
    asm and ax,0x800
    _SI = _AX;
    _SI |= _SI;
    asm jz L6b5c
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz L6b51
    asm mov ax,word ptr [part_frames+48]
    asm mov es:[bx+P_FRAME],ax
    asm sar word ptr es:[bx+P_VX],0x2
    asm jmp L6b95
L6b51:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x1
    asm jmp L6b9e
L6b5c:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_VY]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm cmp ax,0x600
    asm jng L6b95
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx]
    asm or ax,es:[bx+P_NEXT_HI]
    asm jnz L6b95
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x2
    asm jng L6b8c
    asm mov ax,word ptr [part_frames+48]
    asm mov es:[bx+P_FRAME],ax
    asm jmp L6b95
L6b8c:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_STATE]
    asm jmp L6b9e
L6b95:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x0
L6b9e:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+206]
    asm jz L6bb1
    asm cmp ax,word ptr [behavior_state+202]
    asm jnz L6be1
L6bb1:
    asm les bx,dword ptr p
    asm add word ptr es:[bx+P_Y],0x4
    asm push word ptr p[2]
    asm push bx
    CALL(overlaps_part);
    asm add sp,0x4
    _AX |= _AX;
    asm jnz L6bd9
    asm les bx,dword ptr p
    asm mov ax,word ptr [part_frames+48]
    asm mov es:[bx+P_FRAME],ax
    asm mov word ptr es:[bx+P_STATE],0x0
L6bd9:
    asm les bx,dword ptr p
    asm sub word ptr es:[bx+P_Y],0x4
L6be1:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+48]
    asm jnz L6bf1
    asm jmp L6e72
L6bf1:
    asm cmp word ptr es:[bx+P_SPAN_A],0x0
    asm jnz L6c51
    asm test byte ptr [render_flags],0x1
    asm jnz L6c03
    asm jmp L6e72
L6c03:
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+200]
    asm jnz L6c23
    CALL(random_word);
    asm test al,0x1
    asm jz L6c23
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x0
L6c23:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+202]
    asm jz L6c33
    asm jmp L6e72
L6c33:
    CALL(random_word);
    asm test al,0x1
    asm jz L6c45
    asm les bx,dword ptr p
    asm mov ax,word ptr [behavior_state+200]
    asm jmp L6e42
L6c45:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x0
    asm jmp L6e72
L6c51:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+206]
    asm jnl L6c62
    _DI ^= _DI;
    asm jmp L6c65
L6c62:
    asm mov di,0x1
L6c65:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+202]
    asm jg L6c7e
    asm mov ax,word ptr [behavior_state+202]
    asm inc ax
    asm mov es:[bx+P_FRAME],ax
L6c7e:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx]
    asm or ax,es:[bx+P_NEXT_HI]
    asm jz L6c9e
    asm les bx,es:[bx]
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz L6c9e
    asm cmp word ptr es:[bx+P_TYPE],0x5
    asm jnz L6c9e
    asm jmp L6e1c
L6c9e:
    _DI |= _DI;
    asm jnz L6ca5
    asm jmp L6d3c
L6ca5:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L6d02
    asm mov bx,es:[bx+P_FRAME]
    asm sub bx,word ptr [behavior_state+208]
    _BX += _BX;
    asm mov ax,word ptr [offsets_54+bx]
    asm mov bx,word ptr p
    asm sub es:[bx+P_X],ax
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx]
    asm or ax,es:[bx+P_NEXT_HI]
    asm jnz L6cd3
    asm jmp L6dec
L6cd3:
    asm cmp word ptr es:[bx+P_PREV_HI],0x0
    asm jnz L6cdd
    asm jmp L6dec
L6cdd:
    asm test byte ptr es:[bx+P_PREV_TOP],0x80
    asm jz L6ce7
    asm jmp L6dec
L6ce7:
    _SI |= _SI;
    asm jz L6cee
    asm jmp L6dec
L6cee:
    asm les bx,dword ptr p
    asm mov bx,es:[bx+P_FRAME]
    asm sub bx,word ptr [behavior_state+204]
    _BX += _BX;
    asm mov ax,word ptr [offsets_54+bx]
    asm jmp L6dbe
L6d02:
    asm les bx,dword ptr p
    asm mov bx,es:[bx+P_FRAME]
    asm sub bx,word ptr [behavior_state+208]
    _BX += _BX;
    asm mov ax,word ptr [offsets_54+bx]
    asm mov bx,word ptr p
    asm add es:[bx+P_X],ax
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx]
    asm or ax,es:[bx+P_NEXT_HI]
    asm jnz L6d29
    asm jmp L6dec
L6d29:
    asm test byte ptr es:[bx+P_PREV_TOP],0x80
    asm jnz L6d33
    asm jmp L6dec
L6d33:
    _SI |= _SI;
    asm jz L6d3a
    asm jmp L6dec
L6d3a:
    asm jmp L6dad
L6d3c:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L6d7e
    asm mov bx,es:[bx+P_FRAME]
    asm sub bx,word ptr [behavior_state+204]
    _BX += _BX;
    asm mov ax,word ptr [steps_54+bx]
    asm mov bx,word ptr p
    asm sub es:[bx+P_X],ax
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx]
    asm or ax,es:[bx+P_NEXT_HI]
    asm jnz L6d6a
    asm jmp L6dec
L6d6a:
    asm cmp word ptr es:[bx+P_PREV_HI],0x0
    asm jz L6dec
    asm test byte ptr es:[bx+P_PREV_TOP],0x80
    asm jnz L6dec
    _SI |= _SI;
    asm jnz L6dec
    asm jmp L6dad
L6d7e:
    asm les bx,dword ptr p
    asm mov bx,es:[bx+P_FRAME]
    asm sub bx,word ptr [behavior_state+204]
    _BX += _BX;
    asm mov ax,word ptr [steps_54+bx]
    asm mov bx,word ptr p
    asm add es:[bx+P_X],ax
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx]
    asm or ax,es:[bx+P_NEXT_HI]
    asm jz L6dec
    asm test byte ptr es:[bx+P_PREV_TOP],0x80
    asm jz L6dec
    _SI |= _SI;
    asm jnz L6dec
L6dad:
    asm les bx,dword ptr p
    asm mov bx,es:[bx+P_FRAME]
    asm sub bx,word ptr [behavior_state+204]
    _BX += _BX;
    asm mov ax,word ptr [steps_54+bx]
L6dbe:
    asm les bx,dword ptr p
    asm add es:[bx+P_Y],ax
    asm mov ax,es:[bx+P_Y]
    asm cwd
    asm mov es:[bx+P_FIXED_Y_HI],dx
    asm mov es:[bx+P_FIXED_Y],ax
    asm mov dx,es:[bx+P_FIXED_Y_HI]
    asm mov ax,es:[bx+P_FIXED_Y]
    asm mov cl,0x9
    CALL(shift_left_long);
    asm les bx,dword ptr p
    asm mov es:[bx+P_FIXED_Y_HI],dx
    asm mov es:[bx+P_FIXED_Y],ax
L6dec:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm cwd
    asm mov es:[bx+P_FIXED_X_HI],dx
    asm mov es:[bx+P_FIXED_X],ax
    asm mov dx,es:[bx+P_FIXED_X_HI]
    asm mov ax,es:[bx+P_FIXED_X]
    asm mov cl,0x9
    CALL(shift_left_long);
    asm les bx,dword ptr p
    asm mov es:[bx+P_FIXED_X_HI],dx
    asm mov es:[bx+P_FIXED_X],ax
    asm mov word ptr es:[bx+P_VX],0x0
L6e1c:
    _DI |= _DI;
    asm jz L6e32
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+48]
    asm jnz L6e72
    asm mov ax,word ptr [behavior_state+208]
    asm jmp L6e42
L6e32:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+206]
    asm jnz L6e72
    asm mov ax,word ptr [behavior_state+204]
L6e42:
    asm mov es:[bx+P_FRAME],ax
    asm jmp L6e72
L6e48:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+210]
    asm jnl L6e82
    asm mov word ptr es:[bx+P_SPAN_A],0x1
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+210]
    asm jnz L6e72
    asm mov ax,word ptr [part_frames+48]
    asm inc ax
    asm mov es:[bx+P_FRAME],ax
L6e72:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x4
    asm jmp L6eff
L6e82:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+212]
    asm jnz L6ec5
    asm cmp word ptr es:[bx+P_SPAN_B],0x0
    asm jnz L6ed9
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jz L6eaa
    asm mov ax,es:[bx+P_SAVED_FRAME]
    asm inc ax
    asm jmp L6ed5
L6eaa:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_SPAN_A],0x0
    asm jz L6eba
    asm mov ax,word ptr [behavior_state+202]
    asm jmp L6ed5
L6eba:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x0
    asm jmp L6ed9
L6ec5:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+216]
    asm jnz L6ed9
    asm mov ax,word ptr [behavior_state+214]
L6ed5:
    asm mov es:[bx+P_FRAME],ax
L6ed9:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x4
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+216]
    asm jnz L6eff
    asm push word ptr p[2]
    asm push bx
    CALL(reset_54);
    asm add sp,0x4
L6eff:;
}

/* 2354:6F03 | Type 54 */
void flip_54(PartPtr p, int direction)
{
    if (direction)
        p->flags2 ^= 0x10;
    reset_54(p);
    mark_part(p, 3);
    flag_part(p, 2);
}

/* 2354:6F3D */
void turn_type_54(PartPtr p, int direction)
{
    if (p->frame == behavior_state[105])
        p->frame = p->prev_frame;
    switch (direction) {
    case 2: case 3:
        if (p->frame < behavior_state[106])
            p->frame = part_frames[24] + 1;
        break;
    case 0: case 1:
        if (p->frame >= behavior_state[101] && p->frame < part_frames[24]) {
            if (p->frame < behavior_state[103])
                p->frame = behavior_state[101];
            else
                p->frame = behavior_state[103];
            if (!direction)
                p->flags2 &= ~0x10;
            else
                p->flags2 |= 0x10;
        }
        break;
    }
}
