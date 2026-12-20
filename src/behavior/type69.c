#include "behave.h"

/* 2354:7E86 | Type 69 */
void update_69(PartPtr p)
{
    int local[2];
    asm push 0x1
    asm push 0xfe70
    asm push 0x1f
    asm push 0x0
    asm push 0x1000
    asm push word ptr p[2]
    asm push word ptr p
    CALL(find_in_box);
    asm add sp,0xe
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_EFFECT_NEXT_HI]
    asm mov ax,es:[bx+P_EFFECT_NEXT]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    _DI ^= _DI;
    asm jmp L7f26
L7ebf:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm mov dx,es:[bx+P_DEFAULT_W]
    asm sar dx,1
    _AX += _DX;
    asm les bx,dword ptr local[0]
    asm mov dx,es:[bx+P_X]
    asm mov bx,es:[bx+P_DEFAULT_W]
    asm sar bx,1
    _DX += _BX;
    _AX -= _DX;
    _SI = _AX;
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_DEFAULT_W]
    asm sar dx,1
    if ((int)_AX <= (int)_DX) goto L7f07;
    _AX = _SI;
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm les bx,dword ptr local[0]
    asm mov dx,es:[bx+P_DEFAULT_W]
    asm sar dx,1
    if ((int)_AX > (int)_DX) goto L7f13;
L7f07:
    asm les bx,dword ptr local[0]
    asm or word ptr es:[bx+P_FLAGS3],0x800
    asm mov di,0x1
L7f13:
    asm les bx,dword ptr local[0]
    asm mov dx,es:[bx+P_EFFECT_NEXT_HI]
    asm mov ax,es:[bx+P_EFFECT_NEXT]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
L7f26:
    asm mov ax,word ptr local[0]
    asm or ax,word ptr local[2]
    asm jnz L7ebf
    _DI |= _DI;
    asm jz L7f6a
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm push word ptr es:[bx+P_FRAME]
    asm push word ptr [part_anims+138]
    CALL(frame_end);
    asm add sp,0x4
    asm cmp ax,0xffff
    asm jnz L7f73
    asm test byte ptr [render_flags],0x1
    asm jz L7f60
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x1
    asm jmp L7f73
L7f60:
    asm les bx,dword ptr p
    asm sub word ptr es:[bx+P_FRAME],0x2
    asm jmp L7f73
L7f6a:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x0
L7f73:;
}
