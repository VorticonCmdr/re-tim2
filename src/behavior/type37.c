#include "behave.h"

Edge edges_37[] = {{32,17,57,17}, {-2,17,23,17}, {49,15,57,15}, {-2,15,6,15}};
int delay_37 = 120;

void helper_4a91(PartPtr p, int arg1);

/* 2354:46BF | Type 37, 77 */
int collide_37(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jz L46f9
    asm cmp word ptr es:[bx+P_TYPE],0x25
    asm jz L46ec
    asm jmp L4782
L46ec:
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+150]
    asm jc L46f9
    asm jmp L4782
L46f9:
    asm les bx,dword ptr p
    asm mov cx,es:[bx+P_EDGE]
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L4733
    asm mov bx,es:[bx+P_TYPE]
    _BX += _BX;
    asm mov bx,word ptr [part_types+bx]
    asm mov ax,[bx+0x22]
    _AX -= _CX;
    asm add ax,0xfffe
    _CX = _AX;
    _AX |= _AX;
    asm jnl L4733
    asm mov bx,word ptr local[0]
    asm mov bx,es:[bx+P_TYPE]
    _BX += _BX;
    asm mov bx,word ptr [part_types+bx]
    asm add cx,[bx+0x22]
L4733:
    _CX |= _CX;
    asm jz L4746
    asm cmp cx,0x1
    asm jz L4746
    asm cmp cx,0x5
    asm jz L4746
    asm cmp cx,0x6
    asm jnz L4751
L4746:
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0x1
    asm jmp L4782
L4751:
    asm cmp cx,0x3
    asm jnz L4782
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_TYPE],0x4
    asm jz L4767
    asm cmp word ptr es:[bx+P_TYPE],0x6d
    asm jnz L4772
L4767:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x1
    asm jmp L4782
L4772:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_TYPE],0x4f
    asm jnz L4782
    asm mov word ptr es:[bx+P_STATE],0x2
L4782:
    asm mov ax,0x1
    return _AX;
}

/* 2354:4787 | Type 37, 77 */
void reset_37(PartPtr p)
{
    asm cmp word ptr [behavior_state+148],0x0
    asm jz L4795
    asm jmp L481d
L4795:
    asm push 0x8
    asm push word ptr [part_anims+74]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+154],ax
    asm push 0xb
    asm push word ptr [part_anims+74]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+150],ax
    asm push 0x3
    asm push word ptr [part_anims+74]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+148],ax
    asm push 0x4
    asm push word ptr [part_anims+74]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+152],ax
    asm push 0x9
    asm push word ptr [part_anims+74]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+156],ax
    asm push 0x5
    asm push word ptr [part_anims+154]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+158],ax
    asm push 0x6
    asm push word ptr [part_anims+154]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+160],ax
    asm push 0x3
    asm push word ptr [part_anims+154]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+162],ax
L481d:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L482c
    asm mov ax,0x2
    asm jmp L482e
L482c:
    _AX ^= _AX;
L482e:
    _SI = _AX;
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_TYPE],0x25
    asm jnz L4846
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+150]
    asm jna L4851
    asm jmp L4850
L4846:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jz L4851
L4850:
    asm inc si
L4851:
    asm les bx,dword ptr p
    asm mov bx,es:[bx+P_TYPE]
    _BX += _BX;
    asm mov bx,word ptr [part_types+bx]
    asm mov bx,[bx+0x46]
    _AX = _SI;
    _AX += _AX;
    _BX += _AX;
    asm mov ax,[bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_STORAGE],ax
    asm push word ptr p[2]
    asm push bx
    CALL(vertex_angles);
    asm add sp,0x4
}

/* 2354:4880 | Type 37, 77 */
void update_37(PartPtr p)
{
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L4891
    asm jmp L4974
L4891:
    asm cmp word ptr es:[bx+P_TYPE],0x4d
    asm jnz L48a2
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+160]
    asm jc L48b9
L48a2:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_TYPE],0x25
    asm jz L48af
    asm jmp L4930
L48af:
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+148]
    asm jnc L4930
L48b9:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_TYPE],0x4d
    asm jnz L48e8
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L48cf
    asm push offset edges_37+24
    asm jmp L48d2
