#include "behave.h"

int speed_for_mass_51(PartPtr p);
void helper_66a3(PartPtr p);

/* 2354:62E2 | Type 51 */
int collide_51(PartPtr p)
{
    int local[3];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov si,es:[bx+P_EDGE]
    asm mov ax,es:[bx+P_IMPACT_ANGLE]
    asm mov word ptr local[4],ax
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L6328
    asm mov bx,word ptr [part_types+102]
    asm mov ax,[bx+0x22]
    _AX -= _SI;
    asm add ax,0xfffe
    _SI = _AX;
    _AX |= _AX;
    asm jnl L6328
    asm add si,[bx+0x22]
L6328:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz L6350
    asm cmp si,0x5
    asm jz L633e
    asm cmp word ptr local[4],0x8000
    asm jnz L6350
L633e:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(helper_66a3);
    asm add sp,0x4
    _AX ^= _AX;
    asm jmp L6353
L6350:
    asm mov ax,0x1
L6353:;
    return _AX;
}

/* 2354:6356 | Type 51 */
void reset_51(PartPtr p)
{
    int side = (p->flags2 & 0x10) ? 1 : 0;
    p->storage = part_types[51]->shared_storage[side];
    vertex_angles(p);
}

/* 2354:6393 | Type 51 */
void update_51(PartPtr p)
{
    int local[8];
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L63a8
    asm jmp L65ea
L63a8:
    asm test byte ptr [render_flags],0x1
    asm jnz L63c1
    asm cmp word ptr es:[bx+P_FRAME],0x2
    asm jz L63dd
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x2
    asm jmp L63e6
L63c1:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm push word ptr es:[bx+P_FRAME]
    asm push word ptr [part_anims+102]
    CALL(frame_end);
    asm add sp,0x4
    asm cmp ax,0xffff
    asm jnz L63e6
L63dd:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x1
L63e6:
    asm push 0x40
    asm push 0x0
    asm push 0x0
    asm push 0x0
    asm push 0x1000
    asm push word ptr p[2]
    asm push word ptr p
    CALL(find_neighbors);
    asm add sp,0xe
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L640e
    asm mov ax,0x2c
    asm jmp L6411
L640e:
    asm mov ax,0x10
L6411:
    asm les bx,dword ptr p
    asm add ax,es:[bx+P_X]
    asm mov word ptr local[10],ax
    asm jmp L65cd
L641e:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_X]
    asm mov dx,es:[bx+P_WIDTH]
    asm sar dx,1
    _AX += _DX;
    asm mov word ptr local[8],ax
    asm push es
    asm les si,dword ptr p
    asm mov ax,es:[si+P_Y]
    asm add ax,0x1f
    asm pop es
    asm cmp es:[bx+P_Y],ax
    asm jg L6445
    asm jmp L65b1
L6445:
    asm mov es,word ptr local[2]
    CURRENT->flags &= ~0x1;
    asm mov ax,word ptr local[10]
    asm add ax,0xfff0
    asm cmp ax,word ptr local[8]
    asm jg L6481
    asm mov ax,word ptr local[10]
    asm add ax,0x10
    asm cmp ax,word ptr local[8]
    asm jl L6481
    asm push es
    asm mov es,word ptr p[2]
    asm mov ax,es:[si+P_Y]
    asm add ax,0x21
    asm pop es
    asm cmp es:[bx+P_Y],ax
    asm jnl L6481
    asm push word ptr local[2]
    asm push bx
    CALL(helper_66a3);
    asm add sp,0x4
L6481:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_VY],0xfc00
    asm jng L64ef
    asm push word ptr local[2]
    asm push bx
    CALL(speed_for_mass_51);
    asm add sp,0x4
    asm mov word ptr local[14],ax
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_SEPARATION_Y]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm mov dx,0x50
    _DX -= _AX;
    asm mov word ptr local[12],dx
    asm push dx
    asm push word ptr local[14]
    CALL(signed_product);
    asm add sp,0x4
    asm mov word ptr local[6],dx
    asm mov word ptr local[4],ax
    asm mov cl,0x6
    CALL(shift_right_long);
    _DI = _AX;
    asm les bx,dword ptr local[0]
    asm sub es:[bx+P_VY],di
    asm push word ptr local[2]
    asm push bx
    CALL(limit_velocity);
    asm add sp,0x4
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_VY],0xfc00
    asm jnl L64ef
    asm mov word ptr es:[bx+P_VY],0xfc00
