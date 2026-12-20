/* 1562:3678. Two families of callbacks for parts with flag 0x2000. */
#include "field.h"

int is_group_part(PartPtr);
int part_3809(PartPtr);
int part_4157(PartPtr);
void part_3aea(PartPtr);
void part_453a(PartPtr);
void part_3c89(PartPtr);
void part_46f7(PartPtr);
int part_3dde(PartPtr, Region *);
int part_481b(PartPtr, Region *);
void part_3f3b(PartPtr, int);
void part_494d(PartPtr, int);

int part_3678(PartPtr p)
{
    if (!p) {
        for (p = head_a; p; p = p->next)
            if (p->flags3 & 0x2000)
                part_3678(p);
    } else {
        if (!(p->flags3 & 0x2000))
            return 0;
        if (is_group_part(p))
            return part_3809(p);
        if (p->type == 118)
            return part_4157(p);
    }
    return 0;
}

void part_3703(PartPtr p)
{
    if (is_group_part(p))
        part_3aea(p);
    else if (p->type == 118)
        part_453a(p);
}

void part_3740(PartPtr p)
{
    if (is_group_part(p))
        part_3c89(p);
    else if (p->type == 118)
        part_46f7(p);
}

int part_377d(PartPtr p, Region *arg)
{
    if (is_group_part(p))
        return part_3dde(p, arg);
    if (p->type == 118)
        return part_481b(p, arg);
    return 0;
}

void part_37c5(PartPtr p, int arg)
{
    if (is_group_part(p))
        part_3f3b(p, arg);
    else if (p->type == 118)
        part_494d(p, arg);
}