L48cf:
    asm push offset edges_37+16
L48d2:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(helper_4a91);
    asm add sp,0x6
    asm les bx,dword ptr p
    asm mov ax,word ptr [behavior_state+160]
    asm jmp L490e
L48e8:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L48f7
    asm push offset edges_37+8
    asm jmp L48fa
L48f7:
    asm push offset edges_37
L48fa:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(helper_4a91);
    asm add sp,0x6
    asm les bx,dword ptr p
    asm mov ax,word ptr [behavior_state+148]
L490e:
    asm mov es:[bx+P_FRAME],ax
    asm push word ptr p[2]
    asm push word ptr p
    CALL(reset_37);
    asm add sp,0x4
L491f:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x4
    asm jmp L49c7
L4930:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_TYPE],0x25
    asm jnz L493f
    asm mov ax,word ptr [behavior_state+152]
    asm jmp L4942
L493f:
    asm mov ax,word ptr [behavior_state+162]
L4942:
    _SI = _AX;
    asm les bx,dword ptr p
    asm cmp es:[bx+P_FRAME],si
    asm jz L49c7
    asm inc word ptr es:[bx+P_FRAME]
    asm push word ptr es:[bx+P_FRAME]
    asm mov bx,es:[bx+P_TYPE]
    _BX += _BX;
    asm push word ptr [part_anims+bx]
    CALL(frame_end);
    asm add sp,0x4
    _AX |= _AX;
    asm jz L491f
    asm les bx,dword ptr p
    asm mov es:[bx+P_FRAME],si
    asm jmp L491f
L4974:
    asm test byte ptr [render_flags],0x1
    asm jz L49c7
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_TYPE],0x25
    asm jnz L49c7
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jz L49a2
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+150]
    asm jnz L49c7
    asm mov word ptr es:[bx+P_FRAME],0x0
    asm jmp L49c7
L49a2:
    asm dec word ptr [delay_37]
    asm cmp word ptr [delay_37],0x0
    asm jg L49c7
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    CALL(random_word);
    asm mov bx,0xc8
    _DX ^= _DX;
    asm div bx
    asm add dx,0x28
    asm mov word ptr [delay_37],dx
L49c7:;
}

/* 2354:49CA | Type 37, 77 */
void flip_37(PartPtr p, int direction)
{
    if (direction)
        p->flags2 ^= 0x10;
    reset_37(p);
    mark_part(p, 3);
    flag_part(p, 2);
}

/* 2354:4A04 | Type 37 */
void draw_37(PartPtr p, int pass)
{
    int local[1];
    asm mov si,word ptr [bp+0xa]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm mov word ptr local[0],ax
    _SI |= _SI;
    asm jnz L4a30
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+150]
    asm jnc L4a3f
    asm mov ax,word ptr [behavior_state+150]
    asm mov es:[bx+P_FRAME],ax
L4a30:
    asm push si
    asm push word ptr p[2]
    asm push word ptr p
    CALL(draw_sprite);
    asm add sp,0x6
L4a3f:
    asm les bx,dword ptr p
    asm mov ax,word ptr local[0]
    asm mov es:[bx+P_FRAME],ax
}

/* 2354:4A4C | Type 77 */
void draw_77(PartPtr p, int pass)
{
    int local[1];
    asm mov si,word ptr [bp+0xa]
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm mov word ptr local[0],ax
    _SI |= _SI;
    asm jnz L4a75
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jnz L4a84
    asm mov ax,word ptr [behavior_state+158]
    asm mov es:[bx+P_FRAME],ax
L4a75:
    asm push si
    asm push word ptr p[2]
    asm push word ptr p
    CALL(draw_sprite);
    asm add sp,0x6
L4a84:
    asm les bx,dword ptr p
    asm mov ax,word ptr local[0]
    asm mov es:[bx+P_FRAME],ax
}

/* 2354:4A91 */
void helper_4a91(PartPtr p, int arg1)
{
    int local[26];
    asm mov dx,word ptr [head_a+2]
    asm mov ax,word ptr [head_a]
    asm jmp L4f86
L4aa3:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_TYPE],0x4d
    asm jnz L4ab7
    asm les bx,dword ptr local[30]
    asm cmp word ptr es:[bx+P_TYPE],0x4c
    asm jz L4ac4
