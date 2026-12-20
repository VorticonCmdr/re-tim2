#include "behave.h"

int offsets_13[] = {-21, -34, -59};

int speed_for_mass_13(PartPtr p);
void apply_effects(PartPtr p, int effect, int left, int right, int top, int bottom);

/* 2354:1A0B | Type 13 */
void reset_13(PartPtr p)
{
    asm cmp word ptr [behavior_state+54],0x0
    asm jnz L1a48
    asm push 0x4
    asm push word ptr [part_anims+26]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+54],ax
    asm push 0x5
    asm push word ptr [part_anims+26]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+56],ax
    asm push 0xd
    asm push word ptr [part_anims+26]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+58],ax
L1a48:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L1a56
    asm mov al,0x12
    asm jmp L1a58
L1a56:
    asm mov al,0xc
L1a58:
    asm les bx,dword ptr p
    asm mov es:[bx+P_HUB_X],al
    asm mov byte ptr es:[bx+P_HUB_Y],0x12
    asm mov word ptr es:[bx+P_RADIUS],0x8
    asm mov bx,es:[bx+P_TYPE]
    _BX += _BX;
    asm mov bx,word ptr [part_types+bx]
    asm mov bx,[bx+0x46]
    asm mov ax,[bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_STORAGE],ax
    asm push word ptr p[2]
    asm push bx
    CALL(vertex_angles);
    asm add sp,0x4
}

/* 2354:1A8F | Type 13 */
void update_13(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+56]
    asm jl L1ab3
    asm cmp ax,word ptr [behavior_state+58]
    asm jnz L1aac
    asm jmp L1b7d
L1aac:
    asm inc word ptr es:[bx+P_FRAME]
    asm jmp L1b7d
L1ab3:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz L1afa
    asm push word ptr p[2]
    asm push bx
    CALL(belt_partner);
    asm add sp,0x4
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    _AX |= _DX;
    asm jz L1afa
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0xe
    asm jz L1ae4
    asm cmp word ptr es:[bx+P_TYPE],0x56
    asm jnz L1afa
L1ae4:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_PREV_FRAME]
    asm cmp ax,es:[bx+P_OLD_FRAME]
    asm jnz L1afa
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x0
L1afa:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz L1b7d
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L1b14
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnl L1b1e
    asm jmp L1b27
L1b14:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnl L1b27
L1b1e:
    asm les bx,dword ptr p
    asm dec word ptr es:[bx+P_FRAME]
    asm jmp L1b2e
L1b27:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
L1b2e:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+56]
    asm jnz L1b40
    asm mov ax,word ptr [behavior_state+54]
    asm jmp L1b4e
L1b40:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jg L1b5a
    asm mov ax,word ptr [behavior_state+56]
    asm dec ax
L1b4e:
    asm mov es:[bx+P_FRAME],ax
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_SPAN_A]
L1b5a:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_STATE]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm sar ax,1
    asm mov dx,0x8
    _CL = _AL;
    asm sar dx,cl
    asm cmp dx,es:[bx+P_SPAN_A]
    asm jg L1b7d
    asm mov ax,word ptr [behavior_state+56]
    asm mov es:[bx+P_FRAME],ax
L1b7d:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+56]
    asm jnl L1b8d
    asm jmp L1c5e
L1b8d:
    asm mov ax,word ptr [behavior_state+56]
    asm add ax,0x2
    asm cmp es:[bx+P_FRAME],ax
    asm jng L1b9c
    asm jmp L1c5e
L1b9c:
    asm push 0x0
    asm mov bx,es:[bx+P_FRAME]
    asm sub bx,word ptr [behavior_state+56]
    _BX += _BX;
    asm push word ptr [offsets_13+bx]
    asm push 0x1f
    asm push 0x0
    asm push 0x3000
    asm push word ptr p[2]
    asm push word ptr p
    CALL(find_in_box);
    asm push 0x0
    asm les bx,dword ptr p
    asm mov bx,es:[bx+P_FRAME]
    asm sub bx,word ptr [behavior_state+56]
    _BX += _BX;
    asm push word ptr [offsets_13+bx]
    asm push 0x1f
    asm push 0x0
    asm push 0x0
    asm push word ptr p[2]
    asm push word ptr p
    CALL(apply_effects);
    asm add sp,0x1c
    asm les bx,dword ptr p
    asm jmp L1c46
L1bea:
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS_HI],0x10
    asm jz L1c43
    asm push word ptr local[2]
    asm push bx
    CALL(speed_for_mass_13);
    asm add sp,0x4
    _SI = _AX;
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L1c15
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_VX],si
    asm jmp L1c20
L1c15:
    asm les bx,dword ptr local[0]
    _AX ^= _AX;
    _AX -= _SI;
    asm mov es:[bx+P_VX],ax
L1c20:
    asm les bx,dword ptr local[0]
    _AX ^= _AX;
    _AX -= _SI;
    asm mov es:[bx+P_VY],ax
    asm cmp word ptr es:[bx+P_TYPE],0x36
    asm jnz L1c43
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+48]
    asm jnl L1c43
    asm mov ax,word ptr [part_frames+48]
    asm mov es:[bx+P_FRAME],ax
L1c43:
    asm les bx,dword ptr local[0]
L1c46:
    asm mov dx,es:[bx+P_EFFECT_NEXT_HI]
    asm mov ax,es:[bx+P_EFFECT_NEXT]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov ax,word ptr local[0]
    asm or ax,word ptr local[2]
    asm jnz L1bea
L1c5e:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,es:[bx+P_PREV_FRAME]
    asm jz L1c77
    asm push word ptr p[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0x4
L1c77:;
}

/* 2354:1C7A | Type 13 */
void flip_13(PartPtr p, int direction)
{
    if (direction)
        p->flags2 ^= 0x10;
    reset_13(p);
    mark_connections(p, 3);
    mark_part(p, 3);
    flag_part(p, 2);
}

/* 2354:1CC1 */
int speed_for_mass_13(PartPtr p)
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
