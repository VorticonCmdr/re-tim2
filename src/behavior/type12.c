#include "behave.h"

int sequences_12[][2] = {{1,9}, {8,11}, {7,12}, {6,13}, {5,10}, {4,14}, {9,-1}};
int delay_12 = 120;

/* 2354:1259 | Type 12 */
void reset_12(PartPtr p)
{
    int local[1];
    asm cmp word ptr [part_frames+2],0x0
    asm jz L126a
    asm jmp L133c
L126a:
    _SI ^= _SI;
    asm jmp L1334
L126f:
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_12+bx]
    asm push word ptr [part_anims+24]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [part_frames+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_12+4+bx]
    asm push word ptr [part_anims+24]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+34+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_12+8+bx]
    asm push word ptr [part_anims+24]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+38+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_12+12+bx]
    asm push word ptr [part_anims+24]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+42+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_12+16+bx]
    asm push word ptr [part_anims+24]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+46+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_12+20+bx]
    asm push word ptr [part_anims+24]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [part_frames+4+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_12+24+bx]
    asm push word ptr [part_anims+24]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+50+bx],ax
    asm inc si
L1334:
    asm cmp si,0x2
    asm jnl L133c
    asm jmp L126f
L133c:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L134b
    asm mov ax,0x1
    asm jmp L134d
L134b:
    _AX ^= _AX;
L134d:
    asm mov word ptr local[0],ax
    _AX += _AX;
    asm mov bx,word ptr [part_types+24]
    asm add ax,[bx+0x46]
    _BX = _AX;
    asm mov ax,[bx]
    asm les bx,dword ptr p
    asm mov es:[bx+P_STORAGE],ax
    asm push word ptr p[2]
    asm push bx
    CALL(vertex_angles);
    asm add sp,0x4
}

/* 2354:1374 | Type 12 */
int collide_12(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+2]
    asm jnl L139f
    _SI ^= _SI;
    asm jmp L13a2
L139f:
    asm mov si,0x1
L13a2:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_TYPE],0xb
    asm jz L13df
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [part_frames+4+bx]
    asm jnl L13df
    _BX = _SI;
    _BX += _BX;
    asm mov ax,word ptr [part_frames+4+bx]
    asm mov bx,word ptr local[0]
    asm mov es:[bx+P_FRAME],ax
    asm mov word ptr es:[bx+P_SPAN_A],0x0
    asm push word ptr local[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0x4
L13df:
    asm mov ax,0x1
    return _AX;
}

/* 2354:13E5 | Type 12 */
void update_12(PartPtr p)
{
    int local[10];
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    asm sub ax,es:[bx+P_OLD_Y]
    asm mov word ptr local[16],ax
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm cmp ax,0x1
    asm jng L140c
    asm mov word ptr local[10],0x0
    asm jmp L1411
L140c:
    asm mov word ptr local[10],0x1
L1411:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+2]
    asm jnl L1422
    _DI ^= _DI;
    asm jmp L1425
L1422:
    asm mov di,0x1
L1425:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x20
    asm jz L1462
    asm test byte ptr es:[bx+P_FLAGS],0x2
    asm jz L1444
    CURRENT->flags2 &= ~0x20;
    asm mov word ptr es:[bx+P_FRAME],0x0
    asm jmp L196b
L1444:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [part_frames+4+bx]
    asm jz L1458
    asm jmp L196b
L1458:
    asm mov bx,word ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm jmp L196b
L1462:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [part_frames+bx]
    asm jnz L14d8
    asm test byte ptr [render_flags],0x1
    asm jnz L147d
    asm jmp L151a
L147d:
    asm dec word ptr [delay_12]
    asm cmp word ptr [delay_12],0x0
    asm jng L148b
    asm jmp L151a
L148b:
    CALL(random_word);
    asm mov bx,0x8c
    _DX ^= _DX;
    asm div bx
    asm add dx,0x50
    asm mov word ptr [delay_12],dx
    CALL(random_word);
    asm mov bx,0x3
    _DX ^= _DX;
    asm div bx
    _DX |= _DX;
    asm jz L14ba
    asm cmp dx,0x1
    asm jz L14c4
    asm cmp dx,0x2
    asm jz L14ce
    asm jmp L151a
L14ba:
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+34+bx]
    asm jmp L1513
L14c4:
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+38+bx]
    asm jmp L1513
L14ce:
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+42+bx]
    asm jmp L1513
L14d8:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jz L151a
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [part_frames+4+bx]
    asm jnl L151a
    asm mov bx,word ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm push word ptr es:[bx+P_FRAME]
    asm push word ptr [part_anims+24]
    CALL(frame_end);
    asm add sp,0x4
    _AX |= _AX;
    asm jz L151a
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [part_frames+bx]
L1513:
    asm les bx,dword ptr p
    asm mov es:[bx+P_FRAME],ax
