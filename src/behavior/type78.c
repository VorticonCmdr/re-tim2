#include "behave.h"

/* 2354:8CA9 | Type 78 */
int collide_78(PartPtr p)
{
    PartPtr other;
    if (p->edge == 0 || p->edge == 3) {
        other = p->neighbor;
        other->state = 1;
    }
    return 1;
}

/* 2354:8CE3 | Type 78 */
void reset_78(PartPtr p)
{
    int local[1];
    asm cmp word ptr [part_frames+52],0x0
    asm jnz L8d12
    asm push 0x7
    asm push word ptr [part_anims+156]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [part_frames+52],ax
    asm push -0x1
    asm push word ptr [part_anims+156]
    CALL(anim_start);
    asm add sp,0x4
    asm mov word ptr [behavior_state+282],ax
L8d12:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jnz L8d20
    _AX ^= _AX;
    asm jmp L8d23
L8d20:
    asm mov ax,0x1
L8d23:
    asm mov word ptr local[0],ax
    _AX += _AX;
    asm mov bx,word ptr [part_types+156]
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

/* 2354:8D49 | Type 78 */
void update_78(PartPtr p)
{
    if (p->state) {
        p->flags2 |= 0x40;
        if (!p->frame) {
            p->frame++;
            reset_78(p);
            p->frame--;
        }
        if (p->frame >= part_frames[26] && !(render_flags & 1)) {
            if (p->frame == 28)
                p->frame = 30;
            else
                p->frame = 28;
        } else {
            p->frame++;
            if (p->frame == behavior_state[141])
                p->frame = part_frames[26];
        }
        if (p->frame >= part_frames[26])
            activate_nearby(p, 16, 30, -12, 19);
        finish_part(p);
    }
}
