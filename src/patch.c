/* 3C60:2403. FF means the device needs no patch bank. For other IDs
   substitute the three decimal digits in SSM:000: before initialization. */
#include "driver.h"
#pragma warn -rvl

int load_patch(int bank, int *patch, int chunk)
{
    char *tag;

    _SI = (unsigned)patch;
    _DI = 1;
    if (*(int *)_SI != 255) {
        tag = patch_tag;
        patch_tag[4] = *(int *)_SI / 100 + '0';
        patch_tag[5] = *(int *)_SI / 10 % 10 + '0';
        asm mov ax,[si]
        asm cwd
        asm idiv bx
        asm add dl,'0'
        asm mov patch_tag+6,dl
        if (patch_data) free_sound(patch_data, DRIVER_MEM);
        if ((patch_data = load_driver_chunk(bank, tag, chunk)) == 0) _DI ^= _DI;
    }
    if (_DI && music_init(skip_sound_header(patch_data)) == -1) _DI ^= _DI;
    if (patch_data) {
        free_sound(patch_data, DRIVER_MEM);
        patch_data = 0;
    }
    _AX = _DI;
}
