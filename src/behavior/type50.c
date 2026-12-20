#include "behave.h"

/* 2354:615C | Type 50 */
void update_50(PartPtr p)
{
    int local[2];
    asm push word ptr p[2]
    asm push word ptr p
    CALL(belt_partner);
    asm add sp,0x4
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    _AX |= _DX;
    asm jz L61b7
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS2_HI],0x8
    asm jnz L61b7
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L6199
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0x0
    asm jmp L61b7
L6199:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L61ae
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0xfffe
    asm jmp L61b7
L61ae:
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0x2
L61b7:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz L61f7
    asm inc word ptr es:[bx+P_FRAME]
    asm push word ptr es:[bx+P_FRAME]
    asm push word ptr [part_anims+100]
    CALL(frame_end);
    asm add sp,0x4
    asm cmp ax,0xffff
    asm jnz L6200
    asm test byte ptr [render_flags],0x1
    asm jz L61ed
    asm les bx,dword ptr p
    asm mov ax,word ptr [behavior_state+190]
    asm mov es:[bx+P_FRAME],ax
    asm jmp L6200
L61ed:
    asm les bx,dword ptr p
    asm sub word ptr es:[bx+P_FRAME],0x2
    asm jmp L6200
L61f7:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x0
L6200:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,es:[bx+P_PREV_FRAME]
    asm jz L6219
    asm push word ptr p[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0x4
L6219:;
}

/* 2354:621B | Type 50 */
void reset_50(PartPtr p)
{
    int local[1];
    asm cmp word ptr [behavior_state+190],0x0
    asm jnz L6244
    asm mov si,0x2
L622c:
    asm inc si
    asm jz L6240
    asm push si
    asm push word ptr [part_anims+100]
    CALL(frame_end);
    asm add sp,0x4
    _AX |= _AX;
    asm jz L622c
L6240:
    asm mov word ptr [behavior_state+190],si
L6244:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L6253
    asm mov ax,0x1
    asm jmp L6255
L6253:
    _AX ^= _AX;
L6255:
    asm mov word ptr local[0],ax
    _AX += _AX;
    asm mov bx,word ptr [part_types+100]
    asm add ax,[bx+0x46]
    _BX = _AX;
    asm mov ax,[bx]
    asm les bx,dword ptr p
    asm mov es:[bx+P_STORAGE],ax
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L6278
    asm mov al,0x38
    asm jmp L627a
L6278:
    asm mov al,0x9
L627a:
    asm les bx,dword ptr p
    asm mov es:[bx+P_HUB_X],al
    asm mov byte ptr es:[bx+P_HUB_Y],0x1d
    asm mov word ptr es:[bx+P_RADIUS],0x8
    asm push word ptr p[2]
    asm push bx
    CALL(vertex_angles);
    asm add sp,0x4
}

/* 2354:629B | Type 50 */
void flip_50(PartPtr p, int direction)
{
    if (direction)
        p->flags2 ^= 0x10;
    reset_50(p);
    mark_connections(p, 3);
    mark_part(p, 3);
    flag_part(p, 2);
}
