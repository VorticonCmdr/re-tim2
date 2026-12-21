#include "behave.h"

int delay_45 = 120;

/* 2354:5F21 | Type 45 */
void reset_45(PartPtr p)
{
    int local[1];
    asm cmp word ptr [behavior_state+188],0x0
    asm jnz L5f3f
    asm push 0x2
    asm push word ptr [part_anims+90]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+188],ax
L5f3f:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L5f4d
    asm mov al,0x4
    asm jmp L5f4f
L5f4d:
    asm mov al,0x30
L5f4f:
    asm les bx,dword ptr p
    asm mov es:[bx+P_CONTACT],al
    asm mov byte ptr es:[bx+P_CONTACT_Y],0x3
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L5f69
    asm mov ax,0x1
    asm jmp L5f6b
L5f69:
    _AX ^= _AX;
L5f6b:
    asm mov word ptr local[0],ax
    _AX += _AX;
    asm mov bx,word ptr [part_types+90]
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

/* 2354:5F91 | Type 45 */
void update_45(PartPtr p)
{
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L5fac
    asm cmp word ptr es:[bx+P_SPAN_B],0x14
    asm jng L5fac
    asm mov word ptr es:[bx+P_STATE],0x1
L5fac:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L5fb9
    asm jmp L6047
L5fb9:
    asm test byte ptr [render_flags],0x1
    asm jnz L5fda
    asm cmp word ptr es:[bx+P_FRAME],0x4
    asm jnz L5fcf
    asm mov word ptr es:[bx+P_FRAME],0x6
    asm jmp L600d
L5fcf:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x4
    asm jmp L600d
L5fda:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+188]
    asm jl L6003
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm push word ptr es:[bx+P_FRAME]
    asm push word ptr [part_anims+90]
    CALL(frame_end);
    asm add sp,0x4
    asm cmp ax,0xffff
    asm jnz L600d
L6003:
    asm les bx,dword ptr p
    asm mov ax,word ptr [behavior_state+188]
    asm mov es:[bx+P_FRAME],ax
L600d:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x4
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L603d
    asm push 0x5
    asm push -0x18
    asm push 0xa
    asm push -0x5
L602d:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(activate_nearby);
    asm add sp,0xc
    return;
L603d:
    asm push 0x5
    asm push -0x18
    asm push 0x37
    asm push 0x28
    asm jmp L602d
L6047:
    asm test byte ptr [render_flags],0x1
    asm jz L60a1
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jz L606e
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+188]
    asm jnz L6093
    asm mov word ptr es:[bx+P_FRAME],0x0
    asm jmp L6093
L606e:
    asm dec word ptr [delay_45]
    asm cmp word ptr [delay_45],0x0
    asm jg L60a1
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    CALL(random_word);
    asm mov bx,0xc8
    _DX ^= _DX;
    asm div bx
    asm add dx,0x28
    asm mov word ptr [delay_45],dx
L6093:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x4
L60a1:;
}
