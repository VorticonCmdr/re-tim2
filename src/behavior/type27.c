#include "behave.h"

Anchor anchors_27[] = {{27,32}, {24,32}, {40,32}, {43,32}};

void reset_20(PartPtr p);

/* 2354:3186 */
void set_anchor_27(PartPtr p)
{
    int frame = p->frame == 1;
    p->anchor[0] = p->flags2 & 0x10 ? anchors_27[frame+2] : anchors_27[frame];
}

/* 2354:31C1 | Type 27 */
void update_27(PartPtr p)
{
    PartPtr shot;

    if (p->state && p->span_b[0]) {
        if (p->frame != behavior_state[55]) {
            p->frame++;
            finish_part(p);
            set_anchor_27(p);
            if (p->frame == behavior_state[54]) {
                if ((shot = reuse_part(20)) != 0) {
                    asm push 0
                    asm push offset head_b
                    asm push word ptr shot[2]
                    asm push word ptr shot
                    CALL(insert_part);
                    asm add sp, 8
                    shot->flags |= 0x10;
                    if (p->flags2 & 0x10) {
                        shot->flags2 |= 0x10;
                        reset_20(shot);
                        shot->position.x = p->position.x - 26;
                        shot->prev_position.x = shot->old_position.x = shot->position.x + 24;
                        shot->velocity.x = -0x3000;
                    } else {
                        shot->position.x = p->position.x + 66;
                        shot->prev_position.x = shot->old_position.x = shot->position.x - 24;
                        shot->velocity.x = 0x3000;
                    }
                    shot->position.y = shot->prev_position.y = shot->old_position.y =
                        p->position.y + 13;
                    limit_velocity(shot);
                    shot->fixed_x = shot->position.x;
                    shot->fixed_x <<= 9;
                    shot->fixed_y = shot->position.y;
                    shot->fixed_y <<= 9;
                    finish_part(shot);
                }
            }
        } else {
            p->span_b[0]--;
            p->frame = 0;
            p->state = 0;
        }
    }
}

/* 2354:334B | Type 27 */
int create_27(PartPtr p)
{
    if (!behavior_state[54]) {
        behavior_state[54] = anim_start(part_anims[27], 5);
        behavior_state[55] = anim_start(part_anims[27], 4);
    }
    if (p) p->span_a[0] = 1;
    return 1;
}

/* 2354:338E | Type 27 */
void reset_27(PartPtr p)
{
    int side;
    p->span_b[0] = p->span_a[0];
    set_anchor_27(p);
    side = p->flags2 & 0x10 ? 1 : 0;
    p->storage = part_types[27]->shared_storage[side];
    vertex_angles(p);
}

/* 2354:33E3 | Type 27 */
void flip_27(PartPtr p, int direction)
{
    if (direction)
        p->flags2 ^= 0x10;
    reset_27(p);
    finish_part(p);
    mark_connections(p, 3);
    mark_part(p, 3);
    flag_part(p, 2);
}

/* 2354:3435 | Type 27 */
void pull_27(PartPtr p, PartPtr other, int slot, int direction, int distance, long force)
{
    asm mov dx,word ptr [bp+0x10]
    asm les bx,dword ptr [bp+0xa]
    asm mov si,es:[bx+P_ROPE]
    asm cmp dx,0x1
    asm jnz L344f
    asm inc word ptr [si+0x18]
    _AX ^= _AX;
    asm jmp L34bc
L344f:
    asm and dx,0x8018
    _AX = _DX;
    asm and ax,0x7fff
    _CX = _AX;
    asm les bx,dword ptr [bp+0xa]
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L3489
    asm cmp cx,0x8
    asm jz L349d
    asm cmp cx,0x10
    asm jnz L3478
    asm les bx,dword ptr [bp+0xa]
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L349d
L3478:
    asm cmp dx,0x10
    asm jnz L34ba
    asm les bx,dword ptr [bp+0xa]
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L34ba
    asm jmp L34b1
L3489:
    asm cmp cx,0x10
    asm jz L349d
    asm cmp cx,0x8
    asm jnz L34a2
    asm les bx,dword ptr [bp+0xa]
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz L34a2
L349d:
    asm mov ax,0x1
    asm jmp L34bc
L34a2:
    asm cmp dx,0x8
    asm jnz L34ba
    asm les bx,dword ptr [bp+0xa]
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L34ba
L34b1:
    asm les bx,dword ptr [bp+0xa]
    asm mov word ptr es:[bx+P_STATE],0x1
L34ba:
    _AX ^= _AX;
L34bc:;
}
