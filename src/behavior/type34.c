#include "behave.h"

/* 2354:4057 | Type 34 */
void reset_34(PartPtr p)
{
    p->storage = part_types[34]->shared_storage[0];
    vertex_angles(p);
}

/* 2354:407B | Type 34 */
void update_34(PartPtr p)
{
    if (p->state) {
        p->frame++;
        if (frame_end(part_anims[34], p->frame) == -1)
            p->frame = 1;
    } else
        p->frame = 0;
}
