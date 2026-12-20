#include "behave.h"

/* 2354:B119 | Type 120 */
void reset_120(PartPtr p)
{
    p->frame &= 4;
    if (p->connection.paths.sockets[0]) p->frame |= 1;
    if (p->connection.paths.sockets[1]) p->frame |= 2;
}

/* 2354:B147 | Type 120 */
void update_120(PartPtr p)
{
    PartPtr other;
    int i;
    p->flags2 |= 0x40;
    for (i = 4; i < 6; i++)
        if ((other = p->connection.links[i]) != 0)
            other->state = 1;
}
