#include "behave.h"

void activate_6(PartPtr p);
void activate_15(PartPtr p);
void reset_21(PartPtr p);
void apply_effect(PartPtr p, int effect);

/* 2354:B9B9 */
void set_effect_box(PartPtr p, int left, int right, int top, int bottom)
{
    effect_left = p->position.x + left;
    effect_right = p->position.x + right;
    effect_top = p->position.y + top;
    effect_bottom = p->position.y + bottom;
}

/* 2354:B9E9 */
void apply_effects(PartPtr p, int effect, int left, int right, int top, int bottom)
{
    PartPtr other;
    set_effect_box(p, left, right, top, bottom);
    for (other = p->effect_next; other; other = other->effect_next)
        apply_effect(other, effect);
}

/* 2354:BA3E */
void apply_effect(PartPtr p, int effect)
{
    asm mov si,effect
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_TYPE]
    asm cmp ax,0x19
    asm jnz Lba55
    asm jmp Lbc0a
Lba55:
    asm jg Lba8c
    asm cmp ax,0x10
    asm jz Lbabc
    asm jg Lba79
    asm cmp ax,0x3
    asm jnz Lba66
    asm jmp Lbfd4
Lba66:
    asm cmp ax,0x6
    asm jnz Lba6e
    asm jmp Lbb5c
Lba6e:
    asm cmp ax,0xf
    asm jnz Lba76
    asm jmp Lbd12
Lba76:
    asm jmp Lc3cd
Lba79:
    asm cmp ax,0x15
    asm jnz Lba81
    asm jmp Lbd23
Lba81:
    asm cmp ax,0x16
    asm jnz Lba89
    asm jmp Lbcb3
Lba89:
    asm jmp Lc3cd
Lba8c:
    asm cmp ax,0x4e
    asm jnz Lba94
    asm jmp Lbe20
Lba94:
    asm jg Lbaa9
    asm cmp ax,0x25
    asm jnz Lba9e
    asm jmp Lbb6d
Lba9e:
    asm cmp ax,0x4d
    asm jnz Lbaa6
    asm jmp Lbb6d
Lbaa6:
    asm jmp Lc3cd
Lbaa9:
    asm cmp ax,0x89
    asm jnz Lbab1
    asm jmp Lbef2
Lbab1:
    asm cmp ax,0x8b
    asm jnz Lbab9
    asm jmp Lbfd4
Lbab9:
    asm jmp Lc3cd
Lbabc:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz Lbac9
    asm jmp Lc3cd
Lbac9:
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz Lbb1a
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm mov ax,es:[bx+P_X]
    asm add ax,0x19
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lbb0e
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x2d
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lbb0e
    asm jmp Lc3cd
Lbb0e:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x1
    asm jmp Lc3cd
Lbb1a:
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm push word ptr es:[bx+P_X]
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jz Lbb38
    asm jmp Lbbbf
Lbb38:
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x14
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lbb5a
    asm jmp Lc3cd
Lbb5a:
    asm jmp Lbbbf
Lbb5c:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(activate_6);
    asm add sp,0x4
    asm jmp Lc3cd
Lbb6d:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz Lbb7a
    asm jmp Lc3cd
Lbb7a:
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz Lbbcb
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm mov ax,es:[bx+P_X]
    asm add ax,0x20
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lbbbf
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x36
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lbbbf
    asm jmp Lc3cd
Lbbbf:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x1
    asm jmp Lc3cd
Lbbcb:
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm push word ptr es:[bx+P_X]
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lbc64
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x16
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lbc08
    asm jmp Lc3cd
Lbc08:
    asm jmp Lbc64
Lbc0a:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz Lbc17
    asm jmp Lc3cd
Lbc17:
    asm cmp si,0x1
    asm jz Lbc1f
    asm jmp Lc3cd
Lbc1f:
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz Lbc70
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm mov ax,es:[bx+P_X]
    asm add ax,0x19
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lbc64
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x23
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lbc64
    asm jmp Lc3cd
Lbc64:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x1
    asm jmp Lc3cd
