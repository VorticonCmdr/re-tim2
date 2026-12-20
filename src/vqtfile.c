/* 3AD7:0AFE. Full-screen VQT pictures and sequential frame streams. */
#include "vqt.h"

void compare_huge(void);
int read_legacy_screen(int);
void *malloc(unsigned);
void free(void *);

/* Return the screen status in AX without a jump to the next instruction. */
#pragma warn -rvl
int read_screen(int source)
{
    int opened;
    unsigned char huge * volatile buffer;
    volatile long size;
    BankPosition saved;
    register int file, status;

    file = source;
    buffer = 0;
    opened = 0;
    status = 0;
    if (!is_bank(file)) {
        opened = 1;
        if ((file = open_bank((char *)file)) == 0) goto failed;
    }
    save_bank(&saved, file);
    if (find_chunk(file, "SCR:VQT:", 0) != -1L) {
        size = bank_size(file);
        buffer = alloc_pixels(size, 0, 0);
        _AX |= _DX;
        asm jz failed
        read_pixels(buffer, size, file);
        vqt_stream = open_vqt(buffer);
        _AX |= _AX;
        asm jz failed
        screen_tree(0, 0, 320, 200);
        close_vqt();
        /* Keep the two unreachable exits from the nested error paths. */
        asm jmp short done
        asm jmp short failed
        asm jmp short done
    }
    restore_bank(&saved);
    status = read_legacy_screen(file);
    goto done;
failed:
    status = -1;
done:
    if (opened) close_bank(file);
    _CX = 0;
    _BX = 0;
    asm mov dx,word ptr buffer+2
    asm mov ax,word ptr buffer
    compare_huge();
    asm je released
    free_pixels(buffer);
released:
    _AX = status;
}

/* Stage reads through a near buffer. Advance the huge pointer at
   64K boundaries while copying individual blocks with a far pointer. */
#define RESET_OUT \
    asm mov ax,word ptr dest+2; asm mov dx,word ptr dest; \
    asm mov word ptr target+2,ax; asm mov word ptr target,dx

void near read_pixels(unsigned char huge *dest, long left, int file)
{
    unsigned char far *target;
    unsigned char *buf;
    int blocks, remaining;
    unsigned char local[256];
    register int size;

    size = 16384;
    while (size && (buf = malloc(size)) == 0) {
        if (size > 2048) size >>= 1;
        else size -= 256;
    }
    if (!size) {
        buf = local;
        size = sizeof(local);
    }
    _AX = 0;
    asm or ax,word ptr left+2
    asm jz small_read
    blocks = 65536L / size;
    goto copy_start;
small_read:
    blocks = 0;
copy_start:
    remaining = blocks;
    RESET_OUT;
    while (left) {
        /* AX still holds the length saved to DI before the read. */
        _DI = size > left ? (int)left : size;
        _DI = resource_read(buf, 1, _AX, file);
        _DI |= _DI;
        asm jz finished
        copy_pixels(target, buf, _DI);
        target += _DI;
        left -= (int)_DI;
        if (blocks && (_AX = --remaining) == 0) {
            dest += 65536L;
            remaining = blocks;
            RESET_OUT;
        }
    }
finished:
    if (buf && buf != local) free(buf);
}
