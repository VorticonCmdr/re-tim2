#include "behave.h"

Anchor anchors_72[] = {
    {13,7}, {13,6}, {13,5}, {12,5}, {11,5}, {2,7}, {2,6}, {2,5}, {3,5}, {4,5}
};

void reset_72(PartPtr p);

/* 2354:84CA | Type 72 */
void update_72(PartPtr p)
{
    if (p->frame != behavior_state[137]) {
        p->frame++;
        finish_part(p);
        reset_72(p);
    }
}

/* 2354:84F7 | Type 72 */
void reset_72(PartPtr p)
{
    asm cmp word ptr [behavior_state+274],0x0
    asm jnz L851f
    asm mov si,0x1
L8505:
    asm inc si
    asm jz L8519
    asm push si
    asm push word ptr [part_anims+144]
    CALL(frame_end);
    asm add sp,0x4
    _AX |= _AX;
    asm jz L8505
L8519:
    asm lea ax,[si-0x1]
    asm mov word ptr [behavior_state+274],ax
L851f:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _SI = _AX;
    asm cmp ax,0x4
    asm jng L8530
    asm mov si,0x4
L8530:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L8544
    _BX = _SI;
    _BX += _BX;
    asm mov ax,word ptr [anchors_72+10+bx]
    asm jmp L854c
L8544:
    _BX = _SI;
    _BX += _BX;
    asm mov ax,word ptr [anchors_72+bx]
L854c:
    asm les bx,dword ptr p
    asm mov es:[bx+P_ANCHOR],ax
}

/* 2354:8556 | Type 72 */
void pull_72(PartPtr p, PartPtr other, int slot, int direction, int distance, long force)
{
    asm les bx,dword ptr [bp+0xa]
    asm mov si,es:[bx+P_ROPE]
    asm cmp word ptr [bp+0x10],0x1
    asm jnz L856e
    asm inc word ptr [si+0x18]
    _AX ^= _AX;
    asm jmp L85bf
L856e:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_TYPE],0x3
    asm jz L8580
    asm cmp word ptr es:[bx+P_TYPE],0x8b
    asm jnz L8599
L8580:
    asm les bx,dword ptr [bp+0xa]
    asm mov dx,es:[bx+P_FORCE_HI]
    asm mov ax,es:[bx+P_FORCE]
    asm cmp dx,word ptr [bp+0x16]
    asm jl L85bd
    asm jg L85b8
    asm cmp ax,word ptr [bp+0x14]
    asm jna L85bd
    asm jmp L85b8
L8599:
    asm les bx,dword ptr [bp+0xa]
    asm mov dx,es:[bx+P_FORCE_HI]
    asm mov ax,es:[bx+P_FORCE]
    asm add ax,es:[bx+P_FORCE]
    asm adc dx,es:[bx+P_FORCE_HI]
    asm cmp dx,word ptr [bp+0x16]
    asm jl L85bd
    asm jg L85b8
    asm cmp ax,word ptr [bp+0x14]
    asm jna L85bd
L85b8:
    asm mov ax,0x1
    asm jmp L85bf
L85bd:
    _AX ^= _AX;
L85bf:;
}
