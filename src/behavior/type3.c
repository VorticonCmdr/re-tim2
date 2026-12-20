#include "behave.h"

Anchor anchors_3[] = {
    {9,22}, {11,10}, {13,1}, {70,1}, {71,10}, {72,22},
    {5,26}, {6,14}, {10,2}, {72,2}, {76,14}, {78,26}
};
Edge edges_3[] = {{0,32,79,3}, {0,17,79,17}, {0,3,79,32}};

void helper_06bb(PartPtr p, int arg1, int arg2, int arg3, int arg4, int arg5, int arg6);
int speed_for_mass_3(PartPtr p);
void helper_081d(PartPtr p, int arg1, int arg2, int arg3, int arg4, int arg5);
void apply_effects(PartPtr p, int effect, int left, int right, int top, int bottom);

/* 2354:0003 | Type 3, 139 */
int collide_3(PartPtr p)
{
    int local[4];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS2_HI],0x2
    asm jz L002e
    asm mov ax,0x1
    asm jmp L0115
L002e:
    asm les bx,dword ptr p
    asm mov di,es:[bx+P_EDGE]
    _DI |= _DI;
    asm jz L0044
    asm cmp di,0x2
    asm jz L0044
    asm cmp di,0x6
    asm jnz L0048
L0044:
    _SI ^= _SI;
    asm jmp L004b
L0048:
    asm mov si,0x1
L004b:
    _AX = _DI;
    _AX |= _AX;
    asm jz L005d
    asm cmp ax,0x2
    asm jz L0097
    asm cmp ax,0x6
    asm jz L00a8
    asm jmp L00bc
L005d:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm mov dx,es:[bx+P_WIDTH]
    asm sar dx,1
    _AX += _DX;
    asm les bx,dword ptr local[0]
    asm sub ax,es:[bx+P_X]
    asm mov word ptr local[6],ax
    asm cmp word ptr local[6],0x2c
    asm jl L0085
    asm cmp word ptr es:[bx+P_FRAME],0x2
    asm jnz L00b7
    asm jmp L00b2
L0085:
    asm cmp word ptr local[6],0x24
    asm jg L00b2
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jnz L00a1
    asm jmp L00b2
L0097:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jz L00b2
L00a1:
    asm mov word ptr local[4],0xffff
    asm jmp L00bc
L00a8:
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_FRAME],0x2
    asm jnz L00b7
L00b2:
    asm mov si,0x1
    asm jmp L00bc
L00b7:
    asm mov word ptr local[4],0x1
L00bc:
    _SI |= _SI;
    asm jnz L0113
    asm les bx,dword ptr p
    asm push word ptr es:[bx+P_NEIGHBOR_HI]
    asm push word ptr es:[bx+P_NEIGHBOR]
    asm push word ptr p[2]
    asm push bx
    CALL(can_pull);
    asm add sp,0x8
    _AX |= _AX;
    asm jz L0110
    asm les bx,dword ptr local[0]
    asm mov ax,word ptr local[4]
    asm mov es:[bx+P_STATE],ax
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_FORCE_HI]
    asm mov ax,es:[bx+P_FORCE]
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_FORCE_HI],dx
    asm mov es:[bx+P_FORCE],ax
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_NEIGHBOR_HI],0x0
    asm mov word ptr es:[bx+P_NEIGHBOR],0x0
    asm jmp L0113
L0110:
    asm mov si,0x1
L0113:
    _AX = _SI;
L0115:;
    return _AX;
}

/* 2354:0119 | Type 3, 139 */
void reset_3(PartPtr p)
{
    if (p->frame == 3) {
        p->anchor[0] = anchors_3[p->frame];
        p->anchor[1] = anchors_3[p->frame + 3];
    } else {
        p->anchor[0] = anchors_3[p->frame + 6];
        p->anchor[1] = anchors_3[p->frame + 9];
    }
    p->storage = part_types[p->type]->shared_storage[p->frame];
    vertex_angles(p);
}

/* 2354:019D | Type 3, 139 */
void flip_3(PartPtr p, int direction)
{
    if (direction) {
        if (p->frame) p->frame = 0;
        else p->frame = 2;
    }
    p->saved_frame = p->frame;
    reset_3(p);
    finish_part(p);
    mark_connections(p, 3);
    mark_part(p, 3);
    flag_part(p, 2);
}

