#include "behave.h"

void activate_15(PartPtr p);

/* 2354:1D25 | Type 15 */
void reset_15(PartPtr p)
{
    asm cmp word ptr [part_frames+44],0x0
    asm jnz L1d63
    _DI ^= _DI;
L1d33:
    asm inc di
    asm jz L1d47
    asm push di
    asm push word ptr [part_anims+30]
    CALL(frame_end);
    asm add sp,0x4
    _AX |= _AX;
    asm jz L1d33
L1d47:
    asm mov word ptr [part_frames+44],di
L1d4b:
    asm inc di
    asm jz L1d5f
    asm push di
    asm push word ptr [part_anims+30]
    CALL(frame_end);
    asm add sp,0x4
    _AX |= _AX;
    asm jz L1d4b
L1d5f:
    asm mov word ptr [behavior_state+60],di
L1d63:
    asm les bx,dword ptr p
    asm mov si,word ptr [part_types+30]
    asm mov si,[si+0x46]
    asm mov ax,[si]
    asm mov es:[bx+P_STORAGE],ax
    asm push word ptr p[2]
    asm push bx
    CALL(vertex_angles);
    asm add sp,0x4
}

/* 2354:1D84 | Type 15 */
int collide_15(PartPtr p)
{
    PartPtr other = p->neighbor;
    if (other->frame >= part_frames[22])
        return 1;
    activate_15(other);
    return 0;
}

/* 2354:1DC1 | Type 15 */
void update_15(PartPtr p)
{
    if (p->frame < part_frames[22]) {
        if (render_flags & 1) {
            if (++p->frame == part_frames[22]) p->frame = 0;
        }
    } else if (p->frame != behavior_state[30]) {
        if (p->span_b[0]) p->frame++;
        p->span_b[0] = 1;
    }
    if (p->frame != p->prev_frame)
        finish_part(p);
}

/* 2354:1E2C */
void activate_15(PartPtr p)
{
    if (p->frame < part_frames[22]) {
        p->frame = part_frames[22];
        p->storage = 0;
        finish_part(p);
    }
}
