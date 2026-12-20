#include "behave.h"

int offsets_137[] = {13, 34, 55};

void activate_6(PartPtr p);
void activate_15(PartPtr p);
void reset_137(PartPtr p);
int speed_for_mass_137(PartPtr p);

/* 2354:B348 | Type 137 */
int collide_137(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz Lb3ca
    asm les bx,dword ptr p
    asm mov si,es:[bx+P_EDGE]
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz Lb393
    asm mov bx,word ptr [part_types+274]
    asm mov ax,[bx+0x22]
    _AX -= _SI;
    asm add ax,0xfffe
    _SI = _AX;
    _AX |= _AX;
    asm jnl Lb393
    asm add si,[bx+0x22]
Lb393:
    _SI |= _SI;
    asm jz Lb3a7
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_IMPACT_ANGLE],0x0
    asm jnz Lb3ca
    asm cmp si,0x8
    asm jnz Lb3ca
Lb3a7:
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0x1
    asm push word ptr local[2]
    asm push bx
    CALL(reset_137);
    asm push 0x1
    asm push 0x1
    asm push 0x0
    asm push 0xca5
    CALL(play_sound);
    asm add sp,0xc
Lb3ca:
    asm mov ax,0x1
    return _AX;
}

/* 2354:B3D0 | Type 137 */
void reset_137(PartPtr p)
{
    asm cmp word ptr [behavior_state+354],0x0
    asm jnz Lb40f
    asm push 0x23
    asm push word ptr [part_anims+274]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+354],ax
    asm push 0x13
    asm push word ptr [part_anims+274]
    CALL(anim_start);
    asm add sp,0x4
    asm inc ax
    asm mov word ptr [behavior_state+356],ax
    asm push 0x14
    asm push word ptr [part_anims+274]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+358],ax
Lb40f:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz Lb41e
    asm mov ax,0x2
    asm jmp Lb420
Lb41e:
    _AX ^= _AX;
Lb420:
    _SI = _AX;
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz Lb42d
    asm inc si
Lb42d:
    _AX = _SI;
    _AX += _AX;
    asm mov bx,word ptr [part_types+274]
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

/* 2354:B453 | Type 137 */
void update_137(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz Lb468
    asm jmp Lb5e0
Lb468:
    asm cmp word ptr es:[bx+P_STATE],0x2
    asm jg Lb481
    asm inc word ptr es:[bx+P_FRAME]
    asm inc word ptr es:[bx+P_STATE]
    asm mov word ptr es:[bx+P_SPAN_A],0x14
    asm jmp Lb5e0
Lb481:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+354]
    asm jnl Lb4be
    asm dec word ptr es:[bx+P_SPAN_A]
    asm cmp word ptr es:[bx+P_SPAN_A],0x0
    asm jz Lb49e
    asm jmp Lb5e0
Lb49e:
    asm mov word ptr es:[bx+P_SPAN_A],0x14
    asm add word ptr es:[bx+P_FRAME],0x3
    asm push 0x1
    asm push 0x1
    asm push 0x0
    asm push 0xc41
    CALL(play_sound);
    asm add sp,0x8
    asm jmp Lb5e0
Lb4be:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+358]
    asm jnz Lb4ce
    asm jmp Lb5e0
Lb4ce:
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    asm sub ax,word ptr [behavior_state+356]
    _DI = _AX;
    _DI |= _DI;
    asm jnl Lb4e3
    asm jmp Lb5e0
Lb4e3:
    asm cmp di,0x3
    asm jl Lb4eb
    asm jmp Lb5e0
Lb4eb:
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz Lb505
    asm push 0x24
    asm push 0x10
    asm push 0x0
    _BX = _DI;
    _BX += _BX;
    _AX ^= _AX;
    asm sub ax,word ptr [offsets_137+bx]
    asm push ax
    asm jmp Lb517
Lb505:
    asm push 0x24
    asm push 0x10
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [offsets_137+bx]
    asm add ax,0x30
    asm push ax
    asm push 0x30
Lb517:
    asm push 0x3000
    asm push word ptr p[2]
    asm push word ptr p
    CALL(find_in_box);
    asm add sp,0xe
    asm les bx,dword ptr p
    asm jmp Lb5c5
Lb52e:
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS_HI],0x10
    asm jz Lb581
    asm push word ptr local[2]
    asm push bx
    CALL(speed_for_mass_137);
    asm add sp,0x4
    _SI = _AX;
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz Lb55d
    asm les bx,dword ptr local[0]
    _AX ^= _AX;
    _AX -= _SI;
    asm mov es:[bx+P_VX],ax
    asm jmp Lb564
Lb55d:
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_VX],si
Lb564:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0x36
    asm jnz Lb5c2
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+48]
    asm jnl Lb5c2
    asm mov ax,word ptr [part_frames+48]
    asm mov es:[bx+P_FRAME],ax
    asm jmp Lb5c2
Lb581:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_TYPE]
    asm cmp ax,0x6
    asm jz Lb5a9
    asm cmp ax,0xf
    asm jz Lb599
    asm cmp ax,0x4e
    asm jz Lb5b9
    asm jmp Lb5c2
Lb599:
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(activate_15);
    asm add sp,0x4
    asm jmp Lb5c2
Lb5a9:
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(activate_6);
    asm add sp,0x4
    asm jmp Lb5c2
Lb5b9:
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0x1
Lb5c2:
    asm les bx,dword ptr local[0]
Lb5c5:
    asm mov dx,es:[bx+P_EFFECT_NEXT_HI]
    asm mov ax,es:[bx+P_EFFECT_NEXT]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov ax,word ptr local[0]
    asm or ax,word ptr local[2]
    asm jz Lb5e0
    asm jmp Lb52e
Lb5e0:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,es:[bx+P_PREV_FRAME]
    asm jz Lb5f9
    asm push word ptr p[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0x4
Lb5f9:;
}

/* 2354:B5FD */
int speed_for_mass_137(PartPtr p)
{
    int mass = p->mass;
    int speed;

    if (mass < 2) speed = 0x1800;
    else if (mass < 6) speed = 0x1600;
    else if (mass < 10) speed = 0x1400;
    else if (mass < 21) speed = 0x1200;
    else if (mass < 121) speed = 0x1000;
    else if (mass < 151) speed = 0xe00;
    else if (mass < 201) speed = 0xc00;
    else if (mass < 1801) speed = 0xa00;
    else speed = 0x800;
    return speed;
}
