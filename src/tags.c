/* 36A0:0007. Each tag list starts with an eight-byte group header.
   Pooled nodes use the same prefix and have room for 12 or 20 characters. */
typedef struct Tag far *TagPtr;
typedef struct Tag {
    TagPtr next;
    unsigned id;
    unsigned char flags;
    char name[1];
} Tag;

enum { BLOCK_START = 1, SHORT_TAG = 2, LONG_TAG = 4, OWN_TAG = 8, GROUP = 16 };
enum { SHORT_SIZE = sizeof(Tag) + 12, LONG_SIZE = sizeof(Tag) + 20 };
extern char tag_buffer[81];
extern unsigned short_count, long_count, group_count;
extern TagPtr tag_groups, short_tags, long_tags;
extern int bitmap_error;
void far *allocate(unsigned long, int, int);
void deallocate(void far *);
unsigned far_length(const char far *);
int far_icmp(const char far *, const char far *);
char far *far_copy(char far *, const char far *);
char far *far_copy_n(char far *, const char far *, unsigned);
long find_chunk(int, char *, int);
unsigned read_u16(int);
unsigned read_string(int, char far *, unsigned);
int begin_chunk(int, char *);
int end_chunk(int);
int write_u16(int, unsigned);
unsigned write_string(int, const char far *, unsigned);
TagPtr find_tag_group(unsigned);
TagPtr find_tag(unsigned, unsigned, char far *);

int init_events(register unsigned groups, register unsigned shorts, unsigned longs)
{
    TagPtr p;
    unsigned size;
    if (tag_groups) groups = 0;
    else if (!groups) groups = 1;
    size = groups * sizeof(Tag) + shorts * SHORT_SIZE + longs * LONG_SIZE;
    p = allocate(size, 11, 1);
    if (!p) return 0;
    p->flags |= BLOCK_START;
    if (groups) {
        group_count = groups;
        tag_groups = p;
        while (groups--) {
            p->flags |= GROUP;
            p = p + 1;
        }
    }
    short_count = short_count + shorts;
    while (shorts--) {
        p->flags |= SHORT_TAG;
        p->next = short_tags;
        short_tags = p;
        p = (TagPtr)((char far *)p + SHORT_SIZE);
    }
    long_count = long_count + longs;
    while (longs--) {
        p->flags |= LONG_TAG;
        p->next = long_tags;
        long_tags = p;
        p = (TagPtr)((char far *)p + LONG_SIZE);
    }
    return 1;
}

/* Gather the allocation heads before releasing any of the lists. */
void close_events(void)
{
    TagPtr p, next, head, tail, group;
    head = tail = p = 0;
    group = tag_groups;
    do {
        if (p && (p->flags & BLOCK_START)) {
            if (!tail) head = tail = p;
            else tail = tail->next = p;
            p = p->next;
            tail->next = 0;
        } else if (p) p = p->next;
        if (!p) {
            if ((p = short_tags) != 0) short_tags = 0;
            else if ((p = long_tags) != 0) long_tags = 0;
            else if (group_count--) {
                p = group;
                group = group + 1;
            }
            else group_count = 0;
        }
    } while (p);
    p = head;
    while (p) {
        next = p->next;
        deallocate(p);
        p = next;
    }
    short_count = 0;
    long_count = 0;
    tag_groups = 0;
}

unsigned add_tag(unsigned group, register unsigned id, char far *name)
{
    TagPtr list, p, prev, node;
    unsigned len;
    unsigned i;
    if (!group || !name || (!tag_groups && !init_events(5, 50, 0))) return 0;
    p = find_tag(group, id, name);
    if (p) return p->id;
    list = find_tag_group(group);
    if (!list) {
        p = tag_groups;
        for (i = group_count; i && !list; p = p + 1, i--)
            if (!p->id) list = p;
    }
    if (!list) {
        bitmap_error = 10;
        return 0;
    }
    list->id = group;
    if (id) {
        p = find_tag(group, id, 0);
        if (p && far_icmp(p->name, name)) {
            bitmap_error = 11;
            return 0;
        }
        if (p) return id;
    }
    len = far_length(name);
    node = 0;
    if (len <= 12 && (short_tags || init_events(0, 8, 0))) {
        node = short_tags;
        short_tags = node->next;
    } else if (len <= 20 && (long_tags || init_events(0, 0, 8))) {
        node = long_tags;
        long_tags = node->next;
    }
    if (!node) {
        len += sizeof(Tag);
        node = allocate(len, 11, 1);
        if (!node) return 0;
        node->flags = BLOCK_START | OWN_TAG;
    }
    far_copy(node->name, name);
    if (!id) {
        p = list->next;
        id = 1;
        while (p) {
            if (p->id == id) id = p->id + 1;
            p = p->next;
        }
    }
    node->id = id;
    p = list->next;
    prev = 0;
    while (p && p->id < id) {
        prev = p;
        p = p->next;
    }
    node->next = p;
    if (prev) prev->next = node;
    else list->next = node;
    return id;
}

