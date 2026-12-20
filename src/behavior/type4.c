#include "behave.h"

int orientation_4 = 0;
Anchor anchors_4[] = {{16,45}, {21,46}, {22,46}, {17,35}};

/* 2354:085B | Type 4 */
void reset_4(PartPtr p)
{
    if (!behavior_state[1]) {
        behavior_state[0] = 0;
        behavior_state[1] = anim_start(part_anims[4], 2);
        behavior_state[2] = anim_start(part_anims[4], 4);
        behavior_state[3] = anim_start(part_anims[4], 5);
    }
    if (p->frame == behavior_state[0]) orientation_4 = 0;
    else if (p->frame == behavior_state[1]) orientation_4 = 1;
    else if (p->frame == behavior_state[2]) orientation_4 = 2;
    else orientation_4 = 3;
    p->anchor[0].x = anchors_4[orientation_4].x;
    p->anchor[0].y = anchors_4[orientation_4].y;
    p->storage = part_types[p->type]->shared_storage[orientation_4];
    vertex_angles(p);
}

/* 2354:0931 | Type 4 */
int collide_4(PartPtr p)
{
    PartPtr other = p->neighbor;
    if (p->type == 20)
        other->state = 1;
    return 1;
}

/* 2354:095F | Type 4 */
void update_4(PartPtr p)
{
    int local[5];
    _SI = _SI;  /* Preserve the original SI save and restore. */
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L0974
    asm jmp L0b37
L0974:
    CURRENT->flags2 |= 0x40;
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,es:[bx+P_SAVED_FRAME]
    asm jnz L098a
    asm inc word ptr es:[bx+P_FRAME]
    asm jmp L09c3
L098a:
    asm les bx,dword ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm push word ptr es:[bx+P_FRAME]
    asm push word ptr [part_anims+8]
    CALL(frame_end);
    asm add sp,0x4
    _AX |= _AX;
    asm jz L09c3
    asm les bx,dword ptr p
    asm dec word ptr es:[bx+P_FRAME]
    asm push 0x3
    asm push word ptr p[2]
    asm push bx
    CALL(mark_part);
    asm add sp,0x6
    asm les bx,dword ptr p
    asm or word ptr es:[bx+P_FLAGS2],0x2000
L09c3:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2_HI],0x20
    asm jz L09d0
    asm jmp L0b37
L09d0:
    asm cmp word ptr es:[bx+P_STATE],0x1
    asm jz L09da
    asm jmp L0b29
L09da:
    asm mov ax,es:[bx+P_ROPE]
    _DI = _AX;
    _AX |= _AX;
    asm jnz L09e7
    asm jmp L0b29
L09e7:
    asm push 0x31
    CALL(reuse_part);
    asm add sp,0x2
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    _AX |= _DX;
    asm jnz L09fe
    asm jmp L0b29
L09fe:
    asm push 0x0
    asm push offset head_b
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(insert_part);
    asm add sp,0x8
    asm les bx,dword ptr local[0]
    CURRENT->flags |= 0x10;
    asm mov es:[bx+P_ROPE],di
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_LINK_HI]
    asm mov ax,es:[bx+P_LINK]
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_LINK_HI],dx
    asm mov es:[bx+P_LINK],ax
    asm mov dx,es:[bx+P_LINK_HI]
    asm mov ax,es:[bx+P_LINK]
    asm mov word ptr local[6],dx
    asm mov word ptr local[4],ax
    asm push dx
    asm push ax
    asm push word ptr p[2]
    asm push word ptr p
    CALL(link_slot);
    asm add sp,0x8
    asm mov word ptr local[8],ax
    asm cmp ax,0xffff
    asm jz L0a6f
    asm shl ax,0x2
    asm les bx,dword ptr local[4]
    _BX += _AX;
    asm mov dx,word ptr local[2]
    asm mov ax,word ptr local[0]
    asm mov es:[bx+P_LINK_HI],dx
    asm mov es:[bx+P_LINK],ax
L0a6f:
    asm mov dx,[di+0x6]
    asm mov ax,[di+0x4]
    asm cmp dx,word ptr p[2]
    asm jnz L0a9a
    asm cmp ax,word ptr p
    asm jnz L0a9a
    asm mov dx,word ptr local[2]
    asm mov ax,word ptr local[0]
    asm mov [di+0x6],dx
    asm mov [di+0x4],ax
    asm les bx,dword ptr local[0]
    asm mov ax,[di+0x1e]
    asm mov es:[bx+P_X],ax
    asm mov ax,[di+0x20]
    asm jmp L0ab3
L0a9a:
    asm mov dx,word ptr local[2]
    asm mov ax,word ptr local[0]
    asm mov [di+0xa],dx
    asm mov [di+0x8],ax
    asm les bx,dword ptr local[0]
    asm mov ax,[di+0x22]
    asm mov es:[bx+P_X],ax
    asm mov ax,[di+0x24]
L0ab3:
    asm mov es:[bx+P_Y],ax
    asm les bx,dword ptr local[0]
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
    asm add sp,0x4
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_ROPE],0x0
    asm mov word ptr es:[bx+P_LINK_HI],0x0
    asm mov word ptr es:[bx+P_LINK],0x0
L0b29:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x4
L0b37:;
}

/* 2354:0B3B | Type 4 */
void pull_4(PartPtr p, PartPtr other, int slot, int direction, int distance, long force)
{
    asm les bx,dword ptr [bp+0xa]
    asm mov si,es:[bx+P_ROPE]
    asm cmp word ptr [bp+0x10],0x1
    asm jnz L0b53
    asm inc word ptr [si+0x18]
    _AX ^= _AX;
    asm jmp L0ba4
L0b53:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_TYPE],0x3
    asm jz L0b65
    asm cmp word ptr es:[bx+P_TYPE],0x8b
    asm jnz L0b7e
L0b65:
    asm les bx,dword ptr [bp+0xa]
    asm mov dx,es:[bx+P_FORCE_HI]
    asm mov ax,es:[bx+P_FORCE]
    asm cmp dx,word ptr [bp+0x16]
    asm jl L0ba2
    asm jg L0b9d
    asm cmp ax,word ptr [bp+0x14]
    asm jna L0ba2
    asm jmp L0b9d
L0b7e:
    asm les bx,dword ptr [bp+0xa]
    asm mov dx,es:[bx+P_FORCE_HI]
    asm mov ax,es:[bx+P_FORCE]
    asm add ax,es:[bx+P_FORCE]
    asm adc dx,es:[bx+P_FORCE_HI]
    asm cmp dx,word ptr [bp+0x16]
    asm jl L0ba2
    asm jg L0b9d
    asm cmp ax,word ptr [bp+0x14]
    asm jna L0ba2
L0b9d:
    asm mov ax,0x1
    asm jmp L0ba4
L0ba2:
    _AX ^= _AX;
L0ba4:;
}
