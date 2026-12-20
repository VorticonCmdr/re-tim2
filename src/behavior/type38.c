#include "behave.h"

/* 2354:4F9B | Type 38 */
void reset_38(PartPtr p)
{
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x0
    asm mov ax,es:[bx+P_SOCKET0]
    asm or ax,es:[bx+P_SOCKET0_HI]
    asm jz L4fb6
    CURRENT->frame |= 0x1;
L4fb6:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_SOCKET1]
    asm or ax,es:[bx+P_SOCKET1_HI]
    asm jz L4fc8
    CURRENT->frame |= 0x2;
L4fc8:;
}

/* 2354:4FCA | Type 38 */
void update_38(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    CURRENT->flags2 |= 0x40;
    asm mov ax,word ptr [part_mode]
    asm and ax,0x7
    asm cmp ax,0x4
    asm jz L4fe8
    asm jmp L51f2
L4fe8:
    asm mov word ptr es:[bx+P_STATE],0x0
    asm push 0x1a
    asm push -0x1a
    asm push 0x1a
    asm push -0x1a
    asm push 0x3000
    asm push word ptr p[2]
    asm push bx
    CALL(find_neighbors);
    asm add sp,0xe
    asm les bx,dword ptr p
    asm jmp L51be
L500b:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L5018
    asm jmp L51bb
L5018:
    asm mov ax,es:[bx+P_TYPE]
    asm cmp ax,0x46
    asm jnz L5024
    asm jmp L50fd
L5024:
    asm jg L505e
    asm cmp ax,0x24
    asm jnz L502e
    asm jmp L50b6
L502e:
    asm jg L504b
    asm cmp ax,0x19
    asm jnz L5038
    asm jmp L5194
L5038:
    asm cmp ax,0x1d
    asm jnz L5040
    asm jmp L51b2
L5040:
    asm cmp ax,0x22
    asm jnz L5048
    asm jmp L51b2
L5048:
    asm jmp L51bb
L504b:
    asm cmp ax,0x29
    asm jnz L5053
    asm jmp L51b2
L5053:
    asm cmp ax,0x2d
    asm jnz L505b
    asm jmp L51b2
L505b:
    asm jmp L51bb
L505e:
    asm cmp ax,0x50
    asm jnz L5066
    asm jmp L514c
L5066:
    asm jg L507d
    asm cmp ax,0x4b
    asm jz L5090
    asm cmp ax,0x4e
    asm jz L50a3
    asm cmp ax,0x4f
    asm jnz L507a
    asm jmp L5140
L507a:
    asm jmp L51bb
L507d:
    asm cmp ax,0x6d
    asm jnz L5085
    asm jmp L5185
L5085:
    asm cmp ax,0x8a
    asm jnz L508d
    asm jmp L51b2
L508d:
    asm jmp L51bb
L5090:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+50]
    asm jnl L50a0
    asm jmp L51bb
L50a0:
    asm jmp L51b2
L50a3:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+52]
    asm jnl L50b3
    asm jmp L51bb
L50b3:
    asm jmp L51b2
L50b6:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_SAVED_FRAME]
    asm cmp ax,word ptr [part_frames+10]
    asm jl L50c9
    asm mov ax,0x1
    asm jmp L50cb
L50c9:
    _AX ^= _AX;
L50cb:
    asm push ax
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_SAVED_FRAME]
    asm cmp ax,word ptr [part_frames+12]
    asm jl L50df
    asm mov ax,0x1
    asm jmp L50e1
L50df:
    _AX ^= _AX;
L50e1:
    asm pop dx
    _DX += _AX;
    _SI = _DX;
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [part_frames+14+bx]
    asm jnl L50fa
    asm jmp L51bb
L50fa:
    asm jmp L51b2
L50fd:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_SAVED_FRAME]
    asm cmp ax,word ptr [part_frames+22]
    asm jl L5110
    asm mov ax,0x1
    asm jmp L5112
L5110:
    _AX ^= _AX;
L5112:
    asm push ax
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_SAVED_FRAME]
    asm cmp ax,word ptr [part_frames+24]
    asm jl L5126
    asm mov ax,0x1
    asm jmp L5128
L5126:
    _AX ^= _AX;
L5128:
    asm pop dx
    _DX += _AX;
    _SI = _DX;
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [part_frames+26+bx]
    asm jl L51bb
    asm jmp L51b2
L5140:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_STATE],0x1
    asm jnz L51bb
    asm jmp L51b2
L514c:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+38]
    asm jnl L515d
    _SI ^= _SI;
    asm jmp L5172
L515d:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+40]
    asm jnl L516f
    asm mov si,0x1
    asm jmp L5172
L516f:
    asm mov si,0x2
L5172:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [part_frames+32+bx]
    asm jl L51bb
    asm jmp L51b2
L5185:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+54]
    asm jng L51bb
    asm jmp L51b2
L5194:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_SEPARATION_X],0x0
    asm jnl L51a8
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jnz L51bb
    asm jmp L51b2
L51a8:
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L51bb
L51b2:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x1
L51bb:
    asm les bx,dword ptr local[0]
L51be:
    asm mov dx,es:[bx+P_EFFECT_NEXT_HI]
    asm mov ax,es:[bx+P_EFFECT_NEXT]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov ax,word ptr local[0]
    asm or ax,word ptr local[2]
    asm jz L51d9
    asm jmp L500b
L51d9:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz L51ea
    CURRENT->frame |= 0x4;
    asm jmp L51f2
L51ea:
    asm les bx,dword ptr p
    CURRENT->frame &= ~0x4;
L51f2:
    asm mov di,0x4
    asm jmp L5222
L51f7:
    _AX = _DI;
    asm shl ax,0x2
    asm les bx,dword ptr p
    _BX += _AX;
    asm mov dx,es:[bx+P_LINK_HI]
    asm mov ax,es:[bx+P_LINK]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    _AX |= _DX;
    asm jz L5221
    asm mov bx,word ptr p
    asm mov ax,es:[bx+P_STATE]
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_STATE],ax
L5221:
    asm inc di
L5222:
    asm cmp di,0x6
    asm jl L51f7
}
