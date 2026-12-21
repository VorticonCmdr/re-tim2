#include "behave.h"

int sequences_70[][3] = {{2,13,18}, {4,15,20}, {3,16,21}, {12,17,22}};
Anchor anchors_70[] = {{47,92}, {2,47}, {94,47}};
int boxes_70[][4] = {{39,54,71,105}, {-12,24,40,55}, {90,125,39,54}};
int offset_x_70[] = {-15, 60, 10, 15, 60, 10, 0, 80, -10, 0, 40, 20};
int offset_y_70[] = {-10, -1, -1, -10, 39, 39, -30, 19, 19, 10, 19, 19};

void helper_8309(PartPtr p);

/* 2354:7F77 | Type 70 */
int collide_70(PartPtr p)
{
    int local[3];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_SAVED_FRAME]
    asm cmp ax,word ptr [part_frames+22]
    asm jl L7fa3
    asm mov ax,0x1
    asm jmp L7fa5
L7fa3:
    _AX ^= _AX;
L7fa5:
    asm push ax
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_SAVED_FRAME]
    asm cmp ax,word ptr [part_frames+24]
    asm jl L7fb9
    asm mov ax,0x1
    asm jmp L7fbb
L7fb9:
    _AX ^= _AX;
L7fbb:
    asm pop dx
    _DX += _AX;
    asm mov word ptr local[4],dx
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_FRAME]
    asm mov bx,word ptr local[4]
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+262+bx]
    asm jng L7fe1
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(helper_8309);
    asm add sp,0x4
L7fe1:
    asm mov ax,0x1
    return _AX;
}

/* 2354:7FE6 | Type 70 */
void update_70(PartPtr p)
{
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_SAVED_FRAME]
    asm cmp ax,word ptr [part_frames+22]
    asm jl L7ffd
    asm mov ax,0x1
    asm jmp L7fff
L7ffd:
    _AX ^= _AX;
L7fff:
    asm push ax
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_SAVED_FRAME]
    asm cmp ax,word ptr [part_frames+24]
    asm jl L8013
    asm mov ax,0x1
    asm jmp L8015
L8013:
    _AX ^= _AX;
L8015:
    asm pop dx
    _DX += _AX;
    _SI = _DX;
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L8032
    asm cmp word ptr es:[bx+P_SPAN_B],0x14
    asm jng L8032
    asm mov word ptr es:[bx+P_STATE],0x1
L8032:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L803f
    asm jmp L817f
L803f:
    asm mov ax,es:[bx+P_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+268+bx]
    asm jnz L8069
    asm push 0x3
    asm push word ptr p[2]
    asm push word ptr p
    CALL(mark_part);
    asm add sp,0x6
    asm les bx,dword ptr p
    asm or word ptr es:[bx+P_FLAGS2],0x2000
    asm jmp L817f
L8069:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+268+bx]
    asm jnz L808d
    _BX = _SI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+262+bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_FRAME],ax
L808d:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x1
    asm jng L809d
    asm dec word ptr es:[bx+P_STATE]
    asm jmp L80d0
L809d:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+262+bx]
    asm jl L80d0
    asm mov bx,word ptr p
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm or ax,es:[bx+P_NEIGHBOR_HI]
    asm jz L80d0
    asm test byte ptr es:[bx+P_FLAGS],0x1
    asm jnz L80d0
    asm push word ptr p[2]
    asm push bx
    CALL(helper_8309);
    asm add sp,0x4
L80d0:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [part_frames+26+bx]
    asm jl L812e
    _AX = _SI;
    _AX |= _AX;
    asm jz L80f3
    asm cmp ax,0x1
    asm jz L810c
    asm cmp ax,0x2
    asm jz L8117
    asm jmp L8120
L80f3:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_NEIGHBOR_HI],0x0
    asm mov word ptr es:[bx+P_NEIGHBOR],0x0
    asm sub word ptr es:[bx+P_VY],0x400
    asm jmp L8120
L810c:
    asm les bx,dword ptr p
    asm add word ptr es:[bx+P_VX],0x400
    asm jmp L8120
L8117:
    asm les bx,dword ptr p
    asm sub word ptr es:[bx+P_VX],0x400
L8120:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(limit_velocity);
    asm add sp,0x4
L812e:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x4
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [part_frames+26+bx]
    asm jl L817f
    _BX = _SI;
    asm shl bx,0x3
    asm push word ptr [boxes_70+6+bx]
    _BX = _SI;
    asm shl bx,0x3
    asm push word ptr [boxes_70+4+bx]
    _BX = _SI;
    asm shl bx,0x3
    asm push word ptr [boxes_70+2+bx]
    _BX = _SI;
    asm shl bx,0x3
    asm push word ptr [boxes_70+bx]
    asm push word ptr p[2]
    asm push word ptr p
    CALL(activate_nearby);
    asm add sp,0xc
L817f:;
}