/* 2354:020C | Type 3, 139 */
void update_3(PartPtr p)
{
    int local[5];
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L0221
    asm jmp L04be
L0221:
    CURRENT->flags2 |= 0x40;
    asm test byte ptr es:[bx+P_FLAGS2_HI],0x4
    asm jnz L027d
    asm les bx,dword ptr p
    asm push word ptr es:[bx+P_FORCE_HI]
    asm push word ptr es:[bx+P_FORCE]
    asm push 0x3e8
    asm push 0x8000
    asm push word ptr p[2]
    asm push bx
    asm push 0x0
    asm push 0x0
    CALL(helper_06bb);
    asm add sp,0x10
    _AX |= _AX;
    asm jz L025d
    asm les bx,dword ptr p
    asm or word ptr es:[bx+P_FLAGS2],0x200
    asm jmp L0288
L025d:
    asm les bx,dword ptr p
    asm push word ptr es:[bx+P_FORCE_HI]
    asm push word ptr es:[bx+P_FORCE]
    asm push 0x3e8
    asm push 0x0
    asm push word ptr p[2]
    asm push bx
    asm push 0x0
    asm push 0x0
    CALL(helper_06bb);
    asm add sp,0x10
L027d:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_STATE]
    asm add es:[bx+P_FRAME],ax
L0288:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,es:[bx+P_PREV_FRAME]
    asm jnz L0298
    asm jmp L04a9
L0298:
    asm push word ptr p[2]
    asm push bx
    CALL(reset_3);
    asm add sp,0x4
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_PREV_FRAME],0x0
    asm jz L02b4
    asm cmp word ptr es:[bx+P_PREV_FRAME],0x2
    asm jnz L02c5
L02b4:
    asm push 0x1
    asm push 0x1
    asm push 0x0
    asm push 0xc43
    CALL(play_sound);
    asm add sp,0x8
L02c5:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm mov dx,es:[bx+P_WIDTH]
    asm sar dx,1
    _AX += _DX;
    asm mov word ptr local[8],ax
    asm mov ax,es:[bx+P_FRAME]
    asm shl ax,0x3
    asm add ax,offset edges_3
    asm push ax
    asm push 0x1000
    asm push word ptr p[2]
    asm push bx
    CALL(find_on_line);
    asm add sp,0xc
    asm les bx,dword ptr p
    asm jmp L048e
L0302:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_X]
    asm mov dx,es:[bx+P_WIDTH]
    asm sar dx,1
    _AX += _DX;
    _DI = _AX;
    asm push word ptr local[2]
    asm push bx
    CALL(speed_for_mass_3);
    asm add sp,0x4
    _SI = _AX;
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_STATE]
    asm cmp ax,0xffff
    asm jz L0334
    asm cmp ax,0x1
    asm jz L034f
    asm jmp L0384
L0334:
    asm cmp di,word ptr local[8]
    asm jnl L0342
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_VY],si
    asm jmp L035f
L0342:
    asm les bx,dword ptr local[0]
    _AX ^= _AX;
    _AX -= _SI;
    asm mov es:[bx+P_VY],ax
    asm jmp L0378
L034f:
    asm cmp di,word ptr local[8]
    asm jnl L0371
    asm les bx,dword ptr local[0]
    _AX ^= _AX;
    _AX -= _SI;
    asm mov es:[bx+P_VY],ax
L035f:
    _AX = _SI;
    asm sar ax,0x2
    _DX ^= _DX;
    _DX -= _AX;
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_VX],dx
    asm jmp L0384
L0371:
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_VY],si
L0378:
    _AX = _SI;
    asm sar ax,0x2
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_VX],ax
L0384:
    asm push 0x3
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(mark_part);
    asm add sp,0x6
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_VY],0x0
    asm jnl L03fb
    asm mov ax,es:[bx+P_Y]
    asm add ax,0xfff0
    asm mov es:[bx+P_PREV_Y],ax
    asm push word ptr local[2]
    asm push bx
    CALL(resolve_motion);
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_Y]
    asm add ax,0x10
    asm mov es:[bx+P_PREV_Y],ax
    asm les bx,dword ptr p
    asm or word ptr es:[bx+P_FLAGS2],0x2000
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(resolve_motion);
    asm add sp,0x8
    asm les bx,dword ptr p
    asm and word ptr es:[bx+P_FLAGS2],0xdfff
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_Y]
    asm mov es:[bx+P_PREV_Y],ax
    asm cwd
    asm mov word ptr local[6],dx
    asm mov word ptr local[4],ax
    asm mov cl,0x9
    CALL(shift_left_long);
    asm jmp L0465
