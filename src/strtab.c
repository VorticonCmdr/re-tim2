/* 33D1:0006. IDs are grouped by thousands, with one-based line numbers.
   Each registered file is loaded on demand and can be evicted separately. */
#include "text.h"
extern int far table_limit, far buffer_count, far buffer_slot;
extern StringTable far * far tables;
extern char * far near_buffers;
void far *allocate(unsigned long, int, int);
void deallocate(void far *);
void *calloc(unsigned, unsigned);
void free(void *);
int far_icmp(const char far *, const char far *);
int open_output(char *, char *);
int close_output(int);
int resource_seek(int, long, int);
long resource_tell(int);
unsigned resource_read(void *, unsigned, unsigned, int);
StringTable far *resource_data(int);
StringTable far *find_table(unsigned);
void release_strings(unsigned);
int evict_strings(int);

int init_strings(register int count, register int buffers)
{
    if (!table_limit && count) {
        tables = allocate(count * sizeof(StringTable), 9, 1);
        if (!tables) return 0;
        table_limit = count;
    }
    if (!buffer_count && buffers) {
        near_buffers = calloc(buffers, 256);
        if (!near_buffers) return 0;
        buffer_count = buffers;
    }
    return 1;
}

void close_strings(void)
{
    int i;
    if (table_limit) {
        for (i = 1; i <= table_limit; i++) release_strings(i);
        deallocate(tables);
        if (near_buffers) free(near_buffers);
        near_buffers = 0;
        tables = 0;
        table_limit = 0;
    }
}

int string_table(unsigned id, char *name, int flags)
{
    StringTable far *t = find_table(id);
    int left;
    if (t) {
        if (!far_icmp(name, resource_name(t->handle))) return 1;
        release_strings(id);
        remove_resource(t->handle, 0);
        t->handle = 0;
    }
    if (!name) return 0;
    t = tables;
    for (left = table_limit; left && t->handle; t++, left--) ;
    if (!left) return 0;
    t->group = id / 1000;
    t->handle = add_resource(name, t, 0, evict_strings);
    t->flags = flags;
    return t->handle ? 1 : 0;
}

int load_strings(unsigned id)
{
    StringTable far *t = find_table(id);
    Text far *lines, far *line;
    Text data, src, dst;
    int file, ch;
    char buffer[256];
    register int left, size;
    if (!t || !t->handle) goto failed;
    if (t->data && t->lines) return 1;
    file = open_output(resource_name(t->handle), "rb");
    if (!file) return 0;
    resource_seek(file, 0L, 2);
    size = resource_tell(file);
    data = allocate(size, 2, 0);
    if (!data) {
        close_output(file);
failed:
        return 0;
    }
    resource_seek(file, 0L, 0);
    left = size;
    dst = data;
    while (left) {
        ch = left > 256 ? 256 : left;
        resource_read(buffer, ch, 1, file);
        left -= ch;
        src = buffer;
        while (ch--) {
            *dst = *src;
            src++;
            dst++;
        }
    }
    close_output(file);

    /* Compact DOS line endings and backslash escapes in place. */
    src = dst = data;
    while (data + size > src) {
        ch = (unsigned char)*src;
        src++;
        if (ch == '\\' && !(t->flags & 1)) {
            ch = (unsigned char)*src;
            src++;
            if (ch == '\r') continue;
            if (ch == 'r' || ch == 'n') ch = '\n';
        } else if (ch == '\r') {
            *dst = 0;
            dst++;
            continue;
        } else if (ch == '\n') continue;
        *dst = ch;
        dst++;
    }
    while (dst < src) {
        *dst = 0;
        dst++;
        size--;
    }
    left = 0;
    for (src = data; data + size > src; src++)
        left += !(unsigned char)*src;
    lines = allocate((left + 1) * sizeof(Text), 2, 0);
    if (!lines) {
        deallocate(data);
        return 0;
    }
    line = lines;
    src = data;
    *line = src;
    line++;
    while (data + size > src) {
        if (!*src++) {
            *line = src;
            line++;
        }
    }
    t->data = data;
    t->lines = lines;
    t->count = left;
    return 1;
}

void release_strings(unsigned id)
{
    StringTable far *t = find_table(id);
    if (t) {
        if (t->data) deallocate(t->data);
        if (t->lines) deallocate(t->lines);
        t->data = 0;
        t->lines = 0;
        t->count = 0;
    }
}

int evict_strings(int handle)
{
    StringTable far *t = resource_data(handle);
    if (!t || !t->lines || !t->data) return 0;
    release_strings(t->group * 1000);
    return 1;
}

int string_count(register unsigned id)
{
    StringTable far *t = find_table(id);
    if (!t) return -1;
    if (!t->count && !load_strings(id)) return 0;
    return t->count;
}

unsigned find_section(unsigned id, char marker, register int occurrence)
{
    StringTable far *t = find_table(id);
    Text far *p;
    int count, result;
    register int i;
    if (t && (t->count || load_strings(id))) {
        p = t->lines;
        count = t->count;
        result = t->group * 1000 + 1;
        for (i = 1; i <= count; i++) {
            if (**p == marker) {
                occurrence--;
                if (occurrence <= 0) break;
            }
            p++;
            result++;
        }
        if (i < count) return result + 1;
    }
    return 0;
}

int section_size(unsigned id)
{
    StringTable far *t = find_table(id);
    Text far *p;
    int count, marker, i, start;
    if (!t || !t->count) return 0;
    start = id % 1000;
    p = t->lines;
    count = t->count;
    if (start > count) return 0;
    if (start < 2) return count;
    p += start - 2;
    marker = (unsigned char)**p;
    p++;
    for (i = 1; count - start + 1 >= i; i++) {
        if ((unsigned char)**p == marker) break;
        p++;
    }
    return i - 1;
}

Text get_string(register unsigned id)
{
    StringTable far *t = find_table(id);
    int index;
    if (!t || (!t->count && !load_strings(id))) return 0;
    index = id % 1000;
    if (t->count < index) return 0;
    return *(t->lines + index - 1);
}

char *near_string(unsigned id)
{
    Text src;
    char *dst;
    int left;
    if (!buffer_count) return 0;
    src = get_string(id);
    if (!src) return 0;
    buffer_slot = (buffer_slot + 1) % buffer_count;
    dst = near_buffers + buffer_slot * 256;
    for (left = 255; left && (*dst++ = *src++) != 0; left--) ;
    *dst = 0;
    return near_buffers + buffer_slot * 256;
}

StringTable far *find_table(register unsigned id)
{
    StringTable far *t;
    int i;
    id /= 1000;
    t = tables;
    for (i = table_limit; i; t++, i--)
        if (t->group == id) return t;
    return 0;
}
