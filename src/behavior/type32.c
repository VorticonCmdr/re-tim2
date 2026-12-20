#include "behave.h"

/* 2354:3E28 | Type 32 */
void reset_32(PartPtr p)
{
    if (!p->frame)
        p->storage = part_types[p->type]->shared_storage[0];
    else
        p->storage = 0;
    vertex_angles(p);
}

/* 2354:3E68 | Type 32 */
int collide_32(PartPtr p)
{
    p->neighbor->state = 1;
    return 1;
}

/* 2354:3E7E | Type 32 */
void update_32(PartPtr p)
{
    if (p->state) {
        p->frame++;
        if (frame_end(part_anims[32], p->frame) == -1)
            p->frame = 1;
        p->span_a[0]--;
        if (p->span_a[0] <= 0) {
            p->span_a[0] = random_word() % 200 + 20;
            p->velocity.x = (random_word() & 1023) - 512;
            p->velocity.y = (random_word() & 1023) - 512;
        }
        reset_32(p);
    }
}