L4ab7:
    asm les bx,dword ptr local[30]
    asm cmp word ptr es:[bx+P_TYPE],0xa
    asm jz L4ac4
    asm jmp L4f74
L4ac4:
    asm les bx,dword ptr local[30]
    asm mov ax,es:[bx+P_ROPE]
    asm mov word ptr local[0],ax
    asm mov bx,word ptr local[0]
    asm mov dx,[bx+0x6]
    asm mov ax,[bx+0x4]
    asm mov word ptr local[8],dx
    asm mov word ptr local[6],ax
    asm mov word ptr local[28],dx
    asm mov word ptr local[26],ax
    asm mov dx,[bx+0xa]
    asm mov ax,[bx+0x8]
    asm mov word ptr local[4],dx
    asm mov word ptr local[2],ax
    asm mov al,[bx+0x14]
    asm mov ah,0x0
    asm mov word ptr local[50],ax
    asm mov word ptr local[48],0x0
    asm shl ax,0x2
    asm les bx,dword ptr local[26]
    _BX += _AX;
    asm jmp L4f53
L4b07:
    asm mov dx,word ptr local[28]
    asm mov ax,word ptr local[26]
    asm cmp dx,word ptr local[8]
    asm jnz L4b17
    asm cmp ax,word ptr local[6]
    asm jz L4b1c
L4b17:
    asm mov word ptr local[50],0x1
L4b1c:
    asm les bx,dword ptr local[26]
    asm mov ax,es:[bx+P_DRAW_X]
    asm mov dx,word ptr local[50]
    _DX += _DX;
    _BX += _DX;
    asm push ax
    asm mov al,es:[bx+P_ANCHOR]
    asm cbw
    asm pop dx
    _DX += _AX;
    asm les bx,dword ptr p
    asm sub dx,es:[bx+P_X]
    asm mov word ptr local[34],dx
    asm les bx,dword ptr local[26]
    asm mov ax,es:[bx+P_DRAW_Y]
    asm mov dx,word ptr local[50]
    _DX += _DX;
    _BX += _DX;
    asm push ax
    asm mov al,es:[bx+P_ANCHOR_Y]
    asm cbw
    asm pop dx
    _DX += _AX;
    asm les bx,dword ptr p
    asm sub dx,es:[bx+P_Y]
    asm mov word ptr local[36],dx
    asm mov dx,word ptr local[24]
    asm mov ax,word ptr local[22]
    asm cmp dx,word ptr local[4]
    asm jnz L4b79
    asm cmp ax,word ptr local[2]
    asm jnz L4b79
    asm mov bx,word ptr local[0]
    asm mov al,[bx+0x15]
    asm mov ah,0x0
    asm mov word ptr local[48],ax
L4b79:
    asm les bx,dword ptr local[22]
    asm mov ax,es:[bx+P_DRAW_X]
    asm mov dx,word ptr local[48]
    _DX += _DX;
    _BX += _DX;
    asm push ax
    asm mov al,es:[bx+P_ANCHOR]
    asm cbw
    asm pop dx
    _DX += _AX;
    asm les bx,dword ptr p
    asm sub dx,es:[bx+P_X]
    asm mov word ptr local[38],dx
    asm les bx,dword ptr local[22]
    asm mov ax,es:[bx+P_DRAW_Y]
    asm mov dx,word ptr local[48]
    _DX += _DX;
    _BX += _DX;
    asm push ax
    asm mov al,es:[bx+P_ANCHOR_Y]
    asm cbw
    asm pop dx
    _DX += _AX;
    asm les bx,dword ptr p
    asm sub dx,es:[bx+P_Y]
    asm mov word ptr local[40],dx
    asm lea ax,local[42]
    asm push ax
    asm lea ax,local[34]
    asm push ax
    asm push word ptr [bp+0xa]
    CALL(intersect_edges);
    asm add sp,0x6
    _AX |= _AX;
    asm jnz L4bd5
    asm jmp L4f22
