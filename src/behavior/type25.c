#include "behave.h"

/* 2354:2E6B | Type 25 */
int collide_25(PartPtr p)
{
    PartPtr other = p->neighbor;
    int edge = p->edge;
    if (other->flags2 & 0x10) {
        if ((edge = part_types[25]->vertex_count - edge - 2) < 0)
            edge += part_types[25]->vertex_count;
    }
    if (!edge) other->state = 1;
    return 1;
}

/* 2354:2EBA | Type 25 */
void reset_25(PartPtr p)
{
    int side = (p->flags2 & 0x10) ? 1 : 0;
    p->storage = part_types[25]->shared_storage[side];
    vertex_angles(p);
}

/* 2354:2EF7 | Type 25 */
void update_25(PartPtr p)
{
    if (p->state && p->frame != 2) {
        p->frame++;
        finish_part(p);
    }
}

/* 2354:2F1D | Type 25 */
void flip_25(PartPtr p, int direction)
{
    if (direction)
        p->flags2 ^= 0x10;
    reset_25(p);
    mark_connections(p, 3);
    mark_part(p, 3);
    flag_part(p, 2);
}