L151a:
    asm cmp word ptr local[10],0x0
    asm jnz L1565
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+46+bx]
    asm jnl L1565
    asm mov bx,word ptr p
    asm cmp word ptr es:[bx+P_SPAN_A],0x4
    asm jng L155a
    CURRENT->flags2 |= 0x20;
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [part_frames+4+bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_FRAME],ax
    asm mov word ptr es:[bx+P_SPAN_A],0x0
    asm jmp L196b
L155a:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_SPAN_A]
    asm jmp L196b
L1565:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [part_frames+4+bx]
    asm jnl L1579
    asm jmp L16a0
L1579:
    asm mov bx,word ptr p
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+46+bx]
    asm jl L1589
    asm jmp L16a0
L1589:
    asm mov bx,word ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+46+bx]
    asm jnz L15ae
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [part_frames+4+bx]
    asm inc ax
    asm mov bx,word ptr p
    asm mov es:[bx+P_FRAME],ax
L15ae:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_SPAN_A]
    asm cmp word ptr es:[bx+P_SPAN_A],0xc
    asm jg L15c1
    asm jmp L196b
L15c1:
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L15cf
    asm mov word ptr local[6],0xffd4
    asm jmp L15d4
L15cf:
    asm mov word ptr local[6],0x2c
L15d4:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_SPAN_A],0x0
    asm mov ax,word ptr local[6]
    asm add es:[bx+P_X],ax
    asm push word ptr p[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0x4
    asm push word ptr p[2]
    asm push word ptr p
    CALL(overlaps_part);
    asm add sp,0x4
    _AX |= _AX;
    asm jz L1664
    asm mov ax,word ptr local[6]
    _AX += _AX;
    asm les bx,dword ptr p
    asm sub es:[bx+P_X],ax
    asm push word ptr p[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0x4
    asm push word ptr p[2]
    asm push word ptr p
    CALL(overlaps_part);
    asm add sp,0x4
    _AX |= _AX;
    asm jz L164e
    asm les bx,dword ptr p
    asm mov ax,word ptr local[6]
    asm add es:[bx+P_X],ax
    asm push word ptr p[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0x4
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x0
    asm jmp L1673
L164e:
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+46+bx]
    asm les bx,dword ptr p
    asm mov es:[bx+P_FRAME],ax
    CURRENT->flags2 ^= 0x10;
    asm jmp L1673
L1664:
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+46+bx]
    asm les bx,dword ptr p
    asm mov es:[bx+P_FRAME],ax
L1673:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm cwd
    asm mov es:[bx+P_FIXED_X_HI],dx
    asm mov es:[bx+P_FIXED_X],ax
    asm mov dx,es:[bx+P_FIXED_X_HI]
    asm mov ax,es:[bx+P_FIXED_X]
    asm mov cl,0x9
    CALL(shift_left_long);
    asm les bx,dword ptr p
    asm mov es:[bx+P_FIXED_X_HI],dx
    asm mov es:[bx+P_FIXED_X],ax
    asm jmp L196b
L16a0:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+46+bx]
    asm jl L16dc
    asm mov word ptr local[8],0x1
    asm mov bx,word ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+50+bx]
    asm jnz L16e1
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [part_frames+bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_FRAME],ax
    asm jmp L16e1
L16dc:
    asm mov word ptr local[8],0x0
L16e1:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS],0x1
    asm jnz L16ee
    asm jmp L196b
L16ee:
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [part_frames+4+bx]
    asm jl L170c
    asm mov bx,word ptr p
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+46+bx]
    asm jnl L170c
    asm jmp L196b
L170c:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L1721
    asm push 0x0
    asm push 0x0
    asm push 0x0
    asm push 0xfe70
    asm jmp L172a
L1721:
    asm push 0x0
    asm push 0x0
    asm push 0x190
    asm push 0x0
L172a:
    asm push 0x3000
    asm push word ptr p[2]
    asm push word ptr p
    CALL(find_neighbors);
    asm add sp,0xe
    asm les bx,dword ptr p
    asm jmp L1950
L1741:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_TYPE]
    asm cmp ax,0xf
    asm jnz L1750
    asm jmp L1845
L1750:
    asm cmp ax,0x2a
    asm jz L1760
    asm cmp ax,0x43
    asm jnz L175d
    asm jmp L1860
L175d:
    asm jmp L1874
L1760:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_X]
    asm les bx,dword ptr p
    asm sub ax,es:[bx+P_X]
    asm add ax,0x10
    asm mov word ptr local[18],ax
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_Y]
    asm les bx,dword ptr p
    asm sub ax,es:[bx+P_Y]
    asm mov word ptr local[16],ax
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L17a9
    _SI = _DI;
    _SI += _SI;
    asm mov ax,word ptr [behavior_state+50+si]
    asm dec ax
    asm cmp es:[bx+P_FRAME],ax
    asm jl L17a2
    asm mov word ptr local[14],0xffe2
    asm jmp L17c7
