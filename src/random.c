/* 36A0:1A43. Add two entries in a circular table of 56 words. */
#include "estate.h"
long time(long *);

unsigned random_word(void)
{
    unsigned value;
    value = random_table[random_b] += random_table[random_a];
    if (++random_b == RANDOM_WORDS) random_b = 0;
    if (++random_a == RANDOM_WORDS) random_a = 0;
    return value;
}

void advance_random(unsigned count)
{
    register unsigned i;
    for (i = count ? count : (unsigned)time(0); i; i--) random_word();
}
