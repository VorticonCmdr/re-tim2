#include "behave.h"

void helper_385b(PartPtr p, int arg1, int arg2, int arg3, int arg4);

/* 2354:35C0 | Type 30 */
void update_30(PartPtr p)
{
    int local[8];
    asm push 0x0
    asm push 0x0
    asm push 0x20
    asm push -0x20
    asm push 0x3000
    asm push word ptr p[2]
    asm push word ptr p
    CALL(find_neighbors);
    asm add sp,0xe
    asm mov word ptr local[2],0x0
    asm mov word ptr local[0],0x0
    _AX ^= _AX;
    _SI = _AX;
    asm mov word ptr local[14],ax
    asm mov word ptr local[12],0x190
    asm les bx,dword ptr p
    asm jmp L37c8
L35fd:
    asm les bx,dword ptr local[4]
    asm cmp word ptr es:[bx+P_TYPE],0x19
    asm jz L363c
    asm cmp word ptr es:[bx+P_TYPE],0x1d
    asm jz L363c
    asm cmp word ptr es:[bx+P_TYPE],0x22
    asm jz L363c
    asm cmp word ptr es:[bx+P_TYPE],0x2d
    asm jz L363c
    asm cmp word ptr es:[bx+P_TYPE],0x4b
    asm jz L363c
    asm cmp word ptr es:[bx+P_TYPE],0x4e
    asm jz L363c
    asm cmp word ptr es:[bx+P_TYPE],0x4f
    asm jz L363c
    asm cmp word ptr es:[bx+P_TYPE],0x8a
    asm jz L363c
    asm jmp L36e1
L363c:
    asm les bx,dword ptr local[4]
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jnz L3649
    asm jmp L36e1
L3649:
    _SI |= _SI;
    asm jz L3650
    asm jmp L37af
L3650:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L3667
    asm les bx,dword ptr local[4]
    asm cmp word ptr es:[bx+P_SEPARATION_X],0x0
    asm jng L3675
    asm jmp L3672
L3667:
    asm les bx,dword ptr local[4]
    asm cmp word ptr es:[bx+P_SEPARATION_X],0x0
    asm jnl L3675
L3672:
    asm mov si,0x1
L3675:
    asm les bx,dword ptr local[4]
    asm cmp word ptr es:[bx+P_TYPE],0x19
    asm jnz L3693
    asm mov ax,es:[bx+P_FLAGS2]
    asm les bx,dword ptr p
    asm xor ax,es:[bx+P_FLAGS2]
    asm test al,0x10
    asm jnz L3691
    asm jmp L37af
L3691:
    asm jmp L36dc
L3693:
    asm les bx,dword ptr local[4]
    asm cmp word ptr es:[bx+P_TYPE],0x4b
    asm jnz L36ac
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+50]
    asm jl L36aa
    asm jmp L37af
L36aa:
    asm jmp L36dc
L36ac:
    asm les bx,dword ptr local[4]
    asm cmp word ptr es:[bx+P_TYPE],0x4e
    asm jnz L36c5
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+52]
    asm jl L36c3
    asm jmp L37af
L36c3:
    asm jmp L36dc
L36c5:
    asm les bx,dword ptr local[4]
    asm cmp word ptr es:[bx+P_TYPE],0x4f
    asm jz L36d2
    asm jmp L37af
L36d2:
    asm cmp word ptr es:[bx+P_STATE],0x1
    asm jnz L36dc
    asm jmp L37af
L36dc:
    _SI ^= _SI;
    asm jmp L37af
L36e1:
    asm les bx,dword ptr local[4]
    asm test byte ptr es:[bx+P_FLAGS3],0x4
    asm jnz L36ee
    asm jmp L37af
L36ee:
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz L36f8
    asm jmp L37af
L36f8:
    asm cmp word ptr local[14],0x0
    asm jz L3701
    asm jmp L37af
L3701:
    _DI ^= _DI;
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L371a
    asm les bx,dword ptr local[4]
    asm cmp word ptr es:[bx+P_SEPARATION_X],0x0
    asm jnl L3728
    asm jmp L3725
L371a:
    asm les bx,dword ptr local[4]
    asm cmp word ptr es:[bx+P_SEPARATION_X],0x0
    asm jng L3728
L3725:
    asm mov di,0x1
L3728:
    asm lea ax,local[8]
    asm push ax
    asm lea ax,local[10]
    asm push ax
    asm push word ptr local[6]
    asm push word ptr local[4]
    asm push word ptr p[2]
    asm push word ptr p
    CALL(helper_385b);
    asm add sp,0xc
    asm cmp word ptr local[10],0x30
    asm jnl L3752
    asm mov ax,word ptr local[8]
    asm cmp ax,word ptr local[10]
    asm jng L3754
L3752:
    _DI ^= _DI;
L3754:
    _DI |= _DI;
    asm jz L37af
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_SOCKET0_HI]
    asm mov ax,es:[bx+P_SOCKET0]
    asm cmp dx,word ptr local[6]
    asm jnz L3780
    asm cmp ax,word ptr local[4]
    asm jnz L3780
    asm mov dx,word ptr local[6]
    asm mov ax,word ptr local[4]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov word ptr local[14],0x1
    asm jmp L37af
