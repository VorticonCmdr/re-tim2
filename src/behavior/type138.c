#include "behave.h"

/* 2354:B661 | Type 138 */
void reset_138(PartPtr p)
{
    asm cmp word ptr [behavior_state+360],0x0
    asm jnz Lb67d
    asm push 0x2
    asm push word ptr [part_anims+276]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+360],ax
Lb67d:
    asm les bx,dword ptr p
    asm mov byte ptr es:[bx+P_CONTACT],0xc
    asm mov byte ptr es:[bx+P_CONTACT_Y],0x1
    asm mov si,word ptr [part_types+276]
    asm mov si,[si+0x46]
    asm mov ax,[si]
    asm mov es:[bx+P_STORAGE],ax
    asm push word ptr p[2]
    asm push bx
    CALL(vertex_angles);
    asm add sp,0x4
}

/* 2354:B6A9 | Type 138 */
void update_138(PartPtr p)
{
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz Lb6c4
    asm cmp word ptr es:[bx+P_SPAN_B],0x14
    asm jng Lb6c4
    asm mov word ptr es:[bx+P_STATE],0x1
Lb6c4:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz Lb743
    asm test byte ptr [render_flags],0x1
    asm jnz Lb6ef
    asm cmp word ptr es:[bx+P_FRAME],0x3
    asm jnz Lb6e4
    asm mov word ptr es:[bx+P_FRAME],0x5
    asm jmp Lb722
Lb6e4:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x3
    asm jmp Lb722
Lb6ef:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+360]
    asm jl Lb718
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm push word ptr es:[bx+P_FRAME]
    asm push word ptr [part_anims+276]
    CALL(frame_end);
    asm add sp,0x4
    asm cmp ax,0xffff
    asm jnz Lb722
Lb718:
    asm les bx,dword ptr p
    asm mov ax,word ptr [behavior_state+360]
    asm mov es:[bx+P_FRAME],ax
Lb722:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm push 0x4
    asm push -0x10
    asm push 0x11
    asm push 0x6
    asm push word ptr p[2]
    asm push word ptr p
    CALL(activate_nearby);
    asm add sp,0x10
Lb743:;
}
