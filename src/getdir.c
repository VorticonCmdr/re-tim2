/* 3A7F:0454. Drive zero selects the current drive. */
#include "files.h"

char *_getdcwd(int, char *, int);

int get_directory(int drive, char far *path)
{
    char buf[PATH_SIZE];

    if (!path || !_getdcwd(drive, buf, sizeof(buf)))
        return 0;
    far_copy(path, buf);
    return 1;
}
