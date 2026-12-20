#include "behave.h"

/* 2354:7CB4 | Type 65 */
int collide_65(PartPtr p)
{
    PartPtr other = p->neighbor;
    other->state = 1;
    other->span_b[0] = 4;
    return 1;
}

/* 2354:7CE2 | Type 65 */
void update_65(PartPtr p)
{
    if (p->state) {
        p->frame++;
        if (frame_end(part_anims[65], p->frame) == -1) {
            p->frame = 0;
            p->span_b[0]--;
            if (!p->span_b[0]) p->state = 0;
        }
        finish_part(p);
    }
}
