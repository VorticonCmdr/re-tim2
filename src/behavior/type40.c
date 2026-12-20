#include "behave.h"

/* 2354:535B | Type 40 */
void reset_40(PartPtr p)
{
    p->hub.x = 26;
    p->hub.y = 26;
    p->radius = 3;
}

/* 2354:5373 | Type 40 */
void update_40(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x0
    asm cmp word ptr es:[bx+P_SPAN_B],0x0
    asm jz L539d
    asm dec word ptr es:[bx+P_SPAN_B]
    asm cmp word ptr es:[bx+P_SPAN_B],0x0
    asm jz L539d
    asm mov word ptr es:[bx+P_STATE],0x1
L539d:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(belt_partner);
    asm add sp,0x4
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    _AX |= _DX;
    asm jz L53ef
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS2_HI],0x8
    asm jnz L53ef
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz L53e6
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L53db
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0xfffe
    asm jmp L53ef
L53db:
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0x2
    asm jmp L53ef
L53e6:
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0x0
L53ef:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz L542e
    asm inc word ptr es:[bx+P_FRAME]
    asm push word ptr es:[bx+P_FRAME]
    asm push word ptr [part_anims+80]
    CALL(frame_end);
    asm add sp,0x4
    asm cmp ax,0xffff
    asm jnz L5437
    asm test byte ptr [render_flags],0x1
    asm jz L5424
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x1
    asm jmp L5437
L5424:
    asm les bx,dword ptr p
    asm sub word ptr es:[bx+P_FRAME],0x2
    asm jmp L5437
L542e:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x0
L5437:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,es:[bx+P_PREV_FRAME]
    asm jz L5450
    asm push word ptr p[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0x4
L5450:;
}

/* 2354:5452 | Type 40 */
void flip_40(PartPtr p, int direction)
{
    asm cmp word ptr [bp+0xa],0x0
    asm jz L5463
    asm les bx,dword ptr p
    CURRENT->flags2 ^= 0x10;
L5463:
    asm push 0x3
    asm push word ptr p[2]
    asm push word ptr p
    CALL(mark_connections);
    asm push 0x3
    asm push word ptr p[2]
    asm push word ptr p
    CALL(mark_part);
    asm push 0x2
    asm push word ptr p[2]
    asm push word ptr p
    CALL(flag_part);
    asm add sp,0x12
}
