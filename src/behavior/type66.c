#include "behave.h"

/* 2354:7D34 | Type 66 */
void reset_66(PartPtr p)
{
    p->state = 0;
}

/* 2354:7D42 | Type 66 */
void update_66(PartPtr p)
{
    int local[2];
    asm push 0xb
    asm push 0x6
    asm push 0xa
    asm push 0x7
    asm push 0x1000
    asm push word ptr p[2]
    asm push word ptr p
    CALL(find_in_box);
    asm add sp,0xe
    asm les bx,dword ptr p
    asm jmp L7db1
L7d67:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0x2a
    asm jnz L7dae
    asm push es
    asm les si,dword ptr p
    asm mov ax,es:[si+P_X]
    asm pop es
    asm sub ax,es:[bx+P_X]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm cmp ax,0xe
    asm jnl L7dae
    asm push 0x3
    asm push word ptr local[2]
    asm push bx
    CALL(mark_part);
    asm add sp,0x6
    asm les bx,dword ptr local[0]
    asm or word ptr es:[bx+P_FLAGS2],0x2000
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x1
    asm mov word ptr es:[bx+P_FRAME],0x0
L7dae:
    asm les bx,dword ptr local[0]
L7db1:
    asm mov dx,es:[bx+P_EFFECT_NEXT_HI]
    asm mov ax,es:[bx+P_EFFECT_NEXT]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov ax,word ptr local[0]
    asm or ax,word ptr local[2]
    asm jnz L7d67
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz L7dff
    asm inc word ptr es:[bx+P_FRAME]
    asm push word ptr es:[bx+P_FRAME]
    asm mov bx,es:[bx+P_TYPE]
    _BX += _BX;
    asm push word ptr [part_anims+bx]
    CALL(frame_end);
    asm add sp,0x4
    asm cmp ax,0xffff
    asm jnz L7dff
    asm les bx,dword ptr p
    asm dec word ptr es:[bx+P_FRAME]
    asm mov word ptr es:[bx+P_STATE],0x0
L7dff:;
}
