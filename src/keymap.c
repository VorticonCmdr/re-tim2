/* 36A0:2443. Compact the CR/LF separated translation rules in place.
   Each rule ends with the byte to return for the matching sequence. */
extern unsigned char far *keymap;
extern unsigned char key_sequence[10];
extern int key_length;
int open_output(char *, char *);
int close_output(int);
int resource_seek(int, long, int);
long resource_tell(int);
long read_far(void far *, long, long, int);
void far *allocate(unsigned long, int, int);
void deallocate(void far *);
void free_keymap(void);

int load_keymap(char *name)
{
    long size;
    unsigned char far *src, far *dst;
    register int file;
    if (keymap) free_keymap();
    if (!name || !(file = open_output(name, "rb"))) return 0;
    resource_seek(file, 0L, 2);
    size = resource_tell(file);
    resource_seek(file, 0L, 0);
    keymap = allocate(size + 1, 11, 1);
    if (!keymap) {
        close_output(file);
        return 0;
    }
    read_far(keymap, size, 1L, file);
    close_output(file);
    src = dst = keymap;
    while (*src) {
        if (*src == 13) *dst++ = 0;
        else if (*src != 10) *dst++ = *src;
        src++;
    }
    *dst++ = 0;
    *dst++ = 0;
    return 1;
}

void free_keymap(void)
{
    if (keymap) {
        deallocate(keymap);
        keymap = 0;
    }
}

unsigned char translate_key(unsigned char key, int modifiers)
{
    unsigned char far *rule, far *seq;
    int i;
    int longest;
    if (keymap && key) {
        if (key_length >= 8) key_length = 0;
        if ((modifiers & 8) && !key_length) key_sequence[key_length++] = 4;
        key_sequence[key_length++] = key;
        key_sequence[key_length] = 0;
        longest = 0;
        rule = keymap;
        while (*rule) {
            seq = key_sequence;
            for (i = 0; i < key_length; i++)
                if (*seq++ != *rule++ && rule[-1] != 1) break;
            if (i == key_length && (!*rule || !rule[1])) {
                longest = 0;
                key = *rule == 2 ? 0 : *rule;
                break;
            }
            if (i > longest) longest = i;
            while (*rule++) ;
        }
        if (longest) {
            if (key_length > longest) key_length = 0;
            return 0;
        }
        key_length = 0;
    }
    return key;
}
