#include "behave.h"

void activate_6(PartPtr p);
void activate_15(PartPtr p);
void detonate_19(PartPtr p);
int speed_for_mass_41(PartPtr p);
void helper_570a(PartPtr p, int arg1);
void activate_55(PartPtr p);
void activate_74(PartPtr p);

/* 2354:548F | Type 41 */
void update_41(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x1
    asm inc word ptr es:[bx+P_FRAME]
    asm push word ptr es:[bx+P_FRAME]
    asm mov bx,es:[bx+P_TYPE]
    _BX += _BX;
    asm push word ptr [part_anims+bx]
    CALL(frame_end);
    asm add sp,0x4
    asm cmp ax,0xffff
    asm jnz L54df
    asm les bx,dword ptr p
    asm dec word ptr es:[bx+P_FRAME]
    asm push 0x3
    asm push word ptr p[2]
    asm push bx
    CALL(mark_part);
    asm add sp,0x6
    asm les bx,dword ptr p
    asm or word ptr es:[bx+P_FLAGS2],0x2000
    asm jmp L54ed
L54df:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x4
L54ed:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x1
    asm jz L54fa
    asm jmp L56a2
L54fa:
    asm mov word ptr es:[bx+P_FRAME],0x0
    asm push word ptr p[2]
    asm push bx
    CALL(finish_part);
    asm push 0x8
    asm push -0x18
    asm push 0x14
    asm push -0x28
    asm push 0x3000
    asm push word ptr p[2]
    asm push word ptr p
    CALL(find_neighbors);
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x1
    asm push word ptr p[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0x16
    asm les bx,dword ptr p
    asm jmp L567b
L553a:
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS_HI],0x10
    asm jnz L5547
    asm jmp L55f8
L5547:
    asm mov ax,es:[bx+P_TYPE]
    asm cmp ax,0x4a
    asm jz L5590
    asm jg L555e
    asm cmp ax,0x4
    asm jz L556a
    asm cmp ax,0x13
    asm jz L5582
    asm jmp L559e
L555e:
    asm cmp ax,0x4f
    asm jz L5576
    asm cmp ax,0x6d
    asm jz L5576
    asm jmp L559e
L556a:
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0x1
    asm jmp L5678
L5576:
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0x2
    asm jmp L5678
L5582:
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(detonate_19);
    asm jmp L5675
L5590:
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(activate_74);
    asm jmp L5675
L559e:
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(speed_for_mass_41);
    asm add sp,0x4
    _SI = _AX;
    asm push word ptr local[2]
    asm push word ptr local[0]
    asm push word ptr p[2]
    asm push word ptr p
    CALL(part_angle);
    asm add sp,0x8
    _DI = _AX;
    asm push si
    asm push ax
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(set_velocity);
    asm add sp,0x8
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0x36
    asm jz L55e1
    asm jmp L5678
L55e1:
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+48]
    asm jl L55ee
    asm jmp L5678
L55ee:
    asm mov ax,word ptr [part_frames+48]
    asm mov es:[bx+P_FRAME],ax
    asm jmp L5678
L55f8:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_TYPE]
    asm cmp ax,0x37
    asm jz L566a
    asm jg L5620
    asm cmp ax,0xf
    asm jz L563a
    asm jg L5619
    asm cmp ax,0x1
    asm jz L5654
    asm cmp ax,0x6
    asm jz L5647
    asm jmp L5678
L5619:
    asm cmp ax,0x30
    asm jz L5654
    asm jmp L5678
L5620:
    asm cmp ax,0x55
    asm jz L5654
    asm jg L5633
    asm cmp ax,0x3c
    asm jz L5654
    asm cmp ax,0x53
    asm jz L5654
    asm jmp L5678
L5633:
    asm cmp ax,0x7d
    asm jz L5654
    asm jmp L5678
L563a:
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(activate_15);
    asm jmp L5675
L5647:
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(activate_6);
    asm jmp L5675
