#include "behave.h"

/* 2354:B745 | Type 148 */
void update_148(PartPtr p)
{
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz Lb796
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+364]
    asm jl Lb76b
    asm cmp ax,word ptr [behavior_state+366]
    asm jnl Lb76b
    asm mov ax,word ptr [behavior_state+366]
    asm mov es:[bx+P_FRAME],ax
    asm jmp Lb772
Lb76b:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
Lb772:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+364]
    asm jnz Lb784
    asm mov ax,word ptr [behavior_state+362]
    asm jmp Lb7d3
Lb784:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+368]
    asm jnz Lb7d7
    asm mov ax,word ptr [behavior_state+366]
    asm jmp Lb7d3
Lb796:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jz Lb7d7
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+364]
    asm jl Lb7b0
    asm cmp ax,word ptr [behavior_state+366]
    asm jl Lb7bc
Lb7b0:
    asm les bx,dword ptr p
    asm mov ax,word ptr [behavior_state+364]
    asm mov es:[bx+P_FRAME],ax
    asm jmp Lb7c3
Lb7bc:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
Lb7c3:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+366]
    asm jnz Lb7d7
    asm mov ax,word ptr [behavior_state+364]
Lb7d3:
    asm mov es:[bx+P_FRAME],ax
Lb7d7:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x0
}

/* 2354:B7E2 | Type 148 */
void reset_148(PartPtr p)
{
    asm cmp word ptr [behavior_state+362],0x0
    asm jnz Lb831
    asm push 0x3
    asm push word ptr [part_anims+296]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+362],ax
    asm push 0x4
    asm push word ptr [part_anims+296]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+364],ax
    asm push 0x5
    asm push word ptr [part_anims+296]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+366],ax
    asm push -0x1
    asm push word ptr [part_anims+296]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+368],ax
Lb831:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x0
    asm mov si,word ptr [part_types+296]
    asm mov si,[si+0x46]
    asm mov ax,[si]
    asm mov es:[bx+P_STORAGE],ax
    asm push word ptr p[2]
    asm push bx
    CALL(vertex_angles);
    asm add sp,0x4
}
