#include "behave.h"

void activate_6(PartPtr p);
int speed_for_mass_62(PartPtr p);

/* 2354:7856 | Type 62 */
void reset_62(PartPtr p)
{
    int side;
    if (!behavior_state[127]) {
        behavior_state[127] = anim_start(part_anims[62], 3);
        behavior_state[128] = anim_start(part_anims[62], 4);
        behavior_state[129] = anim_start(part_anims[62], -1);
    }
    side = p->flags2 & 0x10 ? 1 : 0;
    p->storage = part_types[62]->shared_storage[side];
    vertex_angles(p);
}

/* 2354:78CD | Type 62 */
void flip_62(PartPtr p, int direction)
{
    if (direction)
        p->flags2 ^= 0x10;
    reset_62(p);
    finish_part(p);
    mark_part(p, 3);
    flag_part(p, 2);
}

/* 2354:7912 | Type 62 */
void update_62(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L7926
    asm jmp L79b7
L7926:
    asm cmp word ptr es:[bx+P_SPAN_B],0x28
    asm jnl L7951
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+256]
    asm jnl L7951
    asm add word ptr es:[bx+P_SPAN_B],0x2
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+256]
    asm jnz L796d
    asm mov ax,word ptr [behavior_state+254]
    asm jmp L7969
L7951:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_SPAN_B],0x28
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+256]
    asm jnl L796d
    asm mov ax,word ptr [behavior_state+256]
    asm dec ax
L7969:
    asm mov es:[bx+P_FRAME],ax
L796d:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_SPAN_B],0x28
    asm jnz L79ac
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+258]
    asm jnz L799e
    asm test byte ptr [render_flags],0x1
    asm jz L7996
    asm mov ax,word ptr [behavior_state+256]
    asm mov es:[bx+P_FRAME],ax
    asm jmp L799e
L7996:
    asm les bx,dword ptr p
    asm sub word ptr es:[bx+P_FRAME],0x2
L799e:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x4
L79ac:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x0
    asm jmp L7a32
L79b7:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_SPAN_B],0x0
    asm jz L79c7
    asm dec word ptr es:[bx+P_SPAN_B]
L79c7:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_SPAN_B],0x0
    asm jnz L79d8
    asm mov word ptr es:[bx+P_FRAME],0x0
L79d8:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+256]
    asm jnl L7a04
    asm cmp word ptr es:[bx+P_SPAN_B],0x0
    asm jz L7a24
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+256]
    asm jnz L7a24
    asm mov ax,word ptr [behavior_state+254]
    asm mov es:[bx+P_FRAME],ax
    asm jmp L7a24
L7a04:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_SPAN_B],0x0
    asm jz L7a24
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+258]
    asm jnz L7a24
    asm mov ax,word ptr [behavior_state+256]
    asm mov es:[bx+P_FRAME],ax
L7a24:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x4
L7a32:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+256]
    asm jnl L7a42
    asm jmp L7b6b
L7a42:
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L7a60
    asm cmp word ptr es:[bx+P_VX],0xff00
    asm jng L7a56
    asm sub word ptr es:[bx+P_VX],0x20
L7a56:
    asm push 0x0
    asm push -0x23
    asm push 0x4b
    asm push 0x1e
    asm jmp L7a78
L7a60:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_VX],0x100
    asm jnl L7a70
    asm add word ptr es:[bx+P_VX],0x20
L7a70:
    asm push 0x0
    asm push -0x23
    asm push 0x0
    asm push -0x2d
L7a78:
    asm push 0x3000
    asm push word ptr p[2]
    asm push word ptr p
    CALL(find_in_box);
    asm add sp,0xe
    asm les bx,dword ptr p
    asm jmp L7b50
L7a8f:
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS_HI],0x10
    asm jnz L7a9c
    asm jmp L7b1e
L7a9c:
    asm push word ptr local[2]
    asm push bx
    CALL(speed_for_mass_62);
    asm add sp,0x4
    _SI = _AX;
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L7ac5
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_VX],0x600
    asm jnl L7ad4
    asm add es:[bx+P_VX],si
    asm jmp L7ad4
L7ac5:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_VX],0xfa00
    asm jng L7ad4
    asm sub es:[bx+P_VX],si
L7ad4:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_VY],0xfa00
    asm jng L7ae3
    asm sub es:[bx+P_VY],si
L7ae3:
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(limit_velocity);
    asm add sp,0x4
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0x2d
    asm jz L7b0a
    asm cmp word ptr es:[bx+P_TYPE],0x4e
    asm jz L7b0a
    asm cmp word ptr es:[bx+P_TYPE],0x8a
    asm jnz L7b4d
L7b0a:
    asm les bx,dword ptr local[0]
    _AX ^= _AX;
    asm mov es:[bx+P_SPAN_B],ax
    asm mov es:[bx+P_STATE],ax
    asm mov es:[bx+P_FRAME],ax
    asm jmp L7b4d
L7b1e:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0x28
    asm jnz L7b37
    asm mov word ptr es:[bx+P_STATE],0x1
    asm mov word ptr es:[bx+P_SPAN_B],0x14
    asm jmp L7b4d
L7b37:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0x6
    asm jnz L7b4d
    asm push word ptr local[2]
    asm push bx
    CALL(activate_6);
    asm add sp,0x4
L7b4d:
    asm les bx,dword ptr local[0]
L7b50:
    asm mov dx,es:[bx+P_EFFECT_NEXT_HI]
    asm mov ax,es:[bx+P_EFFECT_NEXT]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov ax,word ptr local[0]
    asm or ax,word ptr local[2]
    asm jz L7b6b
    asm jmp L7a8f
L7b6b:;
}

/* 2354:7B6E */
int speed_for_mass_62(PartPtr p)
{
    int mass = p->mass;
    int speed;
    if (mass < 151) speed = 0x600;
    else speed = 0x400;
    return speed;
}
