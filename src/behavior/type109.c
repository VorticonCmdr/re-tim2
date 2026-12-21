#include "behave.h"

void helper_a80c(PartPtr p);

/* 2354:A528 | Type 109 */
void reset_109(PartPtr p)
{
    int local[1];
    asm cmp word ptr [behavior_state+342],0x0
    asm jnz La59b
    asm push 0x3
    asm push word ptr [part_anims+218]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+342],ax
    asm push 0x4
    asm push word ptr [part_anims+218]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+344],ax
    asm push 0x2
    asm push word ptr [part_anims+218]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+346],ax
    asm push 0x5
    asm push word ptr [part_anims+218]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [part_frames+54],ax
    asm push 0x6
    asm push word ptr [part_anims+218]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+348],ax
    asm push -0x1
    asm push word ptr [part_anims+218]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+350],ax
La59b:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz La5aa
    asm mov ax,0x1
    asm jmp La5ac
La5aa:
    _AX ^= _AX;
La5ac:
    asm mov word ptr local[0],ax
    _AX += _AX;
    asm mov bx,word ptr [part_types+218]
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

/* 2354:A5D2 | Type 109 */
void update_109(PartPtr p)
{
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+346]
    asm jl La5e5
    asm jmp La716
La5e5:
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz La5ef
    asm jmp La698
La5ef:
    asm cmp ax,word ptr [behavior_state+342]
    asm jnl La63c
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+342]
    asm jnz La609
    asm mov word ptr es:[bx+P_FRAME],0x0
La609:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz La626
    asm cmp word ptr es:[bx+P_VX],0x200
    asm jl La61e
    asm jmp La79f
La61e:
    asm add word ptr es:[bx+P_VX],0x40
    asm jmp La79f
La626:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_VX],0xfe00
    asm jg La634
    asm jmp La79f
La634:
    asm sub word ptr es:[bx+P_VX],0x40
    asm jmp La79f
La63c:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz La64f
    asm cmp word ptr es:[bx+P_VX],0x0
    asm jng La662
    asm jmp La659
La64f:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_VX],0x0
    asm jnl La662
La659:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_VX],0x0
La662:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+344]
    asm jz La67c
    asm cmp ax,word ptr [behavior_state+346]
    asm jz La67c
    asm jmp La79f
La67c:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_FRAME],0x0
    CURRENT->flags2 ^= 0x10;
    asm push word ptr p[2]
    asm push bx
    CALL(reset_109);
    asm add sp,0x4
    asm jmp La79f
La698:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x1
    asm jnz La6b3
    asm mov ax,word ptr [behavior_state+346]
    asm mov es:[bx+P_FRAME],ax
    asm mov word ptr es:[bx+P_STORAGE],0x0
    asm jmp La79f
La6b3:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x2
    asm jnz La6d6
    asm push word ptr p[2]
    asm push bx
    CALL(helper_a80c);
    asm add sp,0x4
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STORAGE],0x0
    asm jmp La79f
La6d6:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x3
    asm jnz La6f0
    asm mov ax,word ptr [behavior_state+344]
    asm mov es:[bx+P_FRAME],ax
    asm cmp word ptr es:[bx+P_VX],0x0
    asm jng La70a
    asm jmp La701
La6f0:
    asm les bx,dword ptr p
    asm mov ax,word ptr [behavior_state+342]
    asm mov es:[bx+P_FRAME],ax
    asm cmp word ptr es:[bx+P_VX],0x0
    asm jnl La70a
La701:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_VX],0x0
La70a:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x0
    asm jmp La79f
La716:
    asm les bx,dword ptr p
    asm add word ptr es:[bx+P_VY],0x200
    asm cmp word ptr es:[bx+P_VY],0x1000
    asm jng La72d
    asm mov word ptr es:[bx+P_VY],0x1000
La72d:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+54]
    asm jnz La744
    asm dec word ptr es:[bx+P_FRAME]
    asm jmp La758
