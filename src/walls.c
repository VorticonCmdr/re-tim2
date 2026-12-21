/* Overlay 82. Shared wall outlines and orientation. */
#include "behave.h"

int init_wall(PartPtr p)
{
    if (!p) {
        SHARE_VERTICES(99, 2);
        SHARE_VERTICES(100, 2);
        SHARE_VERTICES(101, 2);
        SHARE_VERTICES(102, 2);
        SHARE_VERTICES(126, 2);
    } else p->saved_frame = p->frame = 1;
    return 1;
}

void wall_vertices(PartPtr p)
{
    int frame = ((p->flags2 & 16) ? 4 : 0) + p->frame;
    p->storage = part_types[p->type]->shared_storage[frame];
    vertex_angles(p);
}

void resize_wall(PartPtr p)
{
    p->size = p->default_size;
    p->saved_frame = p->frame = p->size.x / 16 - 1;
    wall_vertices(p);
}

void flip_wall(PartPtr p, int direction)
{
    if (direction) p->flags2 ^= 16;
    wall_vertices(p);
    mark_part(p, 3);
    flag_part(p, 2);
}