L03fb:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_Y]
    asm add ax,0x10
    asm mov es:[bx+P_PREV_Y],ax
    asm push word ptr local[2]
    asm push bx
    CALL(resolve_motion);
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_Y]
    asm add ax,0xfff0
    asm mov es:[bx+P_PREV_Y],ax
    asm les bx,dword ptr p
    asm or word ptr es:[bx+P_FLAGS2],0x2000
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(resolve_motion);
    asm add sp,0x8
    asm les bx,dword ptr p
    asm and word ptr es:[bx+P_FLAGS2],0xdfff
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_Y]
    asm mov es:[bx+P_PREV_Y],ax
    asm cwd
    asm mov word ptr local[6],dx
    asm mov word ptr local[4],ax
    asm add ax,0x1
    asm adc dx,0x0
    asm mov cl,0x9
    CALL(shift_left_long);
    asm add ax,0xffff
    asm adc dx,-0x1
L0465:
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_FIXED_Y_HI],dx
    asm mov es:[bx+P_FIXED_Y],ax
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0x36
    asm jnz L048b
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+48]
    asm jnl L048b
    asm mov ax,word ptr [part_frames+48]
    asm mov es:[bx+P_FRAME],ax
L048b:
    asm les bx,dword ptr local[0]
L048e:
    asm mov dx,es:[bx+P_EFFECT_NEXT_HI]
    asm mov ax,es:[bx+P_EFFECT_NEXT]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov ax,word ptr local[0]
    asm or ax,word ptr local[2]
    asm jz L04a9
    asm jmp L0302
L04a9:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x0
    asm mov word ptr es:[bx+P_FORCE_HI],0x0
    asm mov word ptr es:[bx+P_FORCE],0x0
L04be:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x1
    asm jnz L04f2
    asm cmp word ptr es:[bx+P_PREV_FRAME],0x0
    asm jnz L04f2
    asm push 0x1f
    asm push 0x10
    asm push 0x20
    asm push 0x0
    asm push 0x0
    asm push word ptr p[2]
    asm push bx
    CALL(helper_081d);
    asm add sp,0xe
    asm push 0x18
    asm push 0xc
    asm push 0x4f
    asm push 0x34
    asm push 0x1
    asm jmp L0583
L04f2:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x2
    asm jnz L0525
    asm cmp word ptr es:[bx+P_PREV_FRAME],0x1
    asm jnz L0525
    asm push 0x10
    asm push 0x0
    asm push 0x20
    asm push 0x0
    asm push 0x0
    asm push word ptr p[2]
    asm push bx
    CALL(helper_081d);
    asm add sp,0xe
    asm push 0x26
    asm push 0x18
    asm push 0x4f
    asm push 0x34
    asm push 0x1
    asm jmp L0583
L0525:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x1
    asm jnz L0552
    asm cmp word ptr es:[bx+P_PREV_FRAME],0x2
    asm jnz L0552
    asm push 0x10
    asm push 0xa
    asm push 0x16
    asm push 0x0
    asm push 0x1
    asm push word ptr p[2]
    asm push bx
    CALL(helper_081d);
    asm add sp,0xe
    asm push 0x20
    asm push 0x10
    asm jmp L057d
L0552:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jnz L0591
    asm cmp word ptr es:[bx+P_PREV_FRAME],0x1
    asm jnz L0591
    asm push 0x26
    asm push 0x15
    asm push 0x16
    asm push 0x0
    asm push 0x1
    asm push word ptr p[2]
    asm push bx
    CALL(helper_081d);
    asm add sp,0xe
    asm push 0x10
    asm push 0x0
L057d:
    asm push 0x4f
    asm push 0x34
    asm push 0x0
L0583:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(helper_081d);
    asm add sp,0xe
L0591:;
}

