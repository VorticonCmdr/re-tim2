/* 3A7F:0522. DOS drive numbers are one-based, MSCDEX uses zero-based. */
#include "files.h"

int drive_type(int drive)
{
    register int type = 0;

    if (drive == 1 || drive == 2) {
        /* Skip a floppy mapped to the other logical drive. */
        asm mov ax, 440eh
        asm mov bx, drive
        asm int 21h
        asm jc done
        asm mov bx, drive
        asm xor bx, 3
        asm cmp al, bl
        asm je done
    }
    /* Fixed (1) or removable (2), overridden by remote (4) or CD-ROM (8). */
    asm mov ax, 4408h
    asm mov bx, drive
    asm int 21h
    asm jc remote
    if (_AX)
        type = 1;
    else
        type = 2;
remote:
    asm mov ax, 4409h
    asm mov bx, drive
    asm int 21h
    asm jc cdrom
    asm test dh, 10h
    asm jz cdrom
    type = 4;
cdrom:
    asm mov ax, 150bh
    asm mov bx, 0
    asm mov cx, drive
    asm dec cx
    asm int 2fh
    if (_AX && _BX == 0xadad)
        type = 8;
done:
    return type;
}
