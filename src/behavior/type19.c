#include "behave.h"

Anchor anchors_19[] = {{1,5}, {52,5}};

void detonate_19(PartPtr p);

/* 2354:24B0 | Type 19 */
int collide_19(PartPtr p)
{
    PartPtr other = p->neighbor;
    if (p->type == 20)
        detonate_19(other);
    return 1;
}

/* 2354:24DF | Type 19 */
void reset_19(PartPtr p)
{
    int side = p->flags2 & 0x10 ? 1 : 0;
    p->storage = part_types[19]->shared_storage[side];
    p->contact = anchors_19[side];
    vertex_angles(p);
}

/* 2354:252A | Type 19 */
void update_19(PartPtr p)
{
    if (!p->state && p->span_b[0] > 20)
        p->state = 1;
    if (p->state) {
        if (frame_end(part_anims[19], p->frame) == -1)
            detonate_19(p);
        else {
            p->frame++;
            finish_part(p);
        }
    }
}

/* 2354:2589 | Type 19 */
void flip_19(PartPtr p, int direction)
{
    if (direction)
        p->flags2 ^= 0x10;
    reset_19(p);
    mark_part(p, 3);
    flag_part(p, 2);
}

/* 2354:25C3 */
void detonate_19(PartPtr p)
{
    PartPtr blast;
    if ((blast = reuse_part(41)) != 0) {
        insert_part(blast, &head_a, 0);
        blast->flags |= 0x10;
        blast->position.x = p->position.x - 15;
        blast->position.y = p->position.y - 19;
        blast->fixed_x = blast->position.x;
        blast->fixed_x <<= 9;
        blast->fixed_y = blast->position.y;
        blast->fixed_y <<= 9;
        finish_part(blast);
    }
    mark_part(p, 3);
    p->flags2 |= 0x2000;
    p->frame = anim_start(part_anims[19], -1) - 1;
}
