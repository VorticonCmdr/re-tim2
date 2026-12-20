/* 36A0:1A43. Add two entries in a circular table of 56 words. */
extern unsigned far random_a, far random_b, far random_table[56];
long time(long *);

unsigned random_word(void)
{
    unsigned value;
    value = random_table[random_b] += random_table[random_a];
    if (++random_b == 56) random_b = 0;
    if (++random_a == 56) random_a = 0;
    return value;
}

void advance_random(unsigned count)
{
    register unsigned i;
    for (i = count ? count : (unsigned)time(0); i; i--) random_word();
}
