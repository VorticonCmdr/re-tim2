/* 3C60:27AC. Accept an open bank or a near pointer to its name. */
#include "driver.h"
#pragma warn -rvl

Block load_driver_chunk(int bank, char *tag, int chunk)
{
    int opened;
    Block data;

    _DI = bank;
    opened = 0;
    data = 0;
    if (!is_bank(_DI)) {
        opened = 1;
        _SI = open_bank((char *)_DI);
    } else {
        _SI = _DI;
    }
    if (_SI && find_chunk(_SI, tag, chunk) != -1L)
        data = read_sound_block(_SI, bank_size(_SI), 0, DRIVER_MEM);
    if (opened) close_bank(_SI);
    RETURN_PAIR(data);
}