L4bd5:
    asm mov ax,word ptr [action]
    asm mov word ptr local[46],ax
    asm mov word ptr [action],0x1000
    asm push 0x3
    asm mov bx,word ptr local[0]
    asm push word ptr [bx+0x2]
    asm push word ptr [bx]
    CALL(mark_rope);
    asm add sp,0x6
    asm mov ax,word ptr local[46]
    asm mov word ptr [action],ax
    asm push 0x31
    CALL(reuse_part);
    asm add sp,0x2
    asm mov word ptr local[20],dx
    asm mov word ptr local[18],ax
    _AX |= _DX;
    asm jnz L4c10
    asm jmp L4f97
L4c10:
    asm push 0x31
    CALL(reuse_part);
    asm add sp,0x2
    asm mov word ptr local[16],dx
    asm mov word ptr local[14],ax
    _AX |= _DX;
    asm jnz L4c27
    asm jmp L4f97
L4c27:
    asm les bx,dword ptr local[30]
    asm push word ptr es:[bx+P_TYPE]
    CALL(create_part);
    asm add sp,0x2
    asm mov word ptr local[12],dx
    asm mov word ptr local[10],ax
    _AX |= _DX;
    asm jnz L4c43
    asm jmp L4f97
L4c43:
    asm push 0x0
    asm push offset head_b
    asm push word ptr local[20]
    asm push word ptr local[18]
    CALL(insert_part);
    asm les bx,dword ptr local[18]
    CURRENT->flags |= 0x10;
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,word ptr local[42]
    asm les bx,dword ptr local[18]
    asm mov es:[bx+P_X],ax
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    asm add ax,word ptr local[44]
    asm les bx,dword ptr local[18]
    asm mov es:[bx+P_Y],ax
    asm push 0x0
    asm push offset head_b
    asm push word ptr local[16]
    asm push word ptr local[14]
    CALL(insert_part);
    asm les bx,dword ptr local[14]
    CURRENT->flags |= 0x10;
    asm les bx,dword ptr local[18]
    asm mov dx,es:[bx+P_Y]
    asm mov ax,es:[bx+P_X]
    asm les bx,dword ptr local[14]
    asm mov es:[bx+P_Y],dx
    asm mov es:[bx+P_X],ax
    asm push 0x0
    asm push offset head_a
    asm push word ptr local[12]
    asm push word ptr local[10]
    CALL(insert_part);
    asm add sp,0x18
    asm les bx,dword ptr local[10]
    CURRENT->flags |= 0x10;
    asm mov di,es:[bx+P_ROPE]
    asm mov dx,word ptr local[16]
    asm mov ax,word ptr local[14]
    asm mov [di+0x6],dx
    asm mov [di+0x4],ax
    asm mov dx,word ptr local[4]
    asm mov ax,word ptr local[2]
    asm mov [di+0xa],dx
    asm mov [di+0x8],ax
    asm mov byte ptr [di+0x14],0x0
    asm mov bx,word ptr local[0]
    asm mov al,[bx+0x15]
    asm mov [di+0x15],al
    asm les bx,dword ptr local[14]
    asm mov dx,word ptr local[24]
    asm mov ax,word ptr local[22]
    asm mov es:[bx+P_LINK_HI],dx
    asm mov es:[bx+P_LINK],ax
    asm mov es:[bx+P_ROPE],di
    asm les bx,dword ptr local[22]
    asm cmp word ptr es:[bx+P_TYPE],0x7
    asm jnz L4d22
    asm mov es:[bx+P_ROPE2],di
    asm mov dx,word ptr local[16]
    asm mov ax,word ptr local[14]
    asm mov es:[bx+P_LINK2_HI],dx
    asm mov es:[bx+P_LINK2],ax
    asm jmp L4d49
L4d22:
    asm mov ax,word ptr local[48]
    _AX += _AX;
    asm les bx,dword ptr local[22]
    _BX += _AX;
    asm mov es:[bx+P_ROPE],di
    asm mov ax,word ptr local[48]
    asm shl ax,0x2
    asm mov bx,word ptr local[22]
    _BX += _AX;
    asm mov dx,word ptr local[16]
    asm mov ax,word ptr local[14]
    asm mov es:[bx+P_LINK_HI],dx
    asm mov es:[bx+P_LINK],ax
