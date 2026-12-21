/* Overlay 82. Activate parts near a heat source. */
#include "behave.h"

void find_contacts(PartPtr, int, int, int, int);
void activate_74(PartPtr);

void activate_nearby(PartPtr p, register int left, int right, int top, int bottom)
{
    register int side;
    PartPtr q;
    find_contacts(p, left, right, top, bottom);
    for (q = p->effect_next; q; q = q->effect_next)
        if (!q->state) q->state = 1;

    find_in_box(p, IDLE, left, right, top, bottom);
    for (q = p->effect_next; q; q = q->effect_next) {
        switch (q->type) {
        case 4: case 62:
            q->state = 1;
            break;
        case 12:
            if (q->frame < part_frames[1]) side = 0;
            else side = 1;
            if (q->frame < part_frames[2 + side]) {
                q->frame = part_frames[2 + side];
                q->span_a[0] = 0;
                finish_part(q);
            }
            break;
        case 74: activate_74(q); break;
        case 109: q->state = 2; break;
        }
    }
}
