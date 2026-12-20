/* 1562:3678. Two families of callbacks for parts with flag 0x2000. */
#include "field.h"

int uses_tile_joints(PartPtr);
int update_tile_joints(PartPtr);
int update_corners(PartPtr);
void draw_tile_joints(PartPtr);
void draw_corners(PartPtr);
void mark_selected_tiles(PartPtr);
void mark_selected_corners(PartPtr);
int tile_joints_hit(PartPtr, Region *);
int corners_hit(PartPtr, Region *);
void mark_tile_joints(PartPtr, int);
void mark_corners(PartPtr, int);

int update_joints(PartPtr p)
{
    if (!p) {
        for (p = head_a; p; p = p->next)
            if (p->flags3 & 0x2000)
                update_joints(p);
    } else {
        if (!(p->flags3 & 0x2000))
            return 0;
        if (uses_tile_joints(p))
            return update_tile_joints(p);
        if (p->type == 118)
            return update_corners(p);
    }
    return 0;
}

void draw_joints(PartPtr p)
{
    if (uses_tile_joints(p))
        draw_tile_joints(p);
    else if (p->type == 118)
        draw_corners(p);
}

void mark_selected_joints(PartPtr p)
{
    if (uses_tile_joints(p))
        mark_selected_tiles(p);
    else if (p->type == 118)
        mark_selected_corners(p);
}

int joints_hit_region(PartPtr p, Region *region)
{
    if (uses_tile_joints(p))
        return tile_joints_hit(p, region);
    if (p->type == 118)
        return corners_hit(p, region);
    return 0;
}

void mark_joints(PartPtr p, int delay)
{
    if (uses_tile_joints(p))
        mark_tile_joints(p, delay);
    else if (p->type == 118)
        mark_corners(p, delay);
}