L5654:
    asm push word ptr p[2]
    asm push word ptr p
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(helper_570a);
    asm add sp,0x8
    asm jmp L5678
L566a:
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(activate_55);
L5675:
    asm add sp,0x4
L5678:
    asm les bx,dword ptr local[0]
L567b:
    asm mov dx,es:[bx+P_EFFECT_NEXT_HI]
    asm mov ax,es:[bx+P_EFFECT_NEXT]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov ax,word ptr local[0]
    asm or ax,word ptr local[2]
    asm jz L5696
    asm jmp L553a
L5696:
    asm push 0x0
    asm push 0x0
    CALL(update_joints);
    asm add sp,0x4
L56a2:;
}

/* 2354:56A6 */
int speed_for_mass_41(PartPtr p)
{
    int mass = p->mass;
    int speed;

    if (mass < 2) speed = 0x1800;
    else if (mass < 6) speed = 0x1600;
    else if (mass < 10) speed = 0x1400;
    else if (mass < 21) speed = 0x1200;
    else if (mass < 121) speed = 0x1000;
    else if (mass < 151) speed = 0xe00;
    else if (mass < 201) speed = 0xc00;
    else if (mass < 1801) speed = 0xa00;
    else speed = 0x800;
    return speed;
}

/* 2354:570A */
void helper_570a(PartPtr p, int arg1)
{
    int local[6];
    asm push 0x3
    asm push word ptr p[2]
    asm push word ptr p
    CALL(mark_part);
    asm add sp,0x6
    asm les bx,dword ptr [bp+0xa]
    asm mov ax,es:[bx+P_X]
    asm mov dx,es:[bx+P_WIDTH]
    asm sar dx,1
    _AX += _DX;
    asm mov word ptr local[10],ax
    asm mov ax,es:[bx+P_Y]
    asm mov dx,es:[bx+P_HEIGHT]
    asm sar dx,1
    _AX += _DX;
    asm mov word ptr local[6],ax
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_WIDTH]
    asm cmp ax,es:[bx+P_HEIGHT]
    asm jg L5753
    asm jmp L587a
L5753:
    asm mov ax,word ptr local[10]
    asm add ax,0xffc0
    asm and ax,0xfff0
    asm add ax,0x8
    asm mov word ptr local[8],ax
    asm mov ax,word ptr local[10]
    asm add ax,0x18
    asm and ax,0xfff0
    asm add ax,0x8
    _SI = _AX;
    asm mov ax,es:[bx+P_X]
    asm cmp ax,word ptr local[8]
    asm jl L577c
    asm jmp L5828
L577c:
    asm add ax,es:[bx+P_WIDTH]
    if ((int)_AX > (int)_SI) goto L5787;
    asm jmp L5807
L5787:
    asm push word ptr p[2]
    asm push bx
    CALL(copy_part);
    asm add sp,0x4
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    _AX |= _DX;
    asm jnz L57a0
    asm jmp L59a9
L57a0:
    asm push 0x0
    asm push offset head_a
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(insert_part);
    asm les bx,dword ptr local[0]
    CURRENT->flags |= 0x10;
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,es:[bx+P_WIDTH]
    _AX -= _SI;
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_WIDTH],ax
    _AX = _SI;
    asm mov es:[bx+P_X],ax
    asm mov es:[bx+P_DRAW_X],ax
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_Y],ax
    asm mov es:[bx+P_DRAW_Y],ax
    asm les bx,dword ptr p
    asm mov ax,word ptr local[8]
    asm sub ax,es:[bx+P_X]
    asm mov es:[bx+P_WIDTH],ax
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(rectangle_vertices);
    asm add sp,0xc
    asm jmp L597a
L5807:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,es:[bx+P_WIDTH]
    asm cmp ax,word ptr local[8]
    asm jg L581a
    asm jmp L597a
L581a:
    asm mov ax,word ptr local[8]
    asm sub ax,es:[bx+P_X]
    asm mov es:[bx+P_WIDTH],ax
    asm jmp L597a