/* 2354:0595 | Type 3, 139 */
void pull_3(PartPtr p, PartPtr other, int slot, int direction, int distance, long force)
{
    int local[4];
    asm mov di,word ptr [bp+0x10]
    asm mov ax,word ptr [bp+0xe]
    _AX += _AX;
    asm les bx,dword ptr [bp+0xa]
    _BX += _AX;
    asm mov ax,es:[bx+P_ROPE]
    asm mov word ptr local[0],ax
    asm and di,0x8007
    _AX = _DI;
    asm and ax,0x7fff
    asm mov word ptr local[2],ax
    asm cmp word ptr local[2],0x1
    asm jz L05da
    asm mov bx,word ptr local[0]
    asm cmp word ptr [bx+0x18],0x0
    asm jz L05da
    asm test di,0x8000
    asm jnz L05d5
    asm dec word ptr [bx+0x18]
L05d5:
    _AX ^= _AX;
    asm jmp L06b7
L05da:
    asm les bx,dword ptr [bp+0xa]
    asm mov ax,es:[bx+P_STATE]
    asm mov word ptr local[4],ax
    _SI ^= _SI;
    asm cmp word ptr local[2],0x4
    asm jnz L0607
    asm cmp word ptr [bp+0xe],0x0
    asm jnz L05fb
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jnz L0633
    asm jmp L062e
L05fb:
    asm les bx,dword ptr [bp+0xa]
    asm cmp word ptr es:[bx+P_FRAME],0x2
    asm jnz L061d
    asm jmp L062e
L0607:
    asm cmp word ptr local[2],0x2
    asm jnz L0638
    asm cmp word ptr [bp+0xe],0x0
    asm jnz L0624
    asm les bx,dword ptr [bp+0xa]
    asm cmp word ptr es:[bx+P_FRAME],0x2
    asm jz L062e
L061d:
    asm mov word ptr local[6],0x1
    asm jmp L0638
L0624:
    asm les bx,dword ptr [bp+0xa]
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jnz L0633
L062e:
    asm mov si,0x1
    asm jmp L0638
L0633:
    asm mov word ptr local[6],0xffff
L0638:
    _SI |= _SI;
    asm jnz L068e
    asm cmp word ptr local[2],0x1
    asm jz L068e
    asm les bx,dword ptr [bp+0xa]
    asm mov ax,word ptr local[6]
    asm mov es:[bx+P_STATE],ax
    asm push word ptr [bp+0x16]
    asm push word ptr [bp+0x14]
    asm push word ptr [bp+0x12]
    _AX = _DI;
    asm and ax,0x8000
    asm push ax
    asm push word ptr [bp+0xc]
    asm push bx
    asm push word ptr p[2]
    asm push word ptr p
    CALL(helper_06bb);
    asm add sp,0x10
    _SI = _AX;
    asm test di,0x8000
    asm jz L0681
    asm les bx,dword ptr [bp+0xa]
    asm mov ax,word ptr local[4]
    asm mov es:[bx+P_STATE],ax
    asm jmp L068e
L0681:
    _SI |= _SI;
    asm jnz L068e
    asm les bx,dword ptr [bp+0xa]
    asm or word ptr es:[bx+P_FLAGS2],0x400
L068e:
    _SI |= _SI;
    asm jz L069b
    asm les bx,dword ptr [bp+0xa]
    asm or word ptr es:[bx+P_FLAGS2],0x200
L069b:
    asm les bx,dword ptr [bp+0xa]
    asm test byte ptr es:[bx+P_FLAGS2_HI],0x2
    asm jz L06aa
    asm mov ax,0x1
    asm jmp L06b7
L06aa:
    asm cmp di,0x1
    asm jnz L06b5
    asm mov bx,word ptr local[0]
    asm inc word ptr [bx+0x18]
L06b5:
    _AX ^= _AX;
L06b7:;
}

