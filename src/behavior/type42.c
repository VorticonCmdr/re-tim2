#include "behave.h"

int sequences_42[][2] = {{1,11}, {7,12}, {8,13}, {9,14}, {10,-1}};
int offsets_42[] = {0, 5, 26, 17, -4, 26, 14, -4};
int delay_42 = 140;

/* 2354:59AD | Type 42 */
int collide_42(PartPtr p)
{
    return 1;
}

/* 2354:59B5 | Type 42 */
void reset_42(PartPtr p)
{
    int local[1];
    asm cmp word ptr [behavior_state+186],0x0
    asm jz L59c6
    asm jmp L5a71
L59c6:
    _SI ^= _SI;
    asm jmp L5a58
L59cb:
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_42+bx]
    asm push word ptr [part_anims+84]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+166+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_42+4+bx]
    asm push word ptr [part_anims+84]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+170+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_42+8+bx]
    asm push word ptr [part_anims+84]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+174+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_42+16+bx]
    asm push word ptr [part_anims+84]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+178+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_42+12+bx]
    asm push word ptr [part_anims+84]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+182+bx],ax
    asm inc si
L5a58:
    asm cmp si,0x2
    asm jnl L5a60
    asm jmp L59cb
L5a60:
    asm push 0xa
    asm push word ptr [part_anims+84]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+186],ax
L5a71:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L5a80
    asm mov ax,0x1
    asm jmp L5a82
L5a80:
    _AX ^= _AX;
L5a82:
    asm mov word ptr local[0],ax
    _AX += _AX;
    asm mov bx,word ptr [part_types+84]
    asm add ax,[bx+0x46]
    _BX = _AX;
    asm mov ax,[bx]
    asm les bx,dword ptr p
    asm mov es:[bx+P_STORAGE],ax
    asm push word ptr p[2]
    asm push bx
    CALL(vertex_angles);
    asm add sp,0x4
}

/* 2354:5AA9 | Type 42 */
void update_42(PartPtr p)
{
    int local[10];
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm mov word ptr local[18],ax
    _AX ^= _AX;
    _DI = _AX;
    asm mov word ptr local[10],ax
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+186]
    asm jl L5acf
    asm mov di,0x1
L5acf:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+166]
    asm jnz L5adf
    asm jmp L5ba5
L5adf:
    asm cmp ax,word ptr [behavior_state+168]
    asm jnz L5ae8
    asm jmp L5ba5
L5ae8:
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+170+bx]
    asm jl L5b6f
    asm mov bx,word ptr p
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+178+bx]
    asm jnl L5b6f
    asm mov word ptr local[10],0x1
    asm mov bx,word ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L5b2f
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm sub ax,word ptr [behavior_state+170+bx]
    _AX += _AX;
    _BX = _AX;
    asm mov ax,word ptr [offsets_42+bx]
    asm mov bx,word ptr p
    asm sub es:[bx+P_X],ax
    asm jmp L5b4d
L5b2f:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm sub ax,word ptr [behavior_state+170+bx]
    _AX += _AX;
    _BX = _AX;
    asm mov ax,word ptr [offsets_42+bx]
    asm mov bx,word ptr p
    asm add es:[bx+P_X],ax
L5b4d:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+178+bx]
    asm jnz L5ba5
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+166+bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_FRAME],ax
    asm jmp L5ba5
L5b6f:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm push word ptr es:[bx+P_FRAME]
    asm push word ptr [part_anims+84]
    CALL(frame_end);
    asm add sp,0x4
    _AX |= _AX;
    asm jz L5ba5
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+166+bx]
    asm les bx,dword ptr p
    asm mov es:[bx+P_FRAME],ax
    asm push word ptr p[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0x4
L5ba5:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+170+bx]
    asm jl L5bc6
    asm mov bx,word ptr p
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+178+bx]
    asm jnl L5bc6
    asm jmp L5e60
L5bc6:
    asm cmp word ptr local[10],0x0
    asm jz L5bd3
    asm mov word ptr local[12],0xa0
    asm jmp L5bd8
L5bd3:
    asm mov word ptr local[12],0x40
L5bd8:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS],0x1
    asm jnz L5be5
    asm jmp L5e60
L5be5:
    asm push 0x8
    asm push -0x8
    asm push 0x100
    asm push 0xff00
    asm push 0x1000
    asm push word ptr p[2]
    asm push bx
    CALL(find_neighbors);
    asm add sp,0xe
    asm mov ax,0x190
    asm mov word ptr local[14],ax
    asm mov word ptr local[16],ax
    asm mov word ptr local[8],0x0
    asm les bx,dword ptr p
    asm jmp L5cdd
L5c12:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0xc
    asm jnz L5c4b
    asm mov ax,es:[bx+P_SEPARATION_X]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm cmp ax,word ptr local[12]
    asm jg L5c4b
    asm mov ax,es:[bx+P_SEPARATION_X]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm push ax
    asm mov ax,word ptr local[16]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm pop dx
    if ((int)_DX >= (int)_AX) goto L5c4b;
    asm mov ax,es:[bx+P_SEPARATION_X]
    asm mov word ptr local[16],ax
L5c4b:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+186]
    asm jl L5c5e
    asm cmp ax,word ptr [behavior_state+168]
    asm jl L5cda
L5c5e:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0x34
    asm jnz L5cda
    asm mov ax,es:[bx+P_SEPARATION_X]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm push ax
    asm mov ax,word ptr local[14]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm pop dx
    if ((int)_DX >= (int)_AX) goto L5cda;
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x10
    asm les bx,dword ptr local[0]
    asm cmp ax,es:[bx+P_X]
    asm jl L5ca7
    asm mov ax,es:[bx+P_X]
    asm add ax,es:[bx+P_WIDTH]
    asm add ax,0x2
    asm les bx,dword ptr p
    asm cmp ax,es:[bx+P_X]
    asm jnl L5cb4