Lbc70:
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0xa
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lbd06
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x14
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lbcb1
    asm jmp Lc3cd
Lbcb1:
    asm jmp Lbd06
Lbcb3:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz Lbcc0
    asm jmp Lc3cd
Lbcc0:
    asm cmp si,0x1
    asm jz Lbcc8
    asm jmp Lc3cd
Lbcc8:
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm mov ax,es:[bx+P_X]
    asm add ax,0xb
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lbd06
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x1b
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lbd06
    asm jmp Lc3cd
Lbd06:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x1
    asm jmp Lc3cd
Lbd12:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(activate_15);
    asm add sp,0x4
    asm jmp Lc3cd
Lbd23:
    _DI ^= _DI;
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x4
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lbd66
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0xc
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lbd66
    asm jmp Lc3cd
Lbd66:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x4
    asm jnl Lbd94
    asm cmp si,0x1
    asm jnz Lbd94
    asm push word ptr [effect_bottom]
    asm push word ptr [effect_top]
    asm mov ax,es:[bx+P_Y]
    asm add ax,0x7
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jz Lbd94
    asm mov di,0x1
Lbd94:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x4
    asm jl Lbdc1
    _SI |= _SI;
    asm jnz Lbdc1
    asm push word ptr [effect_bottom]
    asm push word ptr [effect_top]
    asm mov ax,es:[bx+P_Y]
    asm add ax,0x19
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jz Lbdc1
    asm mov di,0x1
Lbdc1:
    _DI |= _DI;
    asm jnz Lbdc8
    asm jmp Lc3cd
Lbdc8:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x4
    asm jnl Lbdd9
    asm add word ptr es:[bx+P_FRAME],0x4
    asm jmp Lbde1
Lbdd9:
    asm les bx,dword ptr p
    asm sub word ptr es:[bx+P_FRAME],0x4
Lbde1:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(reset_21);
    asm push 0x1
    asm push 0x1
    asm push 0x0
    asm push 0xbcd
    CALL(play_sound);
    asm add sp,0xc
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,es:[bx+P_SAVED_FRAME]
    asm jz Lbe14
    asm mov word ptr es:[bx+P_STATE],0x1
    asm jmp Lc3cd
Lbe14:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x0
    asm jmp Lc3cd
Lbe20:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz Lbe2d
    asm jmp Lc3cd
Lbe2d:
    asm push word ptr [effect_bottom]
    asm push word ptr [effect_top]
    asm mov ax,es:[bx+P_Y]
    asm add ax,0x8
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lbe6b
    asm push word ptr [effect_bottom]
    asm push word ptr [effect_top]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    asm add ax,0x18
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lbe6b
    asm jmp Lc3cd
Lbe6b:
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm push word ptr es:[bx+P_X]
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jz Lbe89
    asm jmp Lbf81
Lbe89:
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0xa
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jz Lbeab
    asm jmp Lbf81
Lbeab:
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x20
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jz Lbecd
    asm jmp Lbf81
Lbecd:
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x2e
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lbeef
    asm jmp Lc3cd
Lbeef:
    asm jmp Lbf81
Lbef2:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz Lbeff
    asm jmp Lc3cd
Lbeff:
    asm push word ptr [effect_bottom]
    asm push word ptr [effect_top]
    asm push word ptr es:[bx+P_Y]
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lbf39
    asm push word ptr [effect_bottom]
    asm push word ptr [effect_top]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    asm add ax,0xa
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lbf39
    asm jmp Lc3cd
Lbf39:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz Lbf8d
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm mov ax,es:[bx+P_X]
    asm add ax,0x1a
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lbf81
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x25
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lbf81
    asm jmp Lc3cd
Lbf81:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x1
    asm jmp Lc3cd
Lbf8d:
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0xb
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jz Lbfaf
    asm jmp Lc078
Lbfaf:
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x16
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lbfd1
    asm jmp Lc3cd
Lbfd1:
    asm jmp Lc078
Lbfd4:
    asm cmp si,0x1
    asm jz Lbfdc
    asm jmp Lc1cf
