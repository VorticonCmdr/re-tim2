#include "behave.h"

int offsets_35[][3] = {{-32,-82,0}, {80,130,0}};

void activate_6(PartPtr p);
void activate_15(PartPtr p);
void reset_35(PartPtr p);
int speed_for_mass_35(PartPtr p);

/* 2354:40B7 | Type 35 */
int collide_35(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L40e8
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_IMPACT_ANGLE],0x4000
    asm jnz L40fd
    asm jmp L40f4
L40e8:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_IMPACT_ANGLE],0xc000
    asm jnz L40fd
L40f4:
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0x1
L40fd:
    asm mov ax,0x1
    return _AX;
}

/* 2354:4102 | Type 35 */
void update_35(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz L4138
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+128]
    asm jz L4138
    asm inc word ptr es:[bx+P_FRAME]
    asm push word ptr p[2]
    asm push bx
    CALL(reset_35);
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x8
L4138:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x4
    asm jz L414c
    asm cmp word ptr es:[bx+P_FRAME],0x5
    asm jz L414c
    asm jmp L4250
L414c:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L416e
    asm push 0x1f
    asm push 0x0
    asm mov bx,es:[bx+P_FRAME]
    _BX += _BX;
    asm mov ax,offset offsets_35+6
    asm add ax,0xfff8
    _BX += _AX;
    asm push word ptr [bx]
    asm push 0x30
    asm jmp L4187
L416e:
    asm push 0x1f
    asm push 0x0
    asm push 0x0
    asm les bx,dword ptr p
    asm mov bx,es:[bx+P_FRAME]
    _BX += _BX;
    asm mov ax,offset offsets_35
    asm add ax,0xfff8
    _BX += _AX;
    asm push word ptr [bx]
L4187:
    asm push 0x3000
    asm push word ptr p[2]
    asm push word ptr p
    CALL(find_in_box);
    asm add sp,0xe
    asm les bx,dword ptr p
    asm jmp L4235
L419e:
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS_HI],0x10
    asm jz L41f1
    asm push word ptr local[2]
    asm push bx
    CALL(speed_for_mass_35);
    asm add sp,0x4
    _SI = _AX;
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L41c9
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_VX],si
    asm jmp L41d4
L41c9:
    asm les bx,dword ptr local[0]
    _AX ^= _AX;
    _AX -= _SI;
    asm mov es:[bx+P_VX],ax
L41d4:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0x36
    asm jnz L4232
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+48]
    asm jnl L4232
    asm mov ax,word ptr [part_frames+48]
    asm mov es:[bx+P_FRAME],ax
    asm jmp L4232
L41f1:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_TYPE]
    asm cmp ax,0x6
    asm jz L4219
    asm cmp ax,0xf
    asm jz L4209
    asm cmp ax,0x4e
    asm jz L4229
    asm jmp L4232
L4209:
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(activate_15);
    asm add sp,0x4
    asm jmp L4232
L4219:
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(activate_6);
    asm add sp,0x4
    asm jmp L4232
L4229:
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0x1
L4232:
    asm les bx,dword ptr local[0]
L4235:
    asm mov dx,es:[bx+P_EFFECT_NEXT_HI]
    asm mov ax,es:[bx+P_EFFECT_NEXT]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov ax,word ptr local[0]
    asm or ax,word ptr local[2]
    asm jz L4250
    asm jmp L419e
L4250:;
}

/* 2354:4253 | Type 35 */
void reset_35(PartPtr p)
{
    asm cmp word ptr [behavior_state+128],0x0
    asm jnz L427a
    asm mov si,0x2
L4262:
    asm inc si
    asm jz L4276
    asm push si
    asm push word ptr [part_anims+70]
    CALL(frame_end);
    asm add sp,0x4
    _AX |= _AX;
    asm jz L4262
L4276:
    asm mov word ptr [behavior_state+128],si
L427a:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L4289
    asm mov ax,0x2
    asm jmp L428b
L4289:
    _AX ^= _AX;
L428b:
    _DI = _AX;
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+128]
    asm jnz L429b
    asm inc di
L429b:
    _AX = _DI;
    _AX += _AX;
    asm mov bx,word ptr [part_types+70]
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

/* 2354:42C2 | Type 35 */
void flip_35(PartPtr p, int direction)
{
    if (direction)
        p->flags2 ^= 0x10;
    reset_35(p);
    finish_part(p);
    mark_part(p, 3);
    flag_part(p, 2);
}

/* 2354:4307 */
int speed_for_mass_35(PartPtr p)
{
    int mass = p->mass;
    int speed;

    if (mass < 6) speed = 0x1a00;
    else if (mass < 10) speed = 0x1800;
    else if (mass < 21) speed = 0x1600;
    else if (mass < 121) speed = 0x1400;
    else if (mass < 151) speed = 0x1200;
    else if (mass < 201) speed = 0x1000;
    else if (mass < 1801) speed = 0xe00;
    else speed = 0xc00;
    return speed;
}
