/* 33D1:0DA5. Positions are far pointers into writable text. */
unsigned far_length(const char far *);
char far *far_copy(char far *, const char far *);

int far_number(char far *p)
{
    int value = 0, sign = 1;
    if (!p) return 0;
    while (*p && (unsigned char)*p <= ' ') p++;
    if (*p == '-') {
        sign = -1;
        p++;
    }
    while ((unsigned char)*p >= '0' && (unsigned char)*p <= '9') {
        value = value * 10 + (unsigned char)*p - '0';
        p++;
    }
    return value * sign;
}

int insert_char(char far *p, char ch)
{
    char far *end;
    int count;
    if (!p || !ch) return 0;
    count = far_length(p) + 1;
    end = p + count;
    while (count--) {
        *end = end[-1];
        end--;
    }
    *p = ch;
    return 1;
}

int delete_char(char far *p)
{
    char far *end;
    if (!p || !*p) return 0;
    end = far_copy(p, p + 1);
    end[1] = 0;
    return 1;
}

int replace_char(char far *p, char ch)
{
    if (!p || !*p || !ch) return 0;
    *p = ch;
    return 1;
}

char far *next_word(char far *p)
{
    if (p) {
        while ((unsigned char)*p > ' ') p++;
        while (*p && (unsigned char)*p <= ' ') p++;
    }
    return p;
}

char far *previous_word(char far *start, char far *p)
{
    if (start && p > start) {
        do p--; while (p > start && (unsigned char)*p <= ' ');
        while (p > start && (unsigned char)p[-1] > ' ') p--;
    }
    return p;
}