L3780:
    asm les bx,dword ptr local[4]
    asm mov ax,es:[bx+P_SEPARATION_X]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm push ax
    asm mov ax,word ptr local[12]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm pop dx
    if ((int)_DX >= (int)_AX) goto L37af;
    asm mov ax,es:[bx+P_SEPARATION_X]
    asm mov word ptr local[12],ax
    asm mov dx,word ptr local[6]
    asm mov ax,word ptr local[4]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
L37af:
    _SI |= _SI;
    asm jz L37c5
    asm cmp word ptr local[14],0x0
    asm jz L37c5
    asm mov word ptr local[6],0x0
    asm mov word ptr local[4],0x0
    asm jmp L37d8
L37c5:
    asm les bx,dword ptr local[4]
L37c8:
    asm mov dx,es:[bx+P_EFFECT_NEXT_HI]
    asm mov ax,es:[bx+P_EFFECT_NEXT]
    asm mov word ptr local[6],dx
    asm mov word ptr local[4],ax
L37d8:
    asm mov ax,word ptr local[4]
    asm or ax,word ptr local[6]
    asm jz L37e3
    asm jmp L35fd
L37e3:
    _SI |= _SI;
    asm jnz L37f1
    asm mov word ptr local[2],0x0
    asm mov word ptr local[0],0x0
L37f1:
    asm les bx,dword ptr p
    asm mov dx,word ptr local[2]
    asm mov ax,word ptr local[0]
    asm mov es:[bx+P_SOCKET0_HI],dx
    asm mov es:[bx+P_SOCKET0],ax
    _AX |= _DX;
    asm jz L381c
    asm les bx,dword ptr local[0]
    asm inc word ptr es:[bx+P_SPAN_B]
    asm push word ptr p[2]
    asm push word ptr p
    CALL(mark_moving_part);
    asm add sp,0x4
L381c:;
}

/* 2354:3820 | Type 30 */
void flip_30(PartPtr p, int direction)
{
    asm cmp word ptr [bp+0xa],0x0
    asm jz L3831
    asm les bx,dword ptr p
    CURRENT->flags2 ^= 0x10;
L3831:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm push 0x3
    asm push word ptr p[2]
    asm push word ptr p
    CALL(mark_part);
    asm push 0x2
    asm push word ptr p[2]
    asm push word ptr p
    CALL(flag_part);
    asm add sp,0x10
}

/* 2354:385B */
void helper_385b(PartPtr p, int arg1, int arg2, int arg3, int arg4)
{
    int local[3];
    asm mov si,word ptr [bp+0xe]
    asm mov di,word ptr [bp+0x10]
    asm les bx,dword ptr p
    asm mov cx,es:[bx+P_X]
    asm mov ax,es:[bx+P_Y]
    asm add ax,0xb
    asm mov word ptr local[2],ax
    asm les bx,dword ptr [bp+0xa]
    asm mov ax,es:[bx+P_X]
    asm push ax
    asm mov al,es:[bx+P_CONTACT]
    asm cbw
    asm pop dx
    _DX += _AX;
    asm mov word ptr local[4],dx
    asm mov ax,es:[bx+P_Y]
    asm push ax
    asm mov al,es:[bx+P_CONTACT_Y]
    asm cbw
    asm pop dx
    _DX += _AX;
    asm mov word ptr local[0],dx
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L38b0
    _AX = _CX;
    asm sub ax,word ptr local[4]
    asm jmp L38bc
L38b0:
    asm les bx,dword ptr p
    asm add cx,es:[bx+P_DEFAULT_W]
    asm mov ax,word ptr local[4]
    _AX -= _CX;
L38bc:
    asm mov [si],ax
    asm mov ax,word ptr local[2]
    asm sub ax,word ptr local[0]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm mov [di],ax
}

/* 2354:38CF | Type 30 */
void draw_30(PartPtr p, int pass)
{
    int x[3], y[3];
    Point pos, size;
    PartPtr other;

    draw_sprite(p, pass);
    if ((other = p->connection.paths.sockets[0]) != 0 && action == 0x2000) {
        pen_color = fill_color = 14;
        x[1] = other->position.x + other->contact.x - origin_x;
        y[0] = p->position.y + 6 - origin_y;
        y[1] = other->position.y + other->contact.y - origin_y;
        y[2] = p->position.y + 16 - origin_y;
        x[0] = x[2] = ((p->flags2 & 0x10) ? p->position.x - 1 : p->position.x + 18) - origin_x;
        draw_polygon(3, x, y);
        if (x[0] < x[1]) {
            pos.x = x[0];
            size.x = x[1] - x[0] + 1;
        } else {
            pos.x = x[1];
            size.x = x[0] - x[1] + 1;
        }
        _AX = y[0];
        if ((int)_AX >= y[1]) _AX = y[1];
        pos.y = _AX;
        size.y = (y[2] < y[1] ? y[1] : y[2]) - pos.y + 1;
        mark_area(&pos, &size, 2);
    }
}
