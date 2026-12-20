#include "behave.h"

/* 2354:2F64 | Type 26 */
int collide_26(PartPtr p)
{
    return 1;
}

/* 2354:2F6C | Type 26 */
void reset_26(PartPtr p)
{
    asm cmp word ptr [behavior_state+100],0x0
    asm jnz L2fa1
    asm mov si,0x3
    _DI ^= _DI;
    asm jmp L2f9c
L2f7f:
    asm inc si
    asm jz L2f93
    asm push si
    asm push word ptr [part_anims+52]
    CALL(frame_end);
    asm add sp,0x4
    _AX |= _AX;
    asm jz L2f7f
L2f93:
    _BX = _DI;
    _BX += _BX;
    asm mov word ptr [behavior_state+98+bx],si
    asm inc di
L2f9c:
    asm cmp di,0x5
    asm jl L2f7f
L2fa1:
    asm les bx,dword ptr p
    asm mov byte ptr es:[bx+P_HUB_X],0x49
    asm mov byte ptr es:[bx+P_HUB_Y],0xe
    asm mov word ptr es:[bx+P_RADIUS],0x8
    asm mov bx,es:[bx+P_TYPE]
    _BX += _BX;
    asm mov bx,word ptr [part_types+bx]
    asm mov bx,[bx+0x46]
    asm mov ax,[bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_STORAGE],ax
    asm push word ptr p[2]
    asm push bx
    CALL(vertex_angles);
    asm add sp,0x4
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x0
    asm mov ax,es:[bx+P_SOCKET0]
    asm or ax,es:[bx+P_SOCKET0_HI]
    asm jz L2fef
    CURRENT->frame |= 0x1;
L2fef:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_SOCKET1]
    asm or ax,es:[bx+P_SOCKET1_HI]
    asm jz L3001
    CURRENT->frame |= 0x2;
L3001:;
}

/* 2354:3005 | Type 26 */
void update_26(PartPtr p)
{
    int local[3];
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz L3054
    asm push word ptr p[2]
    asm push bx
    CALL(belt_partner);
    asm add sp,0x4
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    _AX |= _DX;
    asm jz L3054
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0xe
    asm jz L303e
    asm cmp word ptr es:[bx+P_TYPE],0x56
    asm jnz L3054
L303e:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_PREV_FRAME]
    asm cmp ax,es:[bx+P_OLD_FRAME]
    asm jnz L3054
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x0
L3054:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L3061
    asm jmp L3147
L3061:
    _DI ^= _DI;
    asm mov ax,es:[bx+P_SOCKET0]
    asm or ax,es:[bx+P_SOCKET0_HI]
    asm jz L3070
    _DI |= 0x1;
L3070:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_SOCKET1]
    asm or ax,es:[bx+P_SOCKET1_HI]
    asm jz L3080
    _DI |= 0x2;
L3080:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x4
    asm jnl L3099
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+98+bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_FRAME],ax
L3099:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jng L30c6
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+100+bx]
    asm jnz L30f0
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+98+bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_FRAME],ax
    asm jmp L30f0
L30c6:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+98+bx]
    asm jnz L30e9
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+100+bx]
    asm dec ax
    asm mov bx,word ptr p
    asm mov es:[bx+P_FRAME],ax
    asm jmp L30f0
L30e9:
    asm les bx,dword ptr p
    asm dec word ptr es:[bx+P_FRAME]
L30f0:
    asm test byte ptr [render_flags],0x1
    asm jnz L3139
    asm les bx,dword ptr p
    _SI = _DI;
    _SI += _SI;
    asm mov ax,word ptr [behavior_state+98+si]
    asm add ax,0x2
    asm cmp es:[bx+P_FRAME],ax
    asm jnz L3115
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+98+bx]
    asm jmp L3132
L3115:
    asm les bx,dword ptr p
    _SI = _DI;
    _SI += _SI;
    asm mov ax,word ptr [behavior_state+98+si]
    asm add ax,0x2
    asm cmp es:[bx+P_FRAME],ax
    asm jng L3139
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+98+bx]
    asm inc ax
L3132:
    asm les bx,dword ptr p
    asm mov es:[bx+P_FRAME],ax
L3139:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x4
L3147:
    asm mov word ptr local[4],0x4
    asm jmp L317c
L314e:
    asm mov ax,word ptr local[4]
    asm shl ax,0x2
    asm les bx,dword ptr p
    _BX += _AX;
    asm mov dx,es:[bx+P_LINK_HI]
    asm mov ax,es:[bx+P_LINK]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    _AX |= _DX;
    asm jz L3179
    asm mov bx,word ptr p
    asm mov ax,es:[bx+P_STATE]
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_STATE],ax
L3179:
    asm inc word ptr local[4]
L317c:
    asm cmp word ptr local[4],0x6
    asm jl L314e
}
