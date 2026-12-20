/* 1562:4106. Part types using the 16-pixel junction frames. */
#include "parts.h"

int uses_tile_joints(PartPtr p)
{
    switch (p->type) {
    case 1: case 46: case 48: case 56: case 60:
    case 82: case 83: case 84: case 85: case 125:
        return 1;
    }
    return 0;
}