L64ef:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_Y]
    asm cmp ax,es:[bx+P_OLD_Y]
    asm jnz L64ff
    asm jmp L65b1
L64ff:
    asm cmp word ptr es:[bx+P_TYPE],0x36
    asm jnz L651f
    asm cmp word ptr es:[bx+P_FRAME],0x6
    asm jnl L651f
    asm mov word ptr es:[bx+P_FRAME],0x6
    asm push word ptr local[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0x4
L651f:
    asm mov ax,word ptr local[10]
    asm add ax,0xfffc
    asm cmp ax,word ptr local[8]
    asm jng L654d
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_VX],0x200
    asm jnl L65b1
    _AX = _DI;
    asm sar ax,1
    asm add es:[bx+P_VX],ax
    asm cmp word ptr es:[bx+P_VX],0x200
    asm jng L65b1
    asm mov word ptr es:[bx+P_VX],0x200
    asm jmp L65b1
L654d:
    asm mov ax,word ptr local[10]
    asm add ax,0x4
    asm cmp ax,word ptr local[8]
    asm jnl L657b
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_VX],0xfe00
    asm jng L65b1
    _AX = _DI;
    asm sar ax,1
    asm sub es:[bx+P_VX],ax
    asm cmp word ptr es:[bx+P_VX],0xfe00
    asm jnl L65b1
    asm mov word ptr es:[bx+P_VX],0xfe00
    asm jmp L65b1
L657b:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_VX],0x0
    asm jng L6596
    _AX = _DI;
    asm sar ax,1
    asm sub es:[bx+P_VX],ax
    asm cmp word ptr es:[bx+P_VX],0x0
    asm jnl L65b1
    asm jmp L65a8
L6596:
    _AX = _DI;
    asm sar ax,1
    asm les bx,dword ptr local[0]
    asm add es:[bx+P_VX],ax
    asm cmp word ptr es:[bx+P_VX],0x0
    asm jng L65b1
L65a8:
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_VX],0x0
L65b1:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0x2d
    asm jnz L65ca
    _AX ^= _AX;
    asm mov es:[bx+P_SPAN_B],ax
    asm mov es:[bx+P_STATE],ax
    asm mov es:[bx+P_FRAME],ax
L65ca:
    asm les bx,dword ptr local[0]
L65cd:
    asm mov dx,es:[bx+P_EFFECT_NEXT_HI]
    asm mov ax,es:[bx+P_EFFECT_NEXT]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov ax,word ptr local[0]
    asm or ax,word ptr local[2]
    asm jz L65e8
    asm jmp L641e
L65e8:
    asm jmp L65f3
L65ea:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x0
L65f3:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,es:[bx+P_PREV_FRAME]
    asm jz L660c
    asm push word ptr p[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0x4
L660c:;
}

/* 2354:6610 | Type 51 */
void flip_51(PartPtr p, int direction)
{
    if (direction)
        p->flags2 ^= 0x10;
    reset_51(p);
    mark_part(p, 3);
    flag_part(p, 2);
}

/* 2354:664A */
int speed_for_mass_51(PartPtr p)
{
    int mass = p->mass;
    int speed;

    if (mass < 2) speed = 0xc00;
    else if (mass < 6) speed = 0xa00;
    else if (mass < 10) speed = 0x800;
    else if (mass < 21) speed = 0x600;
    else if (mass < 121) speed = 0x400;
    else if (mass < 151) speed = 0x200;
    else if (mass < 201) speed = 0x100;
    else speed = 0x80;
    return speed;
}

/* 2354:66A3 */
void helper_66a3(PartPtr p)
{
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_TYPE]
    asm cmp ax,0x4
    asm jz L66b9
    asm cmp ax,0x2a
    asm jz L66c4
    asm jmp L66c4
L66b9:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x1
    return;
L66c4:
    asm push 0x3
    asm push word ptr p[2]
    asm push word ptr p
    CALL(mark_part);
    asm add sp,0x6
    asm les bx,dword ptr p
    asm or word ptr es:[bx+P_FLAGS2],0x2000
}
