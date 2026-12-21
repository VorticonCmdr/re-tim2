/* Overlay 82. Rope ownership and attachment points. */
#include "behave.h"
#include "gameheap.h"

int init_rope(PartPtr p)
{
    if (p) {
        p->ropes[0] = game_calloc(1, sizeof(Rope));
        if (!p->ropes[0]) return 0;
        p->ropes[0]->owner = p;
    }
    return 1;
}

int init_two_anchors(PartPtr p)
{
    if (p) {
        p->anchor[0].x = 0;
        p->anchor[0].y = 8;
        p->anchor[1].x = 15;
        p->anchor[1].y = 8;
        return init_rope(p);
    }
    return 1;
}

int init_anchor(PartPtr p)
{
    if (p) {
        p->anchor[0].x = 0;
        p->anchor[0].y = 0;
    }
    return 1;
}