L4d49:
    asm mov al,[di+0x15]
    asm mov ah,0x0
    _AX += _AX;
    asm les bx,dword ptr local[2]
    _BX += _AX;
    asm mov es:[bx+P_ROPE],di
    asm mov bx,word ptr local[0]
    asm mov dx,word ptr local[20]
    asm mov ax,word ptr local[18]
    asm mov [bx+0xa],dx
    asm mov [bx+0x8],ax
    asm mov byte ptr [bx+0x15],0x0
    asm les bx,dword ptr local[18]
    asm mov dx,word ptr local[28]
    asm mov ax,word ptr local[26]
    asm mov es:[bx+P_LINK_HI],dx
    asm mov es:[bx+P_LINK],ax
    asm mov ax,word ptr local[0]
    asm mov es:[bx+P_ROPE],ax
    asm les bx,dword ptr local[26]
    asm cmp word ptr es:[bx+P_TYPE],0x7
    asm jz L4d99
    asm mov ax,word ptr local[50]
    asm shl ax,0x2
    asm les bx,dword ptr local[26]
    _BX += _AX;
L4d99:
    asm mov dx,word ptr local[20]
    asm mov ax,word ptr local[18]
    asm mov es:[bx+P_LINK_HI],dx
    asm mov es:[bx+P_LINK],ax
    asm les bx,dword ptr local[18]
    asm mov ax,es:[bx+P_X]
    asm mov es:[bx+P_PREV_X],ax
    asm mov es:[bx+P_OLD_X],ax
    asm mov ax,es:[bx+P_X]
    asm cwd
    asm mov es:[bx+P_FIXED_X_HI],dx
    asm mov es:[bx+P_FIXED_X],ax
    asm mov dx,es:[bx+P_FIXED_X_HI]
    asm mov ax,es:[bx+P_FIXED_X]
    asm mov cl,0x9
    CALL(shift_left_long);
    asm les bx,dword ptr local[18]
    asm mov es:[bx+P_FIXED_X_HI],dx
    asm mov es:[bx+P_FIXED_X],ax
    asm mov ax,es:[bx+P_Y]
    asm mov es:[bx+P_PREV_Y],ax
    asm mov es:[bx+P_OLD_Y],ax
    asm mov ax,es:[bx+P_Y]
    asm cwd
    asm mov es:[bx+P_FIXED_Y_HI],dx
    asm mov es:[bx+P_FIXED_Y],ax
    asm mov dx,es:[bx+P_FIXED_Y_HI]
    asm mov ax,es:[bx+P_FIXED_Y]
    asm mov cl,0x9
    CALL(shift_left_long);
    asm les bx,dword ptr local[18]
    asm mov es:[bx+P_FIXED_Y_HI],dx
    asm mov es:[bx+P_FIXED_Y],ax
    asm push word ptr local[20]
    asm push bx
    CALL(finish_part);
    asm les bx,dword ptr local[14]
    asm mov ax,es:[bx+P_X]
    asm mov es:[bx+P_PREV_X],ax
    asm mov es:[bx+P_OLD_X],ax
    asm mov ax,es:[bx+P_X]
    asm cwd
    asm mov es:[bx+P_FIXED_X_HI],dx
    asm mov es:[bx+P_FIXED_X],ax
    asm mov dx,es:[bx+P_FIXED_X_HI]
    asm mov ax,es:[bx+P_FIXED_X]
    asm mov cl,0x9
    CALL(shift_left_long);
    asm les bx,dword ptr local[14]
    asm mov es:[bx+P_FIXED_X_HI],dx
    asm mov es:[bx+P_FIXED_X],ax
    asm mov ax,es:[bx+P_Y]
    asm mov es:[bx+P_PREV_Y],ax
    asm mov es:[bx+P_OLD_Y],ax
    asm mov ax,es:[bx+P_Y]
    asm cwd
    asm mov es:[bx+P_FIXED_Y_HI],dx
    asm mov es:[bx+P_FIXED_Y],ax
    asm mov dx,es:[bx+P_FIXED_Y_HI]
    asm mov ax,es:[bx+P_FIXED_Y]
    asm mov cl,0x9
    CALL(shift_left_long);
    asm les bx,dword ptr local[14]
    asm mov es:[bx+P_FIXED_Y_HI],dx
    asm mov es:[bx+P_FIXED_Y],ax
    asm push word ptr local[16]
    asm push bx
    CALL(finish_part);
    asm mov word ptr [action],0x1000
    asm push word ptr local[0]
    CALL(update_rope);
    asm add sp,0xa
    _SI ^= _SI;
    asm jmp L4ecb