/* Either field alone can be used as a lookup key. */
#define MATCH_TAG(p, key, text) \
    (((p)->id == key && !text) || (!far_icmp((p)->name, text) && !key) || \
     ((p)->id == key && !far_icmp((p)->name, text)))

int remove_tag(unsigned group, register unsigned id, char far *name)
{
    TagPtr p, list, prev;
    list = find_tag_group(group);
    if (!list) return 0;
    prev = list;
    for (p = list->next; p; p = p->next) {
        if (MATCH_TAG(p, id, name)) break;
        prev = p;
    }
    if (!p) return 0;
    prev->next = p->next;
    if ((p->flags & OWN_TAG) && (p->flags & BLOCK_START))
        deallocate(p);
    else if (p->flags & SHORT_TAG) {
        p->next = short_tags;
        short_tags = p;
    } else if (p->flags & LONG_TAG) {
        p->next = long_tags;
        long_tags = p;
    } else return 0;
    return 1;
}

char far *tag_text(unsigned group, unsigned id)
{
    TagPtr p = find_tag(group, id, 0);
    if (!p) return 0;
    return p->name;
}

char *tag_name(unsigned group, unsigned id)
{
    TagPtr p = find_tag(group, id, 0);
    if (!p) return 0;
    far_copy_n(tag_buffer, p->name, 80);
    return tag_buffer;
}

unsigned tag_id(unsigned group, char far *name)
{
    TagPtr p = find_tag(group, 0, name);
    if (!p) return 0;
    return p->id;
}

unsigned clear_tags(unsigned group)
{
    TagPtr list, p, next;
    register unsigned count;
    list = find_tag_group(group);
    if (!list) return 0;
    count = 0;
    p = list->next;
    while (p) {
        next = p->next;
        remove_tag(group, p->id, 0);
        p = next;
        count++;
    }
    list->id = 0;
    return count;
}

unsigned read_tags(unsigned group, int file, char *chunk)
{
    unsigned left, id;
    char name[512];
    register unsigned count;
    if (!group || !file || (chunk && find_chunk(file, chunk, 0) == -1L))
        return 0;
    left = read_u16(file);
    count = 0;
    while (left--) {
        id = read_u16(file);
        if (read_string(file, name, 512) == 512) break;
        if (!add_tag(group, id, name)) {
            if (bitmap_error != 11) break;
        } else count++;
    }
    return count;
}

#define FITS_TAG(p) (!((unsigned)(p)->flags & OWN_TAG) || far_length((p)->name) < 512)

unsigned write_tags(unsigned group, register int file, char *chunk)
{
    TagPtr list, p;
    unsigned count;
    list = find_tag_group(group);
    if (!list) return 0;
    count = 0;
    for (p = list->next; p; p = p->next)
        if (FITS_TAG(p)) count++;
    if (!count) return 0;
    if (chunk) begin_chunk(file, chunk);
    if (!write_u16(file, count)) return 0;
    for (p = list->next; p; p = p->next)
        if (FITS_TAG(p)) {
            if (!write_u16(file, p->id)) return 0;
            if (!write_string(file, p->name, 512)) return 0;
        }
    if (chunk) end_chunk(file);
    return count;
}

char far * far *tag_names(unsigned group)
{
    char far * far *names, far * far *dst;
    TagPtr list, p;
    register unsigned count;
    list = find_tag_group(group);
    if (!list || !list->next) return 0;
    count = 0;
    for (p = list->next; p; p = p->next) count++;
    names = allocate(count * sizeof(char far *) + sizeof(char far *), 11, 0);
    if (!names) return 0;
    dst = names;
    for (p = list->next; p; p = p->next) *dst++ = p->name;
    *dst = 0;
    return names;
}

TagPtr find_tag_group(register unsigned group)
{
    TagPtr p = tag_groups, list = 0;
    unsigned i;
    for (i = group_count; i && !list; p = p + 1, i--)
        if (p->id == group) list = p;
    return list;
}

TagPtr find_tag(unsigned group, register unsigned id, char far *name)
{
    TagPtr list, p;
    list = find_tag_group(group);
    if (!list) return 0;
    for (p = list->next; p; p = p->next)
        if (MATCH_TAG(p, id, name)) break;
    return p;
}
