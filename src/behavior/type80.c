#include "behave.h"

int sequences_80[][3] = {{9,12,16}, {10,14,17}, {11,15,18}, {6,7,8}, {12,16,-1}};

void activate_6(PartPtr p);

/* 2354:917D | Type 80 */
void reset_80(PartPtr p)
{
    asm cmp word ptr [behavior_state+294],0x0
    asm jz L918c
    asm jmp L9226
L918c:
    _DI ^= _DI;
    asm jmp L921e
L9191:
    _BX = _DI;
    _BX += _BX;
    asm push word ptr [sequences_80+bx]
    asm push word ptr [part_anims+160]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _DI;
    _BX += _BX;
    asm mov word ptr [behavior_state+292+bx],ax
    _BX = _DI;
    _BX += _BX;
    asm push word ptr [sequences_80+6+bx]
    asm push word ptr [part_anims+160]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _DI;
    _BX += _BX;
    asm mov word ptr [part_frames+32+bx],ax
    _BX = _DI;
    _BX += _BX;
    asm push word ptr [sequences_80+12+bx]
    asm push word ptr [part_anims+160]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _DI;
    _BX += _BX;
    asm mov word ptr [behavior_state+298+bx],ax
    _BX = _DI;
    _BX += _BX;
    asm push word ptr [sequences_80+18+bx]
    asm push word ptr [part_anims+160]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _DI;
    _BX += _BX;
    asm mov word ptr [behavior_state+304+bx],ax
    _BX = _DI;
    _BX += _BX;
    asm push word ptr [sequences_80+24+bx]
    asm push word ptr [part_anims+160]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _DI;
    _BX += _BX;
    asm mov word ptr [part_frames+38+bx],ax
    asm inc di
L921e:
    asm cmp di,0x3
    asm jnl L9226
    asm jmp L9191
L9226:
    asm les bx,dword ptr p
    asm mov byte ptr es:[bx+P_CONTACT],0xd
    asm mov byte ptr es:[bx+P_CONTACT_Y],0x4b
    asm mov si,word ptr [part_types+160]
    asm mov si,[si+0x46]
    asm mov ax,[si]
    asm mov es:[bx+P_STORAGE],ax
    asm push word ptr p[2]
    asm push bx
    CALL(vertex_angles);
    asm add sp,0x4
}

/* 2354:9253 | Type 80 */
void update_80(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+38]
    asm jnl L926b
    _SI ^= _SI;
    asm jmp L9280
L926b:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+40]
    asm jnl L927d
    asm mov si,0x1
    asm jmp L9280
L927d:
    asm mov si,0x2
L9280:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L9298
    asm cmp word ptr es:[bx+P_SPAN_B],0x14
    asm jng L9298
    asm mov word ptr es:[bx+P_STATE],0x1
L9298:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L92a5
    asm jmp L9400
L92a5:
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+304+bx]
    asm jnz L92c6
    _BX = _SI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+298+bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_FRAME],ax
L92c6:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+304+bx]
    asm jnl L92da
    asm jmp L9373
L92da:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm push 0xa
    asm push -0xa
    asm push 0xa
    asm push -0xa
    asm push 0x1000
    asm push word ptr p[2]
    asm push word ptr p
    CALL(find_neighbors);
    asm add sp,0x12
    asm les bx,dword ptr p
    asm jmp L931c
L9303:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0x6
    asm jnz L9319
    asm push word ptr local[2]
    asm push bx
    CALL(activate_6);
    asm add sp,0x4
L9319:
    asm les bx,dword ptr local[0]
L931c:
    asm mov dx,es:[bx+P_EFFECT_NEXT_HI]
    asm mov ax,es:[bx+P_EFFECT_NEXT]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov ax,word ptr local[0]
    asm or ax,word ptr local[2]
    asm jnz L9303
    asm les bx,dword ptr p
    _AX ^= _AX;
    asm mov es:[bx+P_VY],ax
    asm mov es:[bx+P_VX],ax
    asm mov ax,es:[bx+P_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [part_frames+38+bx]
    asm jz L9352
    asm jmp L93f2
L9352:
    asm mov bx,word ptr p
    asm dec word ptr es:[bx+P_FRAME]
    asm push 0x3
    asm push word ptr p[2]
    asm push bx
    CALL(mark_part);
    asm add sp,0x6
    asm les bx,dword ptr p
    asm or word ptr es:[bx+P_FLAGS2],0x2000
    asm jmp L93f2
L9373:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [part_frames+32+bx]
    asm jl L93f2
    asm mov bx,word ptr p
    asm mov word ptr es:[bx+P_NEIGHBOR_HI],0x0
    asm mov word ptr es:[bx+P_NEIGHBOR],0x0
    asm sub word ptr es:[bx+P_VY],0x800
    asm cmp word ptr es:[bx+P_VY],0xe000
    asm jnl L93a9
    asm mov word ptr es:[bx+P_VY],0xe000
L93a9:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_Y],0x28
    asm jnl L93bf
    asm mov word ptr es:[bx+P_Y],0x27
    asm mov word ptr es:[bx+P_STATE],0x28
L93bf:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_STATE]
    asm cmp word ptr es:[bx+P_STATE],0x14
    asm jng L93dc
    _BX = _SI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+304+bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_FRAME],ax
L93dc:
    asm push 0x5e
    asm push 0x38
    asm push 0x15
    asm push 0x5
    asm push word ptr p[2]
    asm push word ptr p
    CALL(activate_nearby);
    asm add sp,0xc
L93f2:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x4
L9400:;
}
