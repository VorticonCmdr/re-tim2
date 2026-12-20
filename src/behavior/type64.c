#include "behave.h"

/* 2354:7B91 | Type 64 */
int collide_64(PartPtr p)
{
    int local[3];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov ax,es:[bx+P_VY]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm push ax
    asm mov ax,es:[bx+P_VX]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm pop dx
    if ((int)_DX <= (int)_AX) goto L7be8;
    asm mov ax,es:[bx+P_VX]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm sar ax,0x2
    asm push ax
    asm mov ax,es:[bx+P_VX]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm sar ax,0x3
    _DX = _AX;
    asm pop ax
    _AX += _DX;
    asm push ax
    asm mov ax,es:[bx+P_VY]
    asm jmp L7c0e
L7be8:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_VY]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm sar ax,0x2
    asm push ax
    asm mov ax,es:[bx+P_VY]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm sar ax,0x3
    _DX = _AX;
    asm pop ax
    _AX += _DX;
    asm push ax
    asm mov ax,es:[bx+P_VX]
L7c0e:
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    _DX = _AX;
    asm pop ax
    _AX += _DX;
    _SI = _AX;
    asm cmp si,0x1c00
    asm jng L7c22
    asm jmp L7c25
L7c22:
    asm mov ax,0x1c00
L7c25:
    _SI = _AX;
    asm push word ptr p[2]
    asm push word ptr p
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(part_angle);
    asm add sp,0x8
    asm mov word ptr local[4],ax
    asm push 0x1c00
    asm push ax
    asm push word ptr p[2]
    asm push word ptr p
    CALL(set_velocity);
    asm add sp,0x8
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_TYPE],0x36
    asm jnz L7c6b
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+48]
    asm jnl L7c6b
    asm mov ax,word ptr [part_frames+48]
    asm mov es:[bx+P_FRAME],ax
L7c6b:
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0x1
    _AX ^= _AX;
    return _AX;
}

/* 2354:7C79 | Type 64 */
void update_64(PartPtr p)
{
    if (p->state) {
        p->frame = 1;
        p->state = 0;
        finish_part(p);
    } else if (p->frame) {
        p->frame = 0;
        finish_part(p);
    }
}
