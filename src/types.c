/* 1562:4106. Part types sharing the first set of interaction handlers. */
#include "parts.h"

int is_group_part(PartPtr p)
{
    switch (p->type) {
    case 1: case 46: case 48: case 56: case 60:
    case 82: case 83: case 84: case 85: case 125:
        return 1;
    }
    return 0;
}