L4ea0:
    _BX = _SI;
    asm shl bx,0x2
    asm add bx,word ptr local[0]
    asm mov dx,[bx+0x20]
    asm mov ax,[bx+0x1e]
    _BX = _SI;
    asm shl bx,0x2
    asm add bx,word ptr local[0]
    asm mov [bx+0x28],dx
    asm mov [bx+0x26],ax
    _BX = _SI;
    asm shl bx,0x2
    asm add bx,word ptr local[0]
    asm mov [bx+0x30],dx
    asm mov [bx+0x2e],ax
    asm inc si
L4ecb:
    asm cmp si,0x2
    asm jl L4ea0
    asm push di
    CALL(update_rope);
    asm add sp,0x2
    _SI ^= _SI;
    asm jmp L4eff
L4edd:
    _BX = _SI;
    asm shl bx,0x2
    asm mov dx,[bx+di+0x20]
    asm mov ax,[bx+di+0x1e]
    _BX = _SI;
    asm shl bx,0x2
    asm mov [bx+di+0x28],dx
    asm mov [bx+di+0x26],ax
    _BX = _SI;
    asm shl bx,0x2
    asm mov [bx+di+0x30],dx
    asm mov [bx+di+0x2e],ax
    asm inc si
L4eff:
    asm cmp si,0x2
    asm jl L4edd
    asm mov ax,word ptr local[46]
    asm mov word ptr [action],ax
    _AX ^= _AX;
    _DX ^= _DX;
    asm mov word ptr local[32],ax
    asm mov word ptr local[30],dx
    asm mov word ptr local[24],ax
    asm mov word ptr local[22],dx
    asm mov word ptr local[28],ax
    asm mov word ptr local[26],dx
    asm jmp L4f61
L4f22:
    asm mov dx,word ptr local[24]
    asm mov ax,word ptr local[22]
    asm cmp dx,word ptr local[4]
    asm jnz L4f44
    asm cmp ax,word ptr local[2]
    asm jnz L4f44
    _AX ^= _AX;
    _DX ^= _DX;
    asm mov word ptr local[24],ax
    asm mov word ptr local[22],dx
    asm mov word ptr local[28],ax
    asm mov word ptr local[26],dx
    asm jmp L4f61
L4f44:
    asm mov dx,word ptr local[24]
    asm mov ax,word ptr local[22]
    asm mov word ptr local[28],dx
    asm mov word ptr local[26],ax
    asm les bx,dword ptr local[22]
L4f53:
    asm mov dx,es:[bx+P_LINK_HI]
    asm mov ax,es:[bx+P_LINK]
    asm mov word ptr local[24],dx
    asm mov word ptr local[22],ax
L4f61:
    asm mov ax,word ptr local[26]
    asm or ax,word ptr local[28]
    asm jz L4f74
    asm mov ax,word ptr local[22]
    asm or ax,word ptr local[24]
    asm jz L4f74
    asm jmp L4b07
L4f74:
    asm mov ax,word ptr local[30]
    asm or ax,word ptr local[32]
    asm jz L4f8c
    asm les bx,dword ptr local[30]
    asm mov dx,es:[bx+P_NEXT_HI]
    asm mov ax,es:[bx]
L4f86:
    asm mov word ptr local[32],dx
    asm mov word ptr local[30],ax
L4f8c:
    asm mov ax,word ptr local[30]
    asm or ax,word ptr local[32]
    asm jz L4f97
    asm jmp L4aa3
L4f97:;
}
