#include "behave.h"

void helper_ab56(PartPtr p, int arg1, int arg2);
void set_effect_box(PartPtr p, int left, int right, int top, int bottom);
void apply_effect(PartPtr p, int effect);

/* 2354:A919 | Type 116 */
int collide_116(PartPtr p)
{
    int local[5];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[6],dx
    asm mov word ptr local[4],ax
    asm mov ax,es:[bx+P_EDGE]
    asm mov word ptr local[8],ax
    asm les bx,dword ptr local[4]
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz La960
    asm mov bx,word ptr [part_types+232]
    asm mov ax,[bx+0x22]
    asm sub ax,word ptr local[8]
    asm add ax,0xfffe
    asm mov word ptr local[8],ax
    _AX |= _AX;
    asm jnl La960
    asm mov ax,[bx+0x22]
    asm add word ptr local[8],ax
La960:
    asm cmp word ptr local[8],0x0
    asm jz La969
    asm jmp Laa92
La969:
    asm les bx,dword ptr local[4]
    asm mov word ptr es:[bx+P_STATE],0x1
    asm push word ptr p[2]
    asm push word ptr p
    asm push word ptr local[6]
    asm push bx
    CALL(helper_ab56);
    asm add sp,0x8
    asm les bx,dword ptr local[4]
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz La9af
    asm push 0x21
    asm push 0x0
    asm push 0x2c
    asm push 0xb
    asm push 0x3000
    asm push word ptr local[6]
    asm push bx
    CALL(find_in_box);
    asm add sp,0xe
    asm push 0x21
    asm push 0x0
    asm push 0x2c
    asm push 0xb
    asm jmp La9d0
La9af:
    asm push 0x21
    asm push 0x0
    asm push 0x21
    asm push 0x0
    asm push 0x3000
    asm push word ptr local[6]
    asm push word ptr local[4]
    CALL(find_in_box);
    asm add sp,0xe
    asm push 0x21
    asm push 0x0
    asm push 0x21
    asm push 0x0
La9d0:
    asm push word ptr local[6]
    asm push word ptr local[4]
    CALL(set_effect_box);
    asm add sp,0xc
    asm les bx,dword ptr local[4]
    asm jmp Laa73
La9e4:
    asm les bx,dword ptr local[4]
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz Laa01
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_X]
    asm les bx,dword ptr local[4]
    asm sub ax,es:[bx+P_X]
    asm add ax,0xfff5
    asm jmp Laa12
Laa01:
    asm les bx,dword ptr local[4]
    asm mov ax,es:[bx+P_X]
    asm les bx,dword ptr local[0]
    asm sub ax,es:[bx+P_X]
    asm add ax,0x21
Laa12:
    _SI = _AX;
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_Y]
    asm les bx,dword ptr local[4]
    asm sub ax,es:[bx+P_Y]
    _DI = _AX;
    _DI |= _DI;
    asm jng Laa30
    _SI |= _SI;
    asm jl Laa70
    if ((int)_SI <= (int)_DI) goto Laa70;
Laa30:
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS_HI],0x10
    asm jz Laa60
    asm mov dx,word ptr local[2]
    asm mov ax,word ptr local[0]
    asm cmp dx,word ptr p[2]
    asm jnz Laa4a
    asm cmp ax,word ptr p
    asm jz Laa60
Laa4a:
    asm push word ptr local[2]
    asm push word ptr local[0]
    asm push word ptr local[6]
    asm push word ptr local[4]
    CALL(helper_ab56);
    asm add sp,0x8
    asm jmp Laa70
Laa60:
    asm push 0x0
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(apply_effect);
    asm add sp,0x6
Laa70:
    asm les bx,dword ptr local[0]
Laa73:
    asm mov dx,es:[bx+P_EFFECT_NEXT_HI]
    asm mov ax,es:[bx+P_EFFECT_NEXT]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov ax,word ptr local[0]
    asm or ax,word ptr local[2]
    asm jz Laa8e
    asm jmp La9e4
Laa8e:
    _AX ^= _AX;
    asm jmp Laa95
Laa92:
    asm mov ax,0x1
Laa95:;
    return _AX;
}

/* 2354:AA99 | Type 116 */
void reset_116(PartPtr p)
{
    int side = (p->flags2 & 0x10) ? 1 : 0;
    p->storage = part_types[116]->shared_storage[side];
    vertex_angles(p);
}

/* 2354:AAD6 | Type 116 */
void update_116(PartPtr p)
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

/* 2354:AB11 | Type 116 */
void flip_116(PartPtr p, int direction)
{
    if (direction)
        p->flags2 ^= 0x10;
    reset_116(p);
    finish_part(p);
    mark_part(p, 3);
    flag_part(p, 2);
}

/* 2354:AB56 */
void helper_ab56(PartPtr p, int arg1, int arg2)
{
    int local[1];
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm mov dx,es:[bx+P_WIDTH]
    asm sar dx,1
    _AX += _DX;
    _DI = _AX;
    asm les bx,dword ptr [bp+0xa]
    asm mov ax,es:[bx+P_X]
    asm mov dx,es:[bx+P_WIDTH]
    asm sar dx,1
    _AX += _DX;
    asm mov word ptr local[0],ax
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz Lab8f
    _AX -= _DI;
    asm jmp Lab94
Lab8f:
    _AX = _DI;
    asm sub ax,word ptr local[0]
Lab94:
    asm sar ax,1
    _SI = _AX;
    asm sub si,0x3
    asm cmp si,0x8
    asm jng Laba5
    asm mov si,0x8
    asm jmp Labad
Laba5:
    asm cmp si,-0x7
    asm jnl Labad
    asm mov si,0xfff9
Labad:
    asm add si,0x8
    asm shl si,0x9
    asm lea ax,[si-0x1000]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm add ax,0xd800
    asm les bx,dword ptr [bp+0xa]
    asm mov es:[bx+P_VY],ax
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz Labd9
    asm les bx,dword ptr [bp+0xa]
    asm mov es:[bx+P_VX],si
    asm jmp Labe4
Labd9:
    asm les bx,dword ptr [bp+0xa]
    _AX ^= _AX;
    _AX -= _SI;
    asm mov es:[bx+P_VX],ax
Labe4:
    asm les bx,dword ptr [bp+0xa]
    asm cmp word ptr es:[bx+P_TYPE],0x36
    asm jnz Lac0b
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+48]
    asm jnl Lac0b
    asm mov ax,word ptr [part_frames+48]
    asm mov es:[bx+P_FRAME],ax
    asm push word ptr [bp+0xc]
    asm push bx
    CALL(finish_part);
    asm add sp,0x4
Lac0b:;
}
