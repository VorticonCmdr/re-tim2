#include "behave.h"

int thresholds_108[] = {0, 99, 199, 299, 499, 800};
int frames_108[] = {4, 5, 6, 7, 8, 9};

/* 2354:A32A | Type 108 */
void reset_108(PartPtr p)
{
    asm cmp word ptr [behavior_state+330],0x0
    asm jnz La35b
    _SI ^= _SI;
    asm jmp La356
La339:
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [frames_108+bx]
    asm push word ptr [part_anims+216]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+330+bx],ax
    asm inc si
La356:
    asm cmp si,0x6
    asm jl La339
La35b:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jnz La371
    asm mov ax,0x1
    asm mov es:[bx+P_FRAME],ax
    asm mov es:[bx+P_SAVED_FRAME],ax
La371:
    _SI ^= _SI;
    asm jmp La397
La375:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+330+bx]
    asm jnz La396
    _BX = _SI;
    _BX += _BX;
    asm mov ax,word ptr [thresholds_108+bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_SPAN_B],ax
La396:
    asm inc si
La397:
    asm cmp si,0x6
    asm jl La375
    asm les bx,dword ptr p
    asm mov byte ptr es:[bx+P_ANCHOR],0x10
    asm mov byte ptr es:[bx+P_ANCHOR_Y],0x1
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
}

/* 2354:A3CF | Type 108 */
void update_108(PartPtr p)
{
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+330]
    asm jnz La3e3
    asm jmp La47e
La3e3:
    asm cmp word ptr es:[bx+P_SPAN_B],0x0
    asm jnz La3ef
    _SI ^= _SI;
    asm jmp La435
La3ef:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_SPAN_B],0x64
    asm jnl La3ff
    asm mov si,0x1
    asm jmp La435
La3ff:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_SPAN_B],0xc8
    asm jnl La410
    asm mov si,0x2
    asm jmp La435
La410:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_SPAN_B],0x12c
    asm jnl La421
    asm mov si,0x3
    asm jmp La435
La421:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_SPAN_B],0x1f4
    asm jnl La432
    asm mov si,0x4
    asm jmp La435
La432:
    asm mov si,0x5
La435:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm push word ptr es:[bx+P_FRAME]
    asm push word ptr [part_anims+216]
    CALL(frame_end);
    asm add sp,0x4
    _AX |= _AX;
    asm jz La45f
    _BX = _SI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+330+bx]
    asm les bx,dword ptr p
    asm mov es:[bx+P_FRAME],ax
La45f:
    asm les bx,dword ptr p
    asm dec word ptr es:[bx+P_SPAN_B]
    asm jnl La470
    asm mov word ptr es:[bx+P_SPAN_B],0x0
La470:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x4
La47e:;
}

/* 2354:A481 | Type 108 */
void draw_108(PartPtr p, int pass)
{
    int local[1];
    asm mov si,word ptr [bp+0xa]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm mov word ptr local[0],ax
    asm cmp si,0x2
    asm jnz La4a0
    asm mov word ptr es:[bx+P_FRAME],0x5a
La4a0:
    asm push si
    asm push word ptr p[2]
    asm push word ptr p
    CALL(draw_sprite);
    asm add sp,0x6
    asm les bx,dword ptr p
    asm mov ax,word ptr local[0]
    asm mov es:[bx+P_FRAME],ax
}

/* 2354:A4BC | Type 108 */
void pull_108(PartPtr p, PartPtr other, int slot, int direction, int distance, long force)
{
    asm les bx,dword ptr [bp+0xa]
    asm mov si,es:[bx+P_ROPE]
    asm cmp word ptr [bp+0x10],0x1
    asm jnz La4d4
    asm inc word ptr [si+0x18]
    _AX ^= _AX;
    asm jmp La525
La4d4:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_TYPE],0x3
    asm jz La4e6
    asm cmp word ptr es:[bx+P_TYPE],0x8b
    asm jnz La4ff
La4e6:
    asm les bx,dword ptr [bp+0xa]
    asm mov dx,es:[bx+P_FORCE_HI]
    asm mov ax,es:[bx+P_FORCE]
    asm cmp dx,word ptr [bp+0x16]
    asm jl La523
    asm jg La51e
    asm cmp ax,word ptr [bp+0x14]
    asm jna La523
    asm jmp La51e
La4ff:
    asm les bx,dword ptr [bp+0xa]
    asm mov dx,es:[bx+P_FORCE_HI]
    asm mov ax,es:[bx+P_FORCE]
    asm add ax,es:[bx+P_FORCE]
    asm adc dx,es:[bx+P_FORCE_HI]
    asm cmp dx,word ptr [bp+0x16]
    asm jl La523
    asm jg La51e
    asm cmp ax,word ptr [bp+0x14]
    asm jna La523
La51e:
    asm mov ax,0x1
    asm jmp La525
La523:
    _AX ^= _AX;
La525:;
}
