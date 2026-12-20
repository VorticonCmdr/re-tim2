#include "behave.h"

int sequences_58[][2] = {{5,4}, {8,13}, {4,14}};

/* 2354:7326 | Type 58 */
int create_58(PartPtr p)
{
    asm cmp word ptr [behavior_state+220],0x0
    asm jz L7334
    asm jmp L73b4
L7334:
    _SI ^= _SI;
    asm jmp L738d
L7338:
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_58+bx]
    asm push word ptr [part_anims+116]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+218+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_58+4+bx]
    asm push word ptr [part_anims+116]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+222+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_58+8+bx]
    asm push word ptr [part_anims+116]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+226+bx],ax
    asm inc si
L738d:
    asm cmp si,0x2
    asm jl L7338
    asm push 0xe
    asm push word ptr [part_anims+116]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+230],ax
    asm push -0x1
    asm push word ptr [part_anims+116]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+232],ax
L73b4:
    asm mov ax,0x1
    return _AX;
}

/* 2354:73BA | Type 58 */
void update_58(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,es:[bx+P_SAVED_FRAME]
    asm jz L73dc
    asm mov ax,es:[bx+P_SAVED_FRAME]
    asm cmp ax,word ptr [behavior_state+220]
    asm jz L73dc
    asm jmp L7462
L73dc:
    asm push 0x32
    asm push 0x28
    asm push 0x14
    asm push 0x12
    asm push 0x1000
    asm push word ptr p[2]
    asm push word ptr p
    CALL(find_in_box);
    asm add sp,0xe
    asm les bx,dword ptr p
    asm jmp L744a
L73fa:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0x36
    asm jnz L7447
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+48]
    asm jnl L7447
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x1
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+220]
    asm jng L742e
    asm cmp ax,word ptr [behavior_state+230]
    asm jnl L742e
    asm mov ax,word ptr [behavior_state+230]
    asm mov es:[bx+P_FRAME],ax
L742e:
    asm push 0x3
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(mark_part);
    asm add sp,0x6
    asm les bx,dword ptr local[0]
    asm or word ptr es:[bx+P_FLAGS2],0x2000
L7447:
    asm les bx,dword ptr local[0]
L744a:
    asm mov dx,es:[bx+P_EFFECT_NEXT_HI]
    asm mov ax,es:[bx+P_EFFECT_NEXT]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov ax,word ptr local[0]
    asm or ax,word ptr local[2]
    asm jnz L73fa
L7462:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz L74d8
    asm cmp word ptr es:[bx+P_STATE],0x1
    asm jnz L7497
    asm mov word ptr es:[bx+P_STATE],0x2
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+220]
    asm jng L748e
    asm cmp ax,word ptr [behavior_state+230]
    asm jnl L748e
    asm mov ax,word ptr [behavior_state+230]
    asm jmp L74c6
L748e:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm jmp L74ca
L7497:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+226]
    asm jnz L74ad
    asm mov ax,word ptr [behavior_state+222]
    asm jmp L74c6
L74ad:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+228]
    asm jz L74c0
    asm cmp ax,word ptr [behavior_state+232]
    asm jnz L74ca
L74c0:
    asm les bx,dword ptr p
    asm mov ax,word ptr [behavior_state+224]
L74c6:
    asm mov es:[bx+P_FRAME],ax
L74ca:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x4
L74d8:;
}