L5828:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,es:[bx+P_WIDTH]
    if ((int)_AX <= (int)_SI) goto L585b;
    asm cmp es:[bx+P_X],si
    asm jl L5840
    asm jmp L59a9
L5840:
    asm mov ax,es:[bx+P_X]
    asm add ax,es:[bx+P_WIDTH]
    _AX -= _SI;
    asm mov es:[bx+P_WIDTH],ax
    _AX = _SI;
    asm mov es:[bx+P_X],ax
    asm mov es:[bx+P_DRAW_X],ax
    asm jmp L597a
L585b:
    asm les bx,dword ptr p
    asm cmp es:[bx+P_X],si
    asm jl L5867
    asm jmp L59a9
L5867:
    asm mov ax,es:[bx+P_X]
    asm add ax,es:[bx+P_WIDTH]
    asm cmp ax,word ptr local[8]
    asm jg L5877
    asm jmp L59a9
L5877:
    asm jmp L59a0
L587a:
    asm mov ax,word ptr local[6]
    asm add ax,0xffc0
    asm and ax,0xfff0
    asm add ax,0x8
    asm mov word ptr local[4],ax
    asm mov ax,word ptr local[6]
    asm add ax,0x8
    asm and ax,0xfff0
    asm add ax,0x8
    _DI = _AX;
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    asm cmp ax,word ptr local[4]
    asm jl L58a6
    asm jmp L594d
L58a6:
    asm add ax,es:[bx+P_HEIGHT]
    if ((int)_AX > (int)_DI) goto L58b1;
    asm jmp L5930
L58b1:
    asm push word ptr p[2]
    asm push bx
    CALL(copy_part);
    asm add sp,0x4
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    _AX |= _DX;
    asm jnz L58ca
    asm jmp L59a9
L58ca:
    asm push 0x0
    asm push offset head_a
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(insert_part);
    asm les bx,dword ptr local[0]
    CURRENT->flags |= 0x10;
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    asm add ax,es:[bx+P_HEIGHT]
    _AX -= _DI;
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_HEIGHT],ax
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_X],ax
    asm mov es:[bx+P_DRAW_X],ax
    _AX = _DI;
    asm mov es:[bx+P_Y],ax
    asm mov es:[bx+P_DRAW_Y],ax
    asm les bx,dword ptr p
    asm mov ax,word ptr local[4]
    asm sub ax,es:[bx+P_Y]
    asm mov es:[bx+P_HEIGHT],ax
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(rectangle_vertices);
    asm add sp,0xc
    asm jmp L597a
L5930:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    asm add ax,es:[bx+P_HEIGHT]
    asm cmp ax,word ptr local[4]
    asm jng L597a
    asm mov ax,word ptr local[4]
    asm sub ax,es:[bx+P_Y]
    asm mov es:[bx+P_HEIGHT],ax
    asm jmp L597a
L594d:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    asm add ax,es:[bx+P_HEIGHT]
    if ((int)_AX <= (int)_DI) goto L598a;
    asm cmp es:[bx+P_Y],di
    asm jnl L59a9
    asm mov ax,es:[bx+P_Y]
    asm add ax,es:[bx+P_HEIGHT]
    _AX -= _DI;
    asm mov es:[bx+P_HEIGHT],ax
    _AX = _DI;
    asm mov es:[bx+P_Y],ax
    asm mov es:[bx+P_DRAW_Y],ax
L597a:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(rectangle_vertices);
    asm add sp,0x4
    asm jmp L59a9
L598a:
    asm les bx,dword ptr p
    asm cmp es:[bx+P_Y],di
    asm jnl L59a9
    asm mov ax,es:[bx+P_Y]
    asm add ax,es:[bx+P_HEIGHT]
    asm cmp ax,word ptr local[4]
    asm jng L59a9
L59a0:
    asm les bx,dword ptr p
    asm or word ptr es:[bx+P_FLAGS2],0x2000
L59a9:;
}