/* 2354:8182 | Type 70 */
void reset_70(PartPtr p)
{
    asm cmp word ptr [part_frames+22],0x0
    asm jnz L8208
    _SI ^= _SI;
    asm jmp L8203
L8192:
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_70+bx]
    asm push word ptr [part_anims+140]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [part_frames+20+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_70+6+bx]
    asm push word ptr [part_anims+140]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [part_frames+26+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_70+12+bx]
    asm push word ptr [part_anims+140]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+262+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_70+18+bx]
    asm push word ptr [part_anims+140]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+268+bx],ax
    asm inc si
L8203:
    asm cmp si,0x3
    asm jl L8192
L8208:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_SAVED_FRAME]
    asm cmp ax,word ptr [part_frames+22]
    asm jl L821b
    asm mov ax,0x1
    asm jmp L821d
L821b:
    _AX ^= _AX;
L821d:
    asm push ax
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_SAVED_FRAME]
    asm cmp ax,word ptr [part_frames+24]
    asm jl L8231
    asm mov ax,0x1
    asm jmp L8233
L8231:
    _AX ^= _AX;
L8233:
    asm pop dx
    _DX += _AX;
    _DI = _DX;
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [anchors_70+bx]
    asm les bx,dword ptr p
    asm mov es:[bx+P_CONTACT],ax
    asm mov bx,es:[bx+P_TYPE]
    _BX += _BX;
    asm mov bx,word ptr [part_types+bx]
    asm mov bx,[bx+0x46]
    _AX = _DI;
    _AX += _AX;
    _BX += _AX;
    asm mov ax,[bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_STORAGE],ax
    asm push word ptr p[2]
    asm push bx
    CALL(vertex_angles);
    asm add sp,0x4
}

/* 2354:8275 | Type 70 */
void flip_70(PartPtr p, int direction)
{
    int local[1];
    asm cmp word ptr [bp+0xa],0xf
    asm jnz L82cb
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_SAVED_FRAME]
    asm cmp ax,word ptr [part_frames+22]
    asm jl L8294
    asm mov ax,0x1
    asm jmp L8296
L8294:
    _AX ^= _AX;
L8296:
    asm push ax
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_SAVED_FRAME]
    asm cmp ax,word ptr [part_frames+24]
    asm jl L82aa
    asm mov ax,0x1
    asm jmp L82ac
L82aa:
    _AX ^= _AX;
L82ac:
    asm pop dx
    _DX += _AX;
    asm mov word ptr local[0],dx
    asm mov ax,word ptr local[0]
    asm inc ax
    asm mov bx,0x3
    asm cwd
    asm idiv bx
    _DX += _DX;
    _BX = _DX;
    asm mov ax,word ptr [part_frames+20+bx]
    asm les bx,dword ptr p
    asm mov es:[bx+P_FRAME],ax
L82cb:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm mov es:[bx+P_SAVED_FRAME],ax
    asm push word ptr p[2]
    asm push bx
    CALL(reset_70);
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

/* 2354:8309 */
void helper_8309(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_SAVED_FRAME]
    asm cmp ax,word ptr [part_frames+22]
    asm jl L8324
    asm mov ax,0x1
    asm jmp L8326
L8324:
    _AX ^= _AX;
L8326:
    asm push ax
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_SAVED_FRAME]
    asm cmp ax,word ptr [part_frames+24]
    asm jl L833a
    asm mov ax,0x1
    asm jmp L833c
L833a:
    _AX ^= _AX;
L833c:
    asm pop dx
    _DX += _AX;
    _DI = _DX;
    _SI ^= _SI;
    asm jmp L840a
L8346:
    asm push 0x29
    CALL(reuse_part);
    asm add sp,0x2
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    _AX |= _DX;
    asm jnz L835d
    asm jmp L8412
L835d:
    asm push 0x0
    asm push offset head_a
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(insert_part);
    asm les bx,dword ptr local[0]
    CURRENT->flags |= 0x10;
    _BX = _SI;
    asm imul bx,bx,0x6
    _AX = _DI;
    _AX += _AX;
    _BX += _AX;
    asm mov ax,word ptr [offset_x_70+bx]
    asm les bx,dword ptr p
    asm add ax,es:[bx+P_X]
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_X],ax
    _BX = _SI;
    asm imul bx,bx,0x6
    _AX = _DI;
    _AX += _AX;
    _BX += _AX;
    asm mov ax,word ptr [offset_y_70+bx]
    asm les bx,dword ptr p
    asm add ax,es:[bx+P_Y]
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_Y],ax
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
    asm add sp,0xc
    asm inc si
L840a:
    asm cmp si,0x4
    asm jnl L8412
    asm jmp L8346
L8412:
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+268+bx]
    asm les bx,dword ptr p
    asm mov es:[bx+P_FRAME],ax
}

/* 2354:8425 */
void release_70(PartPtr p, int direction)
{
    if (p->state) p->state = 4;
    p->neighbor = 0;
}
