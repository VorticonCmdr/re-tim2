#include "behave.h"

/* 2354:60A3 | Type 47 */
void reset_47(PartPtr p)
{
    p->storage = part_types[p->type]->shared_storage[p->frame];
    vertex_angles(p);
}

/* 2354:60DB | Type 47 */
void flip_47(PartPtr p, int direction)
{
    if (direction == 15) {
        switch (p->frame) {
        case 0: p->frame = 2; break;
        case 1: p->frame = 0; break;
        case 2: p->frame = 3; break;
        case 3: p->frame = 1; break;
        }
    }
    p->saved_frame = p->frame;
    reset_47(p);
    mark_part(p, 3);
    flag_part(p, 2);
}
