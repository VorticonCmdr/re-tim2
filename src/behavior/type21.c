#include "behave.h"

void reset_21(PartPtr p);

/* 2354:2822 | Type 21 */
int collide_21(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov si,es:[bx+P_IMPACT_ANGLE]
    asm add si,0x4000
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_FRAME],0x4
    asm jnl L285c
    asm test si,0x8000
    asm jnz L2886
    asm add word ptr es:[bx+P_FRAME],0x4
    asm jmp L286a
L285c:
    asm test si,0x8000
    asm jz L2886
    asm les bx,dword ptr local[0]
    asm sub word ptr es:[bx+P_FRAME],0x4
L286a:
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(reset_21);
    asm push 0x1
    asm push 0x1
    asm push 0x0
    asm push 0xbcd
    CALL(play_sound);
    asm add sp,0xc
L2886:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,es:[bx+P_SAVED_FRAME]
    asm jz L289c
    asm mov word ptr es:[bx+P_STATE],0x1
    asm jmp L28a5
L289c:
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0x0
L28a5:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_TYPE],0x14
    asm jnz L28b3
    asm dec word ptr es:[bx+P_VX]
L28b3:
    _AX ^= _AX;
    return _AX;
}

/* 2354:28B8 | Type 21 */
void reset_21(PartPtr p)
{
    asm les bx,dword ptr p
    asm mov bx,es:[bx+P_TYPE]
    _BX += _BX;
    asm mov bx,word ptr [part_types+bx]
    asm mov bx,[bx+0x46]
    asm push bx
    asm mov bx,word ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x4
    asm jl L28db
    asm mov ax,0x1
    asm jmp L28dd
L28db:
    _AX ^= _AX;
L28dd:
    _AX += _AX;
    asm pop bx
    _BX += _AX;
    asm mov ax,[bx]
    asm les bx,dword ptr p
    asm mov es:[bx+P_STORAGE],ax
    asm mov word ptr es:[bx+P_VERTEX_COUNT],0x4
    asm push word ptr p[2]
    asm push bx
    CALL(vertex_angles);
    asm add sp,0x4
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_VERTEX_COUNT],0x1
    CURRENT->frame &= 0x4;
    asm mov ax,es:[bx+P_SOCKET0]
    asm or ax,es:[bx+P_SOCKET0_HI]
    asm jz L291d
    CURRENT->frame |= 0x1;
L291d:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_SOCKET1]
    asm or ax,es:[bx+P_SOCKET1_HI]
    asm jz L292f
    CURRENT->frame |= 0x2;
L292f:;
}

/* 2354:2931 | Type 21 */
void update_21(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    CURRENT->flags2 |= 0x40;
    asm mov cx,0x4
    asm jmp L296f
L2944:
    _AX = _CX;
    asm shl ax,0x2
    asm les bx,dword ptr p
    _BX += _AX;
    asm mov dx,es:[bx+P_LINK_HI]
    asm mov ax,es:[bx+P_LINK]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    _AX |= _DX;
    asm jz L296e
    asm mov bx,word ptr p
    asm mov ax,es:[bx+P_STATE]
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_STATE],ax
L296e:
    asm inc cx
L296f:
    asm cmp cx,0x6
    asm jl L2944
}

/* 2354:2976 | Type 21 */
void flip_21(PartPtr p, int direction)
{
    if (p->frame < 4) p->frame = 4;
    else p->frame = 0;
    p->saved_frame = p->frame;
    reset_21(p);
    mark_connections(p, 3);
    mark_part(p, 3);
    flag_part(p, 2);
}
