#include "behave.h"

unsigned angles_53[] = {0x4000, 0xc000, 0, 0x8000};

int orientation_53(PartPtr p);

/* 2354:66DF | Type 53 */
int collide_53(PartPtr p)
{
    int local[4];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov ax,es:[bx+P_EDGE]
    asm mov word ptr local[4],ax
    asm cmp word ptr es:[bx+P_TYPE],0x4
    asm jz L6716
    asm cmp word ptr es:[bx+P_TYPE],0x4f
    asm jz L6716
    asm cmp word ptr es:[bx+P_TYPE],0x6d
    asm jnz L676a
L6716:
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(orientation_53);
    asm add sp,0x4
    asm mov word ptr local[6],ax
    asm les bx,dword ptr p
    asm mov si,es:[bx+P_IMPACT_ANGLE]
    asm mov bx,word ptr local[6]
    _BX += _BX;
    asm mov ax,word ptr [angles_53+bx]
    _AX += _SI;
    _SI = _AX;
    asm test si,0x8000
    asm jnz L676a
    asm cmp word ptr local[4],0x2
    asm jnz L676a
    asm mov bx,word ptr p
    asm test byte ptr es:[bx+P_FLAGS2_HI],0x10
    asm jz L676a
    asm cmp word ptr es:[bx+P_TYPE],0x4f
    asm jnz L6761
    asm mov word ptr es:[bx+P_STATE],0x2
    asm jmp L676a
L6761:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x1
L676a:
    asm mov ax,0x1
    return _AX;
}

/* 2354:6770 | Type 53 */
void reset_53(PartPtr p)
{
    int local[1];
    asm cmp word ptr [behavior_state+194],0x0
    asm jnz L67c1
    asm push 0x6
    asm push word ptr [part_anims+106]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+192],ax
    asm push 0x8
    asm push word ptr [part_anims+106]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+194],ax
    asm push 0xb
    asm push word ptr [part_anims+106]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+196],ax
    asm push 0xd
    asm push word ptr [part_anims+106]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+198],ax
L67c1:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(orientation_53);
    asm add sp,0x4
    asm mov word ptr local[0],ax
    _AX += _AX;
    asm mov bx,word ptr [part_types+106]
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

/* 2354:67F5 | Type 53 */
void flip_53(PartPtr p, int direction)
{
    int side;

    if (direction == 15) {
        side = orientation_53(p);
        switch (side) {
        case 0: p->frame = behavior_state[99]; break;
        case 1: p->frame = behavior_state[98]; break;
        case 2: p->frame = behavior_state[96]; break;
        case 3: p->frame = behavior_state[97]; break;
        }
    }
    p->saved_frame = p->frame;
    reset_53(p);
    mark_part(p, 3);
    flag_part(p, 2);
}

/* 2354:687E */
int orientation_53(PartPtr p)
{
    int side;
    if (p->frame < behavior_state[97]) side = 0;
    else if (p->frame < behavior_state[98]) side = 1;
    else if (p->frame < behavior_state[99]) side = 2;
    else side = 3;
    return side;
}
