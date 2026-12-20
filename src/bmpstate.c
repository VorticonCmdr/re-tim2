/* 4340:0000. Bank zero is unused. The cache begins on the next
   paragraph after the 50 EMS handles, at 4340:0070. */
#define DEFINE_BITMAP_STATE
#include "bitmap.h"

int bitmap_banks[BANK_COUNT] = {0};
char bitmap_bank_padding[12] = {0};
BitmapSlot bitmap_cache[CACHE_COUNT] = {{0}};
