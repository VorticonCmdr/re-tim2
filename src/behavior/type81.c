#include "behave.h"

int sequences_81[][3] = {{1,6,7}, {2,3,4}, {6,7,-1}};
int offsets_81[] = {-32, -50, -74};

int speed_for_mass_81(PartPtr p);
void apply_effects(PartPtr p, int effect, int left, int right, int top, int bottom);

/* 2354:9403 | Type 81 */
int collide_81(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov cx,es:[bx+P_EDGE]
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+322]
    asm jnl L9433
    _SI ^= _SI;
    asm jmp L9448
L9433:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+324]
    asm jnl L9445
    asm mov si,0x1
    asm jmp L9448
L9445:
    asm mov si,0x2
L9448:
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L9467
    asm mov bx,word ptr [part_types+162]
    asm mov ax,[bx+0x22]
    _AX -= _CX;
    asm add ax,0xfffe
    _CX = _AX;
    _AX |= _AX;
    asm jnl L9467
    asm add cx,[bx+0x22]
L9467:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+310+bx]
    asm jnz L9484
    asm cmp cx,0x2
    asm jnz L9484
    asm mov bx,word ptr local[0]
    asm inc word ptr es:[bx+P_FRAME]
L9484:
    asm mov ax,0x1
    return _AX;
}

/* 2354:948A | Type 81 */
void reset_81(PartPtr p)
{
    int local[1];
    asm cmp word ptr [behavior_state+312],0x0
    asm jnz L94f7
    _SI ^= _SI;
    asm jmp L94f2
L949c:
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_81+bx]
    asm push word ptr [part_anims+162]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+310+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_81+6+bx]
    asm push word ptr [part_anims+162]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+316+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_81+12+bx]
    asm push word ptr [part_anims+162]
    CALL(anim_start);
    asm add sp,0x4
    asm dec ax
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+322+bx],ax
    asm inc si
L94f2:
    asm cmp si,0x3
    asm jl L949c
L94f7:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L9506
    asm mov ax,0x1
    asm jmp L9508
L9506:
    _AX ^= _AX;
L9508:
    asm mov word ptr local[0],ax
    _AX += _AX;
    asm mov bx,word ptr [part_types+162]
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

/* 2354:952F | Type 81 */
void flip_81(PartPtr p, int direction)
{
    if (direction)
        p->flags2 ^= 0x10;
    reset_81(p);
    finish_part(p);
    mark_part(p, 3);
    flag_part(p, 2);
}

/* 2354:9574 | Type 81 */
void update_81(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+322]
    asm jnl L958d
    _DI ^= _DI;
    asm jmp L95a2
L958d:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+324]
    asm jnl L959f
    asm mov di,0x1
    asm jmp L95a2
L959f:
    asm mov di,0x2
L95a2:
    asm les bx,dword ptr p
    CURRENT->flags2 |= 0x40;
    _SI = _DI;
    _SI += _SI;
    asm mov ax,word ptr [behavior_state+310+si]
    asm inc ax
    asm cmp es:[bx+P_FRAME],ax
    asm jng L95c7
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+322+bx]
    asm jnz L95f4
L95c7:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz L95fb
    _SI = _DI;
    _SI += _SI;
    asm mov ax,word ptr [behavior_state+310+si]
    asm inc ax
    asm cmp es:[bx+P_FRAME],ax
    asm jnz L95fb
    asm inc word ptr es:[bx+P_SPAN_A]
    _AX = _DI;
    asm imul ax,ax,0x14
    asm add ax,0x14
    asm cmp es:[bx+P_SPAN_A],ax
    asm jl L95fb
L95f4:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
L95fb:
    asm les bx,dword ptr p
    _SI = _DI;
    _SI += _SI;
    asm mov ax,word ptr [behavior_state+310+si]
    asm add ax,0x4
    asm cmp es:[bx+P_FRAME],ax
    asm jnl L9612
    asm jmp L96e8
L9612:
    _SI = _DI;
    _SI += _SI;
    asm mov ax,word ptr [behavior_state+310+si]
    asm add ax,0x6
    asm cmp es:[bx+P_FRAME],ax
    asm jng L9626
    asm jmp L96e8
L9626:
    asm push 0x0
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm sub ax,word ptr [behavior_state+310+bx]
    _AX += _AX;
    asm mov dx,offset offsets_81
    asm add dx,-0x8
    _AX += _DX;
    _BX = _AX;
    asm push word ptr [bx]
    asm push 0x26
    asm push 0x8
    asm push 0x3000
    asm push word ptr p[2]
    asm push word ptr p
    CALL(find_in_box);
    asm push 0x0
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm sub ax,word ptr [behavior_state+310+bx]
    _AX += _AX;
    asm mov dx,offset offsets_81
    asm add dx,-0x8
    _AX += _DX;
    _BX = _AX;
    asm push word ptr [bx]
    asm push 0x26
    asm push 0x8
    asm push 0x0
    asm push word ptr p[2]
    asm push word ptr p
    CALL(apply_effects);
    asm add sp,0x1c
    asm les bx,dword ptr p
    asm jmp L96c8
L968c:
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS_HI],0x10
    asm jz L96c5
    asm push word ptr local[2]
    asm push bx
    CALL(speed_for_mass_81);
    asm add sp,0x4
    _DX ^= _DX;
    _DX -= _AX;
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_VY],dx
    asm cmp word ptr es:[bx+P_TYPE],0x36
    asm jnz L96c5
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+48]
    asm jnl L96c5
    asm mov ax,word ptr [part_frames+48]
    asm mov es:[bx+P_FRAME],ax
L96c5:
    asm les bx,dword ptr local[0]
L96c8:
    asm mov dx,es:[bx+P_EFFECT_NEXT_HI]
    asm mov ax,es:[bx+P_EFFECT_NEXT]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov ax,word ptr local[0]
    asm or ax,word ptr local[2]
    asm jnz L968c
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_SPAN_A]
L96e8:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,es:[bx+P_PREV_FRAME]
    asm jz L9701
    asm push word ptr p[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0x4
L9701:;
}

/* 2354:9705 */
int speed_for_mass_81(PartPtr p)
{
    int mass = p->mass;
    int speed;

    if (mass < 2) speed = 0x1400;
    else if (mass < 6) speed = 0x1200;
    else if (mass < 10) speed = 0x1000;
    else if (mass < 21) speed = 0xe00;
    else if (mass < 121) speed = 0xc00;
    else if (mass < 151) speed = 0xa00;
    else if (mass < 201) speed = 0x800;
    else speed = 0x600;
    return speed;
}
