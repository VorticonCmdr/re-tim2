#include "behave.h"

int delay_36 = 120;
int sequences_36[][3] = {{2,12,25}, {17,18,21}, {9,14,23}, {8,15,24}, {12,25,-1}};
Anchor anchors_36[] = {{42,80}, {4,42}, {80,42}};

/* 2354:4361 | Type 36 */
void update_36(PartPtr p)
{
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L437d
    asm cmp word ptr es:[bx+P_SPAN_B],0x14
    asm jng L437d
    asm mov word ptr es:[bx+P_STATE],0x1
L437d:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_SAVED_FRAME]
    asm cmp ax,word ptr [part_frames+10]
    asm jl L4390
    asm mov ax,0x1
    asm jmp L4392
L4390:
    _AX ^= _AX;
L4392:
    asm push ax
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_SAVED_FRAME]
    asm cmp ax,word ptr [part_frames+12]
    asm jl L43a6
    asm mov ax,0x1
    asm jmp L43a8
L43a6:
    _AX ^= _AX;
L43a8:
    asm pop dx
    _DX += _AX;
    _SI = _DX;
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L43ba
    asm jmp L44d0
L43ba:
    asm mov ax,es:[bx+P_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+130+bx]
    asm jnl L43d9
    _BX = _SI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+130+bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_FRAME],ax
    asm jmp L43e0
L43d9:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
L43e0:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+142+bx]
    asm jnz L4411
    asm test byte ptr [render_flags],0x1
    asm jz L4409
    _BX = _SI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+136+bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_FRAME],ax
    asm jmp L4411
L4409:
    asm les bx,dword ptr p
    asm sub word ptr es:[bx+P_FRAME],0x2
L4411:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [part_frames+14+bx]
    asm jl L446f
    _AX = _SI;
    _AX |= _AX;
    asm jz L4434
    asm cmp ax,0x1
    asm jz L444d
    asm cmp ax,0x2
    asm jz L4458
    asm jmp L4461
L4434:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_NEIGHBOR_HI],0x0
    asm mov word ptr es:[bx+P_NEIGHBOR],0x0
    asm sub word ptr es:[bx+P_VY],0x400
    asm jmp L4461
L444d:
    asm les bx,dword ptr p
    asm add word ptr es:[bx+P_VX],0x400
    asm jmp L4461
L4458:
    asm les bx,dword ptr p
    asm sub word ptr es:[bx+P_VX],0x400
L4461:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(limit_velocity);
    asm add sp,0x4
L446f:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x4
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [part_frames+14+bx]
    asm jnl L4491
    asm jmp L4531
L4491:
    _AX = _SI;
    _AX |= _AX;
    asm jz L44a4
    asm cmp ax,0x1
    asm jz L44ae
    asm cmp ax,0x2
    asm jz L44b8
    asm jmp L4531
L44a4:
    asm push 0x60
    asm push 0x3c
    asm push 0x31
    asm push 0x22
    asm jmp L44c0
L44ae:
    asm push 0x32
    asm push 0x23
    asm push 0x17
    asm push -0xa
    asm jmp L44c0
L44b8:
    asm push 0x31
    asm push 0x22
    asm push 0x60
    asm push 0x3c
L44c0:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(activate_nearby);
    asm add sp,0xc
    asm jmp L4531
L44d0:
    asm test byte ptr [render_flags],0x1
    asm jz L4531
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [part_frames+8+bx]
    asm jz L450c
    asm mov bx,word ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+130+bx]
    asm jnz L450c
    _BX = _SI;
    _BX += _BX;
    asm mov ax,word ptr [part_frames+8+bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_FRAME],ax
L450c:
    asm dec word ptr [delay_36]
    asm cmp word ptr [delay_36],0x0
    asm jg L4531
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    CALL(random_word);
    asm mov bx,0xc8
    _DX ^= _DX;
    asm div bx
    asm add dx,0x28
    asm mov word ptr [delay_36],dx
L4531:;
}

/* 2354:4534 | Type 36 */
void reset_36(PartPtr p)
{
    asm cmp word ptr [part_frames+10],0x0
    asm jz L4543
    asm jmp L45dd
L4543:
    _SI ^= _SI;
    asm jmp L45d5
L4548:
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_36+bx]
    asm push word ptr [part_anims+72]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [part_frames+8+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_36+6+bx]
    asm push word ptr [part_anims+72]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+130+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_36+12+bx]
    asm push word ptr [part_anims+72]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [part_frames+14+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_36+18+bx]
    asm push word ptr [part_anims+72]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+136+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_36+24+bx]
    asm push word ptr [part_anims+72]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+142+bx],ax
    asm inc si
L45d5:
    asm cmp si,0x3
    asm jnl L45dd
    asm jmp L4548
L45dd:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_SAVED_FRAME]
    asm cmp ax,word ptr [part_frames+10]
    asm jl L45f0
    asm mov ax,0x1
    asm jmp L45f2
L45f0:
    _AX ^= _AX;
L45f2:
    asm push ax
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_SAVED_FRAME]
    asm cmp ax,word ptr [part_frames+12]
    asm jl L4606
    asm mov ax,0x1
    asm jmp L4608
L4606:
    _AX ^= _AX;
L4608:
    asm pop dx
    _DX += _AX;
    _DI = _DX;
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [anchors_36+bx]
    asm les bx,dword ptr p
    asm mov es:[bx+P_CONTACT],ax
    asm mov bx,es:[bx+P_TYPE]
    _BX += _BX;
    asm mov bx,word ptr [part_types+bx]
    asm mov bx,[bx+0x46]
    _AX = _DI;
    _AX += _AX;
    _BX += _AX;
    asm mov ax,[bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_STORAGE],ax
    asm push word ptr p[2]
    asm push bx
    CALL(vertex_angles);
    asm add sp,0x4
}

/* 2354:464A | Type 36 */
void flip_36(PartPtr p, int direction)
{
    asm cmp word ptr [bp+0xa],0xf
    asm jnz L4681
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+8]
    asm jnz L4665
    asm mov ax,word ptr [part_frames+10]
    asm jmp L467d
L4665:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+10]
    asm jnz L4677
    asm mov ax,word ptr [part_frames+12]
    asm jmp L467d
L4677:
    asm les bx,dword ptr p
    asm mov ax,word ptr [part_frames+8]
L467d:
    asm mov es:[bx+P_FRAME],ax
L4681:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm mov es:[bx+P_SAVED_FRAME],ax
    asm push word ptr p[2]
    asm push bx
    CALL(reset_36);
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm push 0x3
    asm push word ptr p[2]
    asm push word ptr p
    CALL(mark_part);
    asm push 0x2
    asm push word ptr p[2]
    asm push word ptr p
    CALL(flag_part);
    asm add sp,0x14
}