La744:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+350]
    asm jnz La758
    asm mov ax,word ptr [behavior_state+348]
    asm mov es:[bx+P_FRAME],ax
La758:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+348]
    asm jl La77d
    asm push word ptr es:[bx+P_HEIGHT]
    asm push 0x0
    asm push word ptr es:[bx+P_WIDTH]
    asm push 0x0
    asm push word ptr p[2]
    asm push bx
    CALL(activate_nearby);
    asm add sp,0xc
La77d:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_Y],0x190
    asm jng La79f
    asm push 0x3
    asm push word ptr p[2]
    asm push bx
    CALL(mark_part);
    asm add sp,0x6
    asm les bx,dword ptr p
    asm or word ptr es:[bx+P_FLAGS2],0x2000
La79f:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,es:[bx+P_PREV_FRAME]
    asm jz La7b8
    asm push word ptr p[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0x4
La7b8:;
}

/* 2354:A7BA | Type 109 */
int collide_109(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_TYPE],0x6d
    asm jnz La7e4
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz La7d9
    asm mov word ptr es:[bx+P_STATE],0x3
    asm jmp La807
La7d9:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x4
    asm jmp La807
La7e4:
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm cmp word ptr es:[bx+P_TYPE],0x14
    asm jnz La807
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0x2
La807:
    asm mov ax,0x1
    return _AX;
}

/* 2354:A80C */
void helper_a80c(PartPtr p)
{
    int local[2];
    asm push 0x29
    CALL(create_part);
    asm add sp,0x2
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    _AX |= _DX;
    asm jnz La829
    asm jmp La8bd
La829:
    asm push 0x0
    asm push offset head_a
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(insert_part);
    asm les bx,dword ptr local[0]
    CURRENT->flags |= 0x10;
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    asm add ax,0xfff6
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_X],ax
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    asm add ax,0xfff4
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_Y],ax
    asm mov ax,es:[bx+P_X]
    asm cwd
    asm mov es:[bx+P_FIXED_X_HI],dx
    asm mov es:[bx+P_FIXED_X],ax
    asm mov dx,es:[bx+P_FIXED_X_HI]
    asm mov ax,es:[bx+P_FIXED_X]
    asm mov cl,0x9
    CALL(shift_left_long);
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_FIXED_X_HI],dx
    asm mov es:[bx+P_FIXED_X],ax
    asm mov ax,es:[bx+P_Y]
    asm cwd
    asm mov es:[bx+P_FIXED_Y_HI],dx
    asm mov es:[bx+P_FIXED_Y],ax
    asm mov dx,es:[bx+P_FIXED_Y_HI]
    asm mov ax,es:[bx+P_FIXED_Y]
    asm mov cl,0x9
    CALL(shift_left_long);
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_FIXED_Y_HI],dx
    asm mov es:[bx+P_FIXED_Y],ax
    asm push word ptr local[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0xc
La8bd:
    asm les bx,dword ptr p
    asm mov ax,word ptr [part_frames+54]
    asm mov es:[bx+P_FRAME],ax
}

/* 2354:A8C9 */
void helper_a8c9(PartPtr p, int arg1)
{
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+344]
    asm jz La8df
    asm cmp ax,word ptr [behavior_state+342]
    asm jnz La8ea
La8df:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_PREV_FRAME]
    asm mov es:[bx+P_FRAME],ax
La8ea:
    asm mov ax,word ptr [bp+0xa]
    _AX |= _AX;
    asm jz La8f8
    asm cmp ax,0x1
    asm jz La902
    asm jmp La90a
La8f8:
    asm les bx,dword ptr p
    CURRENT->flags2 |= 0x10;
    asm jmp La90a
La902:
    asm les bx,dword ptr p
    CURRENT->flags2 &= ~0x10;
La90a:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(reset_109);
    asm add sp,0x4
}