L5ca7:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_SEPARATION_X]
    asm mov word ptr local[14],ax
    asm jmp L5cda
L5cb4:
    asm les bx,dword ptr p
    asm push es
    asm les si,dword ptr local[0]
    asm mov ax,es:[si+P_X]
    asm add ax,0x8
    asm pop es
    asm cmp es:[bx+P_X],ax
    asm jng L5cd0
    asm mov word ptr local[8],0x2
    asm jmp L5cd5
L5cd0:
    asm mov word ptr local[8],0x1
L5cd5:
    asm mov word ptr local[14],0x0
L5cda:
    asm les bx,dword ptr local[0]
L5cdd:
    asm mov dx,es:[bx+P_EFFECT_NEXT_HI]
    asm mov ax,es:[bx+P_EFFECT_NEXT]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov ax,word ptr local[0]
    asm or ax,word ptr local[2]
    asm jz L5cf8
    asm jmp L5c12
L5cf8:
    asm cmp word ptr local[16],0x190
    asm jz L5d02
    asm jmp L5d93
L5d02:
    asm cmp word ptr local[14],0x190
    asm jnz L5d0c
    asm jmp L5d93
L5d0c:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+186]
    asm jl L5d1f
    asm cmp ax,word ptr [behavior_state+168]
    asm jl L5d8b
L5d1f:
    asm cmp word ptr local[8],0x0
    asm jz L5d8b
    asm les bx,dword ptr p
    asm mov ax,word ptr [behavior_state+186]
    asm mov es:[bx+P_FRAME],ax
    asm mov ax,es:[bx+P_FLAGS2]
    asm mov word ptr local[4],ax
    asm cmp word ptr local[8],0x1
    asm jnz L5d43
    CURRENT->flags2 &= ~0x10;
    asm jmp L5d4b
L5d43:
    asm les bx,dword ptr p
    CURRENT->flags2 |= 0x10;
L5d4b:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FLAGS2]
    asm cmp ax,word ptr local[4]
    asm jz L5d93
    asm push word ptr p[2]
    asm push bx
    CALL(reset_42);
    asm add sp,0x4
    asm push word ptr p[2]
    asm push word ptr p
    CALL(overlaps_part);
    asm add sp,0x4
    _AX |= _AX;
    asm jz L5d93
    asm les bx,dword ptr p
    asm mov ax,word ptr local[4]
    asm mov es:[bx+P_FLAGS2],ax
    asm push word ptr p[2]
    asm push bx
    CALL(reset_42);
    asm add sp,0x4
    asm jmp L5d93
L5d8b:
    _AX ^= _AX;
    asm sub ax,word ptr local[14]
    asm mov word ptr local[16],ax
L5d93:
    asm cmp word ptr local[16],0x190
    asm jnz L5d9d
    asm jmp L5e32
L5d9d:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm mov word ptr local[6],ax
    asm cmp word ptr local[10],0x0
    asm jz L5db7
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+174+bx]
    asm jmp L5dbf
L5db7:
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+170+bx]
L5dbf:
    asm les bx,dword ptr p
    asm mov es:[bx+P_FRAME],ax
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FLAGS2]
    asm mov word ptr local[4],ax
    asm cmp word ptr local[16],0x0
    asm jnl L5ddd
    CURRENT->flags2 &= ~0x10;
    asm jmp L5de5
L5ddd:
    asm les bx,dword ptr p
    CURRENT->flags2 |= 0x10;
L5de5:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FLAGS2]
    asm cmp ax,word ptr local[4]
    asm jz L5e32
    asm push word ptr p[2]
    asm push bx
    CALL(reset_42);
    asm add sp,0x4
    asm push word ptr p[2]
    asm push word ptr p
    CALL(overlaps_part);
    asm add sp,0x4
    _AX |= _AX;
    asm jz L5e32
    asm les bx,dword ptr p
    asm mov ax,word ptr local[4]
    asm mov es:[bx+P_FLAGS2],ax
    asm push word ptr p[2]
    asm push bx
    CALL(reset_42);
    asm add sp,0x4
    asm les bx,dword ptr p
    asm mov ax,word ptr local[6]
    asm mov es:[bx+P_FRAME],ax
    asm mov word ptr local[16],0x190
L5e32:
    asm cmp word ptr local[16],0x190
    asm jnz L5e60
    asm test byte ptr [render_flags],0x1
    asm jz L5e60
    asm dec word ptr [delay_42]
    asm cmp word ptr [delay_42],0x0
    asm jg L5e60
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+182+bx]
    asm les bx,dword ptr p
    asm mov es:[bx+P_FRAME],ax
    asm mov word ptr [delay_42],0x78
L5e60:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,es:[bx+P_PREV_FRAME]
    asm jz L5ea7
    asm mov ax,es:[bx+P_X]
    asm cmp ax,word ptr local[18]
    asm jz L5e99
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
L5e99:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x4
L5ea7:;
}

/* 2354:5EAB | Type 42 */
void flip_42(PartPtr p, int direction)
{
    if (direction)
        p->flags2 ^= 0x10;
    reset_42(p);
    finish_part(p);
    mark_part(p, 3);
    flag_part(p, 2);
}

/* 2354:5EF0 */
int bounds_type_42(PartPtr p)
{
    int side;
    if (p->frame >= behavior_state[93]) side = 1;
    else side = 0;
    return p->frame >= behavior_state[91 + side];
}