Lbfdc:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _AX |= _AX;
    asm jz Lbffa
    asm cmp ax,0x1
    asm jnz Lbfef
    asm jmp Lc084
Lbfef:
    asm cmp ax,0x2
    asm jnz Lbff7
    asm jmp Lc14f
Lbff7:
    asm jmp Lc3cd
Lbffa:
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x34
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lc03b
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x4f
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lc03b
    asm jmp Lc3cd
Lc03b:
    asm push word ptr [effect_bottom]
    asm push word ptr [effect_top]
    asm les bx,dword ptr p
    asm push word ptr es:[bx+P_Y]
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lc078
    asm push word ptr [effect_bottom]
    asm push word ptr [effect_top]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    asm add ax,0xe
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lc078
    asm jmp Lc3cd
Lc078:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x1
    asm jmp Lc3cd
Lc084:
    asm push word ptr [effect_bottom]
    asm push word ptr [effect_top]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    asm add ax,0x10
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lc0c5
    asm push word ptr [effect_bottom]
    asm push word ptr [effect_top]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    asm add ax,0x17
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lc0c5
    asm jmp Lc3cd
Lc0c5:
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x34
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lc103
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x4f
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jz Lc10c
Lc103:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x1
Lc10c:
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm push word ptr es:[bx+P_X]
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jz Lc12a
    asm jmp Lc3c4
Lc12a:
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x16
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lc14c
    asm jmp Lc3cd
Lc14c:
    asm jmp Lc3c4
Lc14f:
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm push word ptr es:[bx+P_X]
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lc18c
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x16
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lc18c
    asm jmp Lc3cd
Lc18c:
    asm push word ptr [effect_bottom]
    asm push word ptr [effect_top]
    asm les bx,dword ptr p
    asm push word ptr es:[bx+P_Y]
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jz Lc1aa
    asm jmp Lc3c4
Lc1aa:
    asm push word ptr [effect_bottom]
    asm push word ptr [effect_top]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    asm add ax,0xe
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lc1cc
    asm jmp Lc3cd
Lc1cc:
    asm jmp Lc3c4
Lc1cf:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _AX |= _AX;
    asm jz Lc1ed
    asm cmp ax,0x1
    asm jnz Lc1e2
    asm jmp Lc277
Lc1e2:
    asm cmp ax,0x2
    asm jnz Lc1ea
    asm jmp Lc348
Lc1ea:
    asm jmp Lc3cd
Lc1ed:
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm push word ptr es:[bx+P_X]
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lc22a
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x16
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lc22a
    asm jmp Lc3cd
Lc22a:
    asm push word ptr [effect_bottom]
    asm push word ptr [effect_top]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    asm add ax,0x1b
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lc26b
    asm push word ptr [effect_bottom]
    asm push word ptr [effect_top]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    asm add ax,0x26
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lc26b
    asm jmp Lc3cd
Lc26b:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x1
    asm jmp Lc3cd
Lc277:
    asm push word ptr [effect_bottom]
    asm push word ptr [effect_top]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    asm add ax,0x10
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lc2b8
    asm push word ptr [effect_bottom]
    asm push word ptr [effect_top]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    asm add ax,0x17
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lc2b8
    asm jmp Lc3cd
Lc2b8:
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x34
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lc2f6
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x4f
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jz Lc2ff
Lc2f6:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0xffff
Lc2ff:
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm push word ptr es:[bx+P_X]
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lc33c
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x16
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lc33c
    asm jmp Lc3cd
Lc33c:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x1
    asm jmp Lc3cd
Lc348:
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x34
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lc386
    asm push word ptr [effect_right]
    asm push word ptr [effect_left]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0x4f
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jz Lc3cd
Lc386:
    asm push word ptr [effect_bottom]
    asm push word ptr [effect_top]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    asm add ax,0x1b
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz Lc3c4
    asm push word ptr [effect_bottom]
    asm push word ptr [effect_top]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    asm add ax,0x26
    asm push ax
    CALL(between);
    asm add sp,0x6
    _AX |= _AX;
    asm jz Lc3cd
Lc3c4:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0xffff
Lc3cd:;
}
