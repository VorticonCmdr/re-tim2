#include "behave.h"

int sequences_61[][2] = {{1,6}, {8,10}, {4,11}, {12,13}, {5,-1}};

void apply_effects(PartPtr p, int effect, int left, int right, int top, int bottom);

/* 2354:74DA | Type 61 */
int collide_61(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov si,es:[bx+P_EDGE]
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L7519
    asm mov bx,word ptr [part_types+122]
    asm mov ax,[bx+0x22]
    _AX -= _SI;
    asm add ax,0xfffe
    _SI = _AX;
    _AX |= _AX;
    asm jnl L7519
    asm add si,[bx+0x22]
L7519:
    _DI ^= _DI;
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+250]
    asm jl L752b
    asm mov di,0x1
L752b:
    _SI |= _SI;
    asm jz L7537
    asm cmp si,0x4
    asm jz L7537
    asm jmp L75de
L7537:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_TYPE],0x2a
    asm jz L7548
    asm cmp word ptr es:[bx+P_TYPE],0x36
    asm jnz L757e
L7548:
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+242+bx]
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_FRAME],ax
    asm push word ptr local[2]
    asm push bx
    CALL(finish_part);
    asm push 0x3
    asm push word ptr p[2]
    asm push word ptr p
    CALL(mark_part);
    asm add sp,0xa
    asm les bx,dword ptr p
    asm or word ptr es:[bx+P_FLAGS2],0x2000
    _AX ^= _AX;
    asm jmp L762a
L757e:
    _SI |= _SI;
    asm jnz L75de
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2_HI],0x10
    asm jnz L75de
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+246+bx]
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_FRAME],ax
    asm push word ptr local[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0x4
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L75bc
    asm les bx,dword ptr p
    asm sub word ptr es:[bx+P_VX],0x600
    asm jmp L75c5
L75bc:
    asm les bx,dword ptr p
    asm add word ptr es:[bx+P_VX],0x600
L75c5:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_VY],0xea00
    asm push word ptr p[2]
    asm push bx
    CALL(limit_velocity);
    asm add sp,0x4
    _AX ^= _AX;
    asm jmp L762a
L75de:
    asm cmp si,0x3
    asm jnz L7627
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+234+bx]
    asm jl L7627
    asm mov bx,word ptr local[0]
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+242+bx]
    asm jnl L7627
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_VY],0xfc00
    asm jnl L7627
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+246+bx]
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_FRAME],ax
    asm push word ptr local[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0x4
L7627:
    asm mov ax,0x1
L762a:;
    return _AX;
}

/* 2354:762E | Type 61 */
void reset_61(PartPtr p)
{
    int local[1];
    asm cmp word ptr [behavior_state+238],0x0
    asm jz L763f
    asm jmp L76d9
L763f:
    _SI ^= _SI;
    asm jmp L76d1
L7644:
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_61+bx]
    asm push word ptr [part_anims+122]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+234+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_61+4+bx]
    asm push word ptr [part_anims+122]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+238+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_61+8+bx]
    asm push word ptr [part_anims+122]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+242+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_61+12+bx]
    asm push word ptr [part_anims+122]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+246+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_61+16+bx]
    asm push word ptr [part_anims+122]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+250+bx],ax
    asm inc si
L76d1:
    asm cmp si,0x2
    asm jnl L76d9
    asm jmp L7644
L76d9:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L76e8
    asm mov ax,0x1
    asm jmp L76ea
L76e8:
    _AX ^= _AX;
L76ea:
    asm mov word ptr local[0],ax
    _AX += _AX;
    asm mov bx,word ptr [part_types+122]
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

/* 2354:7711 | Type 61 */
void update_61(PartPtr p)
{
    _DI ^= _DI;
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+250]
    asm jl L7728
    asm mov di,0x1
L7728:
    asm test byte ptr [render_flags],0x1
    asm jnz L7740
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+234+bx]
    asm jz L7747
L7740:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
L7747:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+238+bx]
    asm jz L7765
    asm mov bx,word ptr p
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+250+bx]
    asm jnz L7772
L7765:
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+234+bx]
    asm les bx,dword ptr p
    asm jmp L7789
L7772:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+246+bx]
    asm jnz L778d
    asm mov bx,word ptr p
    asm mov ax,word ptr [behavior_state+250]
L7789:
    asm mov es:[bx+P_FRAME],ax
L778d:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x4
    asm les bx,dword ptr p
    _SI = _DI;
    _SI += _SI;
    asm mov ax,word ptr [behavior_state+242+si]
    asm inc ax
    asm cmp es:[bx+P_FRAME],ax
    asm jz L77bc
    _SI = _DI;
    _SI += _SI;
    asm mov ax,word ptr [behavior_state+246+si]
    asm inc ax
    asm cmp es:[bx+P_FRAME],ax
    asm jnz L7818
L77bc:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L77e7
    asm push 0x0
    asm push -0x11
    asm push 0x50
    asm push 0x40
    asm push 0x2000
    asm push word ptr p[2]
    asm push bx
    CALL(find_in_box);
    asm add sp,0xe
    asm push 0x0
    asm push -0x11
    asm push 0x50
    asm push 0x40
    asm jmp L7808
L77e7:
    asm push 0x0
    asm push -0x11
    asm push 0x10
    asm push 0x0
    asm push 0x2000
    asm push word ptr p[2]
    asm push word ptr p
    CALL(find_in_box);
    asm add sp,0xe
    asm push 0x0
    asm push -0x11
    asm push 0x10
    asm push 0x0
L7808:
    asm push 0x0
    asm push word ptr p[2]
    asm push word ptr p
    CALL(apply_effects);
    asm add sp,0xe
L7818:;
}

/* 2354:781C | Type 61 */
void flip_61(PartPtr p, int direction)
{
    if (direction)
        p->flags2 ^= 0x10;
    reset_61(p);
    mark_part(p, 3);
    flag_part(p, 2);
}
