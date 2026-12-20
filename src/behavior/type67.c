#include "behave.h"

/* 2354:7E02 | Type 67 */
void reset_67(PartPtr p)
{
    if (!part_frames[23]) {
        behavior_state[130] = anim_start(part_anims[67], 2);
        part_frames[23] = anim_start(part_anims[67], -1) - 1;
    }
    p->storage = part_types[67]->shared_storage[0];
    vertex_angles(p);
}

/* 2354:7E50 | Type 67 */
void update_67(PartPtr p)
{
    if ((p->state || (unsigned)p->frame >= (unsigned)behavior_state[130]) &&
        p->frame != part_frames[23]) {
        p->frame++;
        finish_part(p);
    }
}
