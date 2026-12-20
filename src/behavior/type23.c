#include "behave.h"

int delay_23 = 120;

/* 2354:2B5E | Type 23 */
void reset_23(PartPtr p)
{
    p->anchor[0].x = 14;
    if (p->flags2 & 0x20) p->anchor[0].y = 8;
    else p->anchor[0].y = 7;
}

/* 2354:2B81 | Type 23 */
void update_23(PartPtr p)
{
    if (render_flags & 1) {
        if (!p->frame) {
            delay_23--;
            if (delay_23 >= 0) return;
            delay_23 = random_word() % 100 + 20;
            p->frame = 1;
        } else {
            p->frame++;
            if (frame_end(part_anims[23], p->frame) == -1)
                p->frame = 0;
        }
        finish_part(p);
    }
}

/* 2354:2BF3 | Type 23 */
void flip_23(PartPtr p, int direction)
{
    if (direction)
        p->flags2 ^= 0x20;
    reset_23(p);
    mark_connections(p, 3);
    mark_part(p, 3);
    flag_part(p, 2);
}