/* 2354:06BB */
void helper_06bb(PartPtr p, int arg1, int arg2, int arg3, int arg4, int arg5, int arg6)
{
    int local[8];
    asm les bx,dword ptr [bp+0xa]
    asm test byte ptr es:[bx+P_FLAGS2_HI],0x2
    asm jz L06d3
    asm mov ax,0x1
    asm jmp L07cb
L06d3:
    asm mov word ptr local[12],0x0
    asm mov word ptr local[14],0x0
    asm jmp L07b9
L06e0:
    asm mov ax,word ptr local[14]
    _AX += _AX;
    asm les bx,dword ptr [bp+0xa]
    _BX += _AX;
    asm mov ax,es:[bx+P_ROPE]
    _SI = _AX;
    _AX |= _AX;
    asm jnz L06f7
    asm jmp L07b6
L06f7:
    asm push si
    asm push word ptr [bp+0xc]
    asm push word ptr [bp+0xa]
    CALL(rope_partner);
    asm add sp,0x6
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm cmp dx,word ptr p[2]
    asm jnz L0719
    asm cmp ax,word ptr p
    asm jnz L0719
    asm jmp L07b6
L0719:
    asm mov dx,[si+0x6]
    asm mov ax,[si+0x4]
    asm cmp dx,word ptr [bp+0xc]
    asm jnz L073b
    asm cmp ax,word ptr [bp+0xa]
    asm jnz L073b
    asm mov word ptr local[10],0x0
    asm mov al,[si+0x14]
    asm mov ah,0x0
    asm mov word ptr local[8],ax
    asm mov al,[si+0x15]
    asm jmp L074b
L073b:
    asm mov word ptr local[10],0x1
    asm mov al,[si+0x15]
    asm mov ah,0x0
    asm mov word ptr local[8],ax
    asm mov al,[si+0x14]
L074b:
    asm mov ah,0x0
    asm mov word ptr local[6],ax
    asm les bx,dword ptr [bp+0xa]
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jng L0762
    asm cmp word ptr local[8],0x0
    asm jnz L0768
    asm jmp L076d
L0762:
    asm cmp word ptr local[8],0x0
    asm jnz L076d
L0768:
    asm mov di,0x1
    asm jmp L076f
L076d:
    _DI ^= _DI;
L076f:
    asm push di
    asm push word ptr local[10]
    asm push si
    CALL(rope_direction);
    asm add sp,0x6
    asm mov word ptr local[4],ax
    asm mov ax,word ptr [bp+0xe]
    asm or word ptr local[4],ax
    asm push word ptr [bp+0x14]
    asm push word ptr [bp+0x12]
    asm push word ptr [bp+0x10]
    asm push word ptr local[4]
    asm push word ptr local[6]
    asm push word ptr local[2]
    asm push word ptr local[0]
    asm push word ptr [bp+0xc]
    asm push word ptr [bp+0xa]
    asm les bx,dword ptr local[0]
    asm mov bx,es:[bx+P_TYPE]
    _BX += _BX;
    asm mov bx,word ptr [part_types+bx]
    asm call dword ptr [bx+0x14]
    asm add sp,0x12
    asm mov word ptr local[12],ax
L07b6:
    asm inc word ptr local[14]
L07b9:
    asm cmp word ptr local[14],0x2
    asm jnl L07c8
    asm cmp word ptr local[12],0x0
    asm jnz L07c8
    asm jmp L06e0
L07c8:
    asm mov ax,word ptr local[12]
L07cb:;
}

/* 2354:07CF */
int speed_for_mass_3(PartPtr p)
{
    int mass = p->mass;
    int speed;

    if (mass < 2) speed = 0x1c00;
    else if (mass < 6) speed = 0x1a00;
    else if (mass < 10) speed = 0x1800;
    else if (mass < 21) speed = 0x1600;
    else if (mass < 121) speed = 0x1400;
    else if (mass < 151) speed = 0x1200;
    else speed = 0x1000;
    return speed;
}

/* 2354:081D */
void helper_081d(PartPtr p, int arg1, int arg2, int arg3, int arg4, int arg5)
{
    asm mov si,word ptr [bp+0xc]
    asm mov di,word ptr [bp+0xe]
    asm push word ptr [bp+0x12]
    asm push word ptr [bp+0x10]
    asm push di
    asm push si
    asm push 0x2000
    asm push word ptr p[2]
    asm push word ptr p
    CALL(find_in_box);
    asm push word ptr [bp+0x12]
    asm push word ptr [bp+0x10]
    asm push di
    asm push si
    asm push word ptr [bp+0xa]
    asm push word ptr p[2]
    asm push word ptr p
    CALL(apply_effects);
    asm add sp,0x1c
}
