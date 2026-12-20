#include "behave.h"

int delay_6 = 120;

void activate_6(PartPtr p);

/* 2354:0EDC | Type 6 */
void reset_6(PartPtr p)
{
    if (!behavior_state[15]) {
        behavior_state[15] = anim_start(part_anims[6], 6);
        behavior_state[16] = anim_start(part_anims[6], -1);
    }
    p->hub.x = p->flags2 & 0x10 ? 11 : 37;
    p->hub.y = 11;
    p->radius = 6;
    p->storage = part_types[p->type]->shared_storage[0];
    vertex_angles(p);
}

/* 2354:0F4F | Type 6 */
int collide_6(PartPtr p)
{
    activate_6(p->neighbor);
    return 1;
}

/* 2354:0F6C | Type 6 */
void update_6(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L0fd7
    asm push 0x0
    asm push 0x0
    asm push 0x10
    asm push -0x10
    asm push 0x1000
    asm push word ptr p[2]
    asm push bx
    CALL(find_neighbors);
    asm add sp,0xe
    asm les bx,dword ptr p
    asm jmp L0fbf
L0f98:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0xc
    asm jnz L0fbc
    asm push word ptr p[2]
    asm push word ptr p
    CALL(activate_6);
    asm add sp,0x4
    asm mov word ptr local[2],0x0
    asm mov word ptr local[0],0x0
    asm jmp L0fcf
L0fbc:
    asm les bx,dword ptr local[0]
L0fbf:
    asm mov dx,es:[bx+P_EFFECT_NEXT_HI]
    asm mov ax,es:[bx+P_EFFECT_NEXT]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
L0fcf:
    asm mov ax,word ptr local[0]
    asm or ax,word ptr local[2]
    asm jnz L0f98
L0fd7:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(belt_partner);
    asm add sp,0x4
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    _AX |= _DX;
    asm jz L1009
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS2_HI],0x8
    asm jnz L1009
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_STATE]
    _AX += _AX;
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_STATE],ax
L1009:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz L106a
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+30]
    asm jl L1035
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+32]
    asm jnz L1049
    asm test byte ptr [render_flags],0x1
    asm jz L1041
L1035:
    asm les bx,dword ptr p
    asm mov ax,word ptr [behavior_state+30]
    asm mov es:[bx+P_FRAME],ax
    asm jmp L1049
L1041:
    asm les bx,dword ptr p
    asm sub word ptr es:[bx+P_FRAME],0x2
L1049:
    asm les bx,dword ptr p
    asm dec word ptr es:[bx+P_SPAN_A]
    asm cmp word ptr es:[bx+P_SPAN_A],0x0
    asm jnz L10b0
    asm mov word ptr es:[bx+P_STATE],0x0
L105f:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x0
    asm jmp L10b0
L106a:
    asm test byte ptr [render_flags],0x1
    asm jz L10b0
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jz L108b
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+30]
    asm jnz L10b0
    asm jmp L105f
L108b:
    asm dec word ptr [delay_6]
    asm cmp word ptr [delay_6],0x0
    asm jg L10b0
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    CALL(random_word);
    asm mov bx,0xc8
    _DX ^= _DX;
    asm div bx
    asm add dx,0x28
    asm mov word ptr [delay_6],dx
L10b0:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,es:[bx+P_PREV_FRAME]
    asm jz L10c9
    asm push word ptr p[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0x4
L10c9:;
}

/* 2354:10CB | Type 6 */
void flip_6(PartPtr p, int direction)
{
    if (direction)
        p->flags2 ^= 0x10;
    reset_6(p);
    mark_connections(p, 3);
    mark_part(p, 3);
    flag_part(p, 2);
}

/* 2354:1112 */
void activate_6(PartPtr p)
{
    if (p->flags2 & 0x10) p->state = -1;
    else p->state = 1;
    p->span_a[0] = 100;
}

/* 2354:113C */
int bounds_type_6(PartPtr p)
{
    return p->frame < behavior_state[15] && p->frame != 0;
}
