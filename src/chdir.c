/* 3A7F:000E. A bare drive specifier keeps that drive's current directory. */
#include "files.h"

int chdir(const char *);
int setdisk(int);

int change_directory(const char far *path)
{
    char buf[PATH_SIZE];
    register int drive;

    if (!path)
        return 0;
    far_copy(buf, path);
    if ((buf[1] != ':' || buf[2]) && chdir(buf))
        return 0;
    if (buf[1] == ':') {
        drive = buf[0];
        if (drive >= 'a')
            drive -= 'a' - 'A';
        if (!setdisk(drive - 'A'))
            return 0;
    }
    return 1;
}
