/* 3A7F:0493. Convert the far path to a near runtime argument. */
#include "files.h"

int remove(const char *);

int remove_file(const char far *name)
{
    char buf[PATH_SIZE];

    if (!name)
        return 0;
    far_copy(buf, name);
    return !remove(buf);
}
