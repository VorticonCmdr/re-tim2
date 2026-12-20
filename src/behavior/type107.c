#include "behave.h"

/* 2354:A2DA | Type 107 */
void update_107(PartPtr p)
{
    if (p->state) {
        p->frame++;
        if (frame_end(part_anims[107], p->frame) == -1) {
            if (render_flags & 1) p->frame = 0;
            else p->frame -= 2;
        }
        finish_part(p);
    }
}
