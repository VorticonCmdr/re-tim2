/* 33D1:0A1A. These helpers return far pointers to the end of the result. */
unsigned far_length(const char far *s)
{
    unsigned n = 0;
    if (s)
        while (*s++)
            n++;
    return n;
}

char far *far_copy(char far *dst, const char far *src)
{
    if (src && dst) {
        while ((*dst++ = *src++) != 0) {
        }
        dst--;
    } else if (dst)
        *dst = 0;
    return dst;
}

char far *far_copy_n(char far *dst, const char far *src, unsigned n)
{
    if (src && dst) {
        while (*src && n--) {
            *dst = *src;
            src++;
            dst++;
        }
        if (n)
            *dst = 0;
    }
    return dst;
}

char far *far_append(char far *dst, const char far *src)
{
    if (!src)
        return 0;
    if (!dst)
        return dst + far_length(dst);
    while (*dst)
        dst++;
    return far_copy(dst, src);
}

int tolower(int);

int far_nicmp(const char far *a, const char far *b, unsigned n)
{
    int left = 0, right = 0;
    if (!a)
        return b ? -1 : 0;
    if (!b)
        return 1;
    if (n) {
        do {
            left = tolower((unsigned char)*a++);
            right = tolower((unsigned char)*b++);
        } while (--n && left && left == right);
    }
    return left - right;
}

int far_icmp(const char far *a, const char far *b)
{
    int left = 0, right = 0;
    if (!a)
        return b ? -1 : 0;
    if (!b)
        return 1;
    do {
        left = tolower((unsigned char)*a++);
        right = tolower((unsigned char)*b++);
    } while (left && left == right);
    return left - right;
}

int far_ncmp(const char far *a, const char far *b, unsigned n)
{
    int left = 0, right = 0;
    if (!a)
        return b ? -1 : 0;
    if (!b)
        return 1;
    if (n) {
        do {
            left = (unsigned char)*a;
            a++;
            right = (unsigned char)*b;
            b++;
        } while (--n && left && left == right);
    }
    return left - right;
}

int far_cmp(const char far *a, const char far *b)
{
    int left = 0, right = 0;
    if (!a)
        return b ? -1 : 0;
    if (!b)
        return 1;
    do {
        left = (unsigned char)*a;
        a++;
        right = (unsigned char)*b;
        b++;
    } while (left && left == right);
    return left - right;
}

char far *far_find(char far *s, char ch)
{
    if (s) {
        while (*s && *s != ch)
            s++;
        if (*s)
            return s;
    }
    return 0;
}

char far *far_ifind(char far *s, unsigned char ch)
{
    if (s) {
        ch = tolower(ch);
        while (*s && tolower((unsigned char)*s) != ch)
            s++;
        if (*s)
            return s;
    }
    return 0;
}

char far *far_rfind(char far *s, char ch)
{
    char far *p = s + far_length(s);
    if (p) {
        while (p > s && *p != ch)
            p--;
        if (*p == ch)
            return p;
    }
    return 0;
}
