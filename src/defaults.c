/* 1A31:4E54. Default callbacks for the part type table. */
#include "sim.h"

void vertex_angles(PartPtr);

int default_collide(PartPtr p)
{
    (void)p;
    return 1;
}

void default_update(PartPtr p)
{
    (void)p;
}

void default_reset(PartPtr p)
{
    if (part_types[p->type]->shared_storage) {
        p->storage = *part_types[p->type]->shared_storage;
        vertex_angles(p);
    }
}

void default_flip(PartPtr p, int direction)
{
    switch (direction) {
    case 1:
        p->flags2 ^= 0x10;
        break;
    case 2:
        p->flags2 ^= 0x20;
        break;
    case 15:
        if (p->flags2 & 0x10) {
            if (p->flags2 & 0x20) p->flags2 ^= 0x10;
            else p->flags2 ^= 0x20;
        } else {
            if (p->flags2 & 0x20) p->flags2 ^= 0x20;
            else p->flags2 ^= 0x10;
        }
    }
    part_types[p->type]->reset(p);
    finish_part(p);
    mark_connections(p, 3);
    mark_part(p, 3);
    flag_part(p, 2);
}

void default_resize(PartPtr p)
{
    (void)p;
}

void default_pull(PartPtr p, PartPtr other, int slot, int direction, int mass, long force)
{
    (void)p;
    (void)other;
    (void)slot;
    (void)direction;
    (void)mass;
    (void)force;
    _AX = 0;
}
