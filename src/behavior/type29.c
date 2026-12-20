#include "behave.h"

Anchor anchors_29[4] = {{21,63}, {20,77}};

/* 2354:34BF | Type 29 */
void reset_29(PartPtr p)
{
    if (!behavior_state[56])
        behavior_state[56] = anim_start(part_anims[29], 3);
    if (p->frame > 0 && p->frame < behavior_state[56])
        p->anchor[0] = anchors_29[1];
    else
        p->anchor[0] = anchors_29[0];
    p->storage = part_types[29]->shared_storage[0];
    vertex_angles(p);
}

/* 2354:351E | Type 29 */
void update_29(PartPtr p)
{
    if (p->state) {
        p->frame++;
        if (frame_end(part_anims[29], p->frame) == -1)
            p->frame = behavior_state[56];
        reset_29(p);
        finish_part(p);
    }
}

/* 2354:3568 | Type 29 */
void pull_29(PartPtr p, PartPtr other, int slot, int direction, int distance, long force)
{
    asm mov dx,word ptr [bp+0x10]
    asm les bx,dword ptr [bp+0xa]
    asm mov si,es:[bx+P_ROPE]
    asm cmp dx,0x1
    asm jnz L3582
    asm inc word ptr [si+0x18]
    _AX ^= _AX;
    asm jmp L35bd
L3582:
    asm and dx,0x8006
    _AX = _DX;
    asm and ax,0x7fff
    _CX = _AX;
    asm cmp cx,0x2
    asm jz L35a1
    asm cmp cx,0x4
    asm jnz L35a6
    asm les bx,dword ptr [bp+0xa]
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz L35a6
L35a1:
    asm mov ax,0x1
    asm jmp L35bd
L35a6:
    asm cmp dx,0x4
    asm jnz L35bb
    asm les bx,dword ptr [bp+0xa]
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L35bb
    asm mov word ptr es:[bx+P_STATE],0x1
L35bb:
    _AX ^= _AX;
L35bd:;
}
