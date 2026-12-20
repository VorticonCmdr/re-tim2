/* Small compiler probes inferred from instruction sequences in TIM2.EXE. */
extern unsigned entries[64];
int lookup(unsigned key) {
    int i;
    if (key >= 4000 && key <= 4999) return 1000;
    if (key < 3000 || key > 3999) return 0;
    for (i = 63; i; --i)
        if (entries[i] == key) break;
    return i;
}

struct Record {
    char unused[72];
    int a, b;
    char gap[8];
    int x, y;
    char gap2[2];
    unsigned char u, v;
    int w;
};
void init(struct Record far *p) {
    p->u = 26;
    p->v = 26;
    p->w = 3;
}
void copy_pair(struct Record far *p) {
    p->a = p->x;
    p->b = p->y;
}
void branch(unsigned char far *p) {
    p[122] = 14;
    if (p[12] & 32) p[123] = 8;
    else p[123] = 7;
}
