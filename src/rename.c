/* 3A7F:04CB. Both names must fit in the near path buffers. */
#include "files.h"

int rename(const char *, const char *);

int rename_file(const char far *old_name, const char far *new_name)
{
    char from[PATH_SIZE], to[PATH_SIZE];

    if (!old_name || !new_name)
        return 0;
    far_copy(from, old_name);
    far_copy(to, new_name);
    return !rename(from, to);
}
