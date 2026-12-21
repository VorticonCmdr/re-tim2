#include "behave.h"

char font_136[] = "RMN1_18.FNT";

/* 2354:B1F2 | Type 136 */
int create_136(PartPtr p)
{
    if (p) p->span_a[0] = 'A';
    else if (!behavior_state[176]) behavior_state[176] = load_font(font_136);
    return 1;
}

/* 2354:B223 | Type 136 */
int collide_136(PartPtr p)
{
    int local[3];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[4],dx
    asm mov word ptr local[2],ax
    asm mov ax,es:[bx+P_EDGE]
    asm mov word ptr local[0],ax
    asm cmp word ptr local[0],0x0
    asm jnz Lb280
    asm les bx,dword ptr local[2]
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz Lb280
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz Lb26c
    asm push 0x1
    asm push 0x1
    asm push 0x0
    asm push 0xc40
    CALL(play_sound);
    asm add sp,0x8
Lb26c:
    asm les bx,dword ptr local[2]
    asm mov word ptr es:[bx+P_STATE],0x1
    asm mov byte ptr es:[bx+P_REDRAW],0x2
    asm mov word ptr es:[bx+P_FRAME],0x1
Lb280:
    asm mov ax,0x1
    return _AX;
}

/* 2354:B285 | Type 136 */
void reset_136(PartPtr p)
{
    p->storage = part_types[136]->shared_storage[0];
    vertex_angles(p);
}

/* 2354:B2A9 | Type 136 */
void draw_136(PartPtr p, int pass)
{
    int local[3];
    asm push word ptr [bp+0xa]
    asm push word ptr p[2]
    asm push word ptr p
    CALL(draw_sprite);
    asm add sp,0x6
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz Lb346
    asm mov al,es:[bx+P_SPAN_A]
    asm mov byte ptr local[4],al
    asm mov byte ptr local[5],0x0
    asm mov byte ptr [text_mode],0x1
    asm mov byte ptr [text_color],0xf
    asm push word ptr [behavior_state+352]
    CALL(select_font);
    asm add sp,0x2
    asm push 0x0
    CALL(font_slot_height);
    asm add sp,0x2
    asm mov word ptr local[0],ax
    asm lea ax,local[4]
    asm push ax
    CALL(measure_near_text);
    asm add sp,0x2
    asm mov word ptr local[2],ax
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    asm add ax,0xd
    asm push ax
    asm mov ax,word ptr local[0]
    asm cwd
    _AX -= _DX;
    asm sar ax,1
    asm pop dx
    _DX -= _AX;
    asm push dx
    asm mov ax,es:[bx+P_X]
    asm add ax,0x19
    asm push ax
    asm mov ax,word ptr local[2]
    asm cwd
    _AX -= _DX;
    asm sar ax,1
    asm pop dx
    _DX -= _AX;
    asm push dx
    asm lea ax,local[4]
    asm push ax
    CALL(draw_near_text);
    asm push -0x1
    CALL(select_font);
    asm add sp,0x8
Lb346:;
}