L17a2:
    asm mov word ptr local[14],0xfffc
    asm jmp L17c7
L17a9:
    asm mov word ptr local[14],0x22
    asm les bx,dword ptr p
    _SI = _DI;
    _SI += _SI;
    asm mov ax,word ptr [behavior_state+50+si]
    asm dec ax
    asm cmp es:[bx+P_FRAME],ax
    asm jl L17c7
    asm mov word ptr local[12],0x56
    asm jmp L17cc
L17c7:
    asm mov word ptr local[12],0x36
L17cc:
    asm mov ax,word ptr local[18]
    asm cmp ax,word ptr local[14]
    asm jng L182b
    asm cmp ax,word ptr local[12]
    asm jnl L182b
    asm cmp word ptr local[16],0xa
    asm jng L182b
    asm cmp word ptr local[16],0x28
    asm jnl L182b
    asm push 0x3
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(mark_part);
    asm add sp,0x6
    asm les bx,dword ptr local[0]
    asm or word ptr es:[bx+P_FLAGS2],0x2000
    _DI |= _DI;
    asm jnz L1874
    asm mov di,0x1
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm add ax,word ptr [part_frames+2]
    asm sub ax,word ptr [part_frames]
    asm mov es:[bx+P_FRAME],ax
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+52]
    asm jl L1874
    asm mov ax,word ptr [part_frames+2]
    asm mov es:[bx+P_FRAME],ax
    asm jmp L1874
L182b:
    asm cmp word ptr local[16],0xa
    asm jng L1874
    asm cmp word ptr local[8],0x0
    asm jz L183e
    asm mov word ptr local[4],0x190
    asm jmp L1879
L183e:
    asm mov word ptr local[4],0x154
    asm jmp L1879
L1845:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+44]
    asm jl L1859
    asm mov word ptr local[4],0x124
    asm jmp L1879
L1859:
    asm mov word ptr local[4],0x60
    asm jmp L1879
L1860:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+46]
    asm jnz L1874
    asm mov word ptr local[4],0xe0
    asm jmp L1879
L1874:
    asm mov word ptr local[4],0xffff
L1879:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_SEPARATION_X]
    asm cwd
    _AX ^= _DX;
    _AX -= _DX;
    asm cmp ax,word ptr local[4]
    asm jl L188e
    asm jmp L194d
L188e:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [part_frames+4+bx]
    asm jl L18a2
    asm jmp L194d
L18a2:
    asm mov bx,word ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L18b3
    asm mov word ptr local[6],0xffd4
    asm jmp L18b8
L18b3:
    asm mov word ptr local[6],0x2c
L18b8:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_SPAN_A],0x0
    asm mov ax,word ptr local[6]
    asm add es:[bx+P_X],ax
    asm push word ptr p[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0x4
    asm push word ptr p[2]
    asm push word ptr p
    CALL(overlaps_part);
    asm add sp,0x4
    _AX |= _AX;
    asm jz L1908
    asm les bx,dword ptr p
    asm mov ax,word ptr local[6]
    asm sub es:[bx+P_X],ax
    asm push word ptr p[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0x4
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x0
    asm jmp L1917
L1908:
    _BX = _DI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+46+bx]
    asm les bx,dword ptr p
    asm mov es:[bx+P_FRAME],ax
L1917:
    asm mov word ptr local[2],0x0
    asm mov word ptr local[0],0x0
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm cwd
    asm mov es:[bx+P_FIXED_X_HI],dx
    asm mov es:[bx+P_FIXED_X],ax
    asm mov dx,es:[bx+P_FIXED_X_HI]
    asm mov ax,es:[bx+P_FIXED_X]
    asm mov cl,0x9
    CALL(shift_left_long);
    asm les bx,dword ptr p
    asm mov es:[bx+P_FIXED_X_HI],dx
    asm mov es:[bx+P_FIXED_X],ax
    asm jmp L1960
L194d:
    asm les bx,dword ptr local[0]
L1950:
    asm mov dx,es:[bx+P_EFFECT_NEXT_HI]
    asm mov ax,es:[bx+P_EFFECT_NEXT]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
L1960:
    asm mov ax,word ptr local[0]
    asm or ax,word ptr local[2]
    asm jz L196b
    asm jmp L1741
L196b:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,es:[bx+P_PREV_FRAME]
    asm jz L1984
    asm push word ptr p[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0x4
L1984:;
}

/* 2354:1988 | Type 12 */
void flip_12(PartPtr p, int direction)
{
    if (direction)
        p->flags2 ^= 0x10;
    reset_12(p);
    finish_part(p);
    mark_part(p, 3);
    flag_part(p, 2);
}

/* 2354:19CD */
int bounds_type_12(PartPtr p)
{
    int side;
    if (p->frame < part_frames[1]) side = 0;
    else side = 1;
    return p->frame >= behavior_state[17 + side] && p->frame < behavior_state[23 + side];
}
