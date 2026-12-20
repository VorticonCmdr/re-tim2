#include "behave.h"

/* 2354:85C2 | Type 73 */
int collide_73(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jnz L8623
    asm les bx,dword ptr p
    asm mov cx,es:[bx+P_EDGE]
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L860c
    asm mov bx,word ptr [part_types+146]
    asm mov ax,[bx+0x22]
    _AX -= _CX;
    asm add ax,0xfffe
    _CX = _AX;
    _AX |= _AX;
    asm jnl L860c
    asm add cx,[bx+0x22]
L860c:
    _CX |= _CX;
    asm jnz L8623
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_MASS],0x64
    asm jng L8623
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0x1
L8623:
    asm mov ax,0x1
    return _AX;
}

/* 2354:8628 | Type 73 */
void reset_73(PartPtr p)
{
    asm cmp word ptr [behavior_state+276],0x0
    asm jnz L8644
    asm push 0x4
    asm push word ptr [part_anims+146]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+276],ax
L8644:
    asm les bx,dword ptr p
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L8653
    asm mov ax,0x2
    asm jmp L8655
L8653:
    _AX ^= _AX;
L8655:
    _SI = _AX;
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jz L8662
    asm inc si
L8662:
    _AX = _SI;
    _AX += _AX;
    asm mov bx,word ptr [part_types+146]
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

/* 2354:8688 | Type 73 */
void flip_73(PartPtr p, int direction)
{
    if (direction)
        p->flags2 ^= 0x10;
    reset_73(p);
    finish_part(p);
    mark_part(p, 3);
    flag_part(p, 2);
}

/* 2354:86CD | Type 73 */
void update_73(PartPtr p)
{
    PartPtr q;
    p->flags2 |= 0x40;
    if (p->state && p->frame != behavior_state[138]) {
        p->frame++;
        if (p->frame == 2) {
            find_neighbors(p, 0x1000, 0, 0, 0, 48);
            for (q = p->effect_next; q; q = q->effect_next) {
                q->velocity.y += 0x800;
                limit_velocity(q);
                if (q->type == 54)
                    q->span_a[0] = 1;
            }
            reset_73(p);
        }
        finish_part(p);
    }
}
