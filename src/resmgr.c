/* 1358: one-based resource handles. Each block ends with a far link
   immediately after its last 18-byte entry. */
typedef struct Entry {
    unsigned path, name, handler;
    unsigned long age;
    int refs, locks;
    union {
        void far *data;
        unsigned index;
    } value;
} Entry;

typedef char check_entry_size[sizeof(Entry) == 18 ? 1 : -1];
typedef Entry far *Block;
typedef int (*Handler)(int);
typedef union {
    unsigned long both;
    struct { int kind, flags; } words;
} Policy;
#define NEXT(p, n) (*(Block far *)((p) + (n)))
#define BLOCK_BYTES(n) ((n) * sizeof(Entry) + sizeof(Block))
#define NEW_TABLE(bytes) allocate(bytes, resource_policy.words.kind, 1 | resource_policy.words.flags)
enum { PATH_GROUP = 0x5fc3, NAME_GROUP = 0x5fc4 };

extern Handler far *handlers;
extern Block resource_blocks;
extern unsigned high_slot, block_size, initial_count, handler_count;
extern unsigned long access_clock;
extern Policy resource_policy;
extern char resource_path[], path_separator[];

void far *allocate(unsigned long, int, int);
void deallocate(void far *);
unsigned add_tag(unsigned, unsigned, char far *);
unsigned tag_id(unsigned, char far *);
char far *tag_text(unsigned, unsigned);
char far *far_find(char far *, char);
char far *far_rfind(char far *, char);
char far *far_copy(char far *, const char far *);
char far *far_append(char far *, const char far *);
void close_resource_table(int);
int release_resource(unsigned);
Block resource_entry(unsigned, int);

int init_resources(register unsigned size, register unsigned capacity,
                   unsigned count, unsigned long policy)
{
    Block p;
    unsigned blocks;

    if (size < 16) size = 16;
    if (capacity < 5) capacity = 5;
    resource_policy.both = policy;
    if (resource_blocks || handlers) return 0;
    handlers = NEW_TABLE(capacity * sizeof(Handler));
    if (!handlers) return 0;
    if (count)
        blocks = (count - 1) / size + 1;
    else
        blocks = 1;
    count = size * blocks;
    while (blocks--) {
        p = NEW_TABLE(BLOCK_BYTES(size));
        if (!p) {
            close_resource_table(0);
            return 0;
        }
        NEXT(p, size) = resource_blocks;
        resource_blocks = p;
    }
    block_size = size;
    initial_count = count;
    handler_count = capacity;
    access_clock = 0;
    high_slot = 0;
    return 1;
}

void close_resource_table(int release)
{
    Block p, next;
    register unsigned left, id;

    if (resource_blocks) {
        if (release) {
            p = resource_blocks;
            id = 1;
            while (p) {
                for (left = block_size; left; p++, left--) {
                    if (p->name && p->handler)
                        handlers[p->handler](id);
                    id++;
                }
                p = *(Block far *)p;
            }
        }
        p = resource_blocks;
        while (p) {
            next = NEXT(p, block_size);
            deallocate(p);
            p = next;
        }
        if (handlers)
            deallocate(handlers);
        resource_blocks = 0;
        handlers = 0;
        block_size = 0;
        initial_count = 0;
        handler_count = 0;
    }
}

int add_resource(char far *name, void far *data, unsigned index, Handler handler)
{
    Block p;
    char far *sep, saved;
    unsigned path, tag, id;
    register unsigned i, slot;

    if (!resource_blocks && !init_resources(256, 10, 256, 9L))
        return 0;
    if (!name || (data && index))
        return 0;
    id = 0;
    do {
        p = resource_entry(++id, 1);
    } while (p && p->name);
    slot = 0xffff;
    for (i = 0; i < handler_count; i++) {
        if (handlers[i] == handler) {
            slot = i;
            break;
        }
        if (slot == 0xffff && i && !handlers[i])
            slot = i;
    }
    if (slot == 0xffff) return 0;
    path = 0;
    if ((sep = far_rfind(name, '\\')) != 0) {
        if (sep == name + 2 && name[1] == ':') goto drive;
        *sep = 0;
        path = add_tag(PATH_GROUP, 0, name);
        *sep = '\\';
        name = sep + 1;
    } else if ((sep = far_find(name, ':')) != 0) {
drive:
        sep++;
        saved = *sep;
        *sep = 0;
        path = add_tag(PATH_GROUP, 0, name);
        *sep = saved;
        name = sep;
    }
    tag = add_tag(NAME_GROUP, 0, name);
    if (!tag) return 0;
    handlers[slot] = handler;
    p->locks = 0;
    p->refs = 1;
    p->path = path;
    p->name = tag;
    p->handler = slot;
    p->age = ++access_clock;
    if (data)
        p->value.data = data;
    else {
        p->value.data = 0;
        p->value.index = index;
    }
    return id;
}

int remove_resource(register unsigned id, int release)
{
    Block p, first, last, next;
    register unsigned left;

    p = resource_entry(id, 0);
    if (!p || !p->name) return 0;
    if (release) release_resource(id);
    p->name = 0;
    p->handler = 0;
    p->age = 0;
    /* Only the blocks added after initialization can be trimmed. */
    last = resource_entry(initial_count - block_size + 1, 0);
    first = p = resource_entry(initial_count + 1, 0);
    while (p) {
        next = NEXT(p, block_size);
        for (left = block_size; left && !p->name; p++, left--)
            ;
        p = next;
        if (left) {
            last = first;
            first = p;
        }
    }
    if (first) {
        NEXT(last, block_size) = 0;
        while ((p = first) != 0) {
            first = NEXT(first, block_size);
            deallocate(p);
        }
    }
    return 1;
}

int find_resource(char far *name)
{
    Block p;
    char far *sep, saved;
    unsigned path, tag;
    register unsigned left, id;

    if (!resource_blocks) return 0;
    path = 0;
    if ((sep = far_find(name, '\\')) != 0) {
        *sep = 0;
        path = tag_id(PATH_GROUP, name);
        *sep = '\\';
        name = sep + 1;
    } else if ((sep = far_find(name, ':')) != 0) {
        sep++;
        saved = *sep;
        *sep = 0;
        path = tag_id(PATH_GROUP, name);
        *sep = saved;
        name = sep;
    }
    tag = tag_id(NAME_GROUP, name);
    if (tag) {
        p = resource_blocks;
        id = 0;
        while (p) {
            for (left = block_size; left; p++, left--) {
                id++;
                if (p->path == path && (p->name & 0x7fff) == tag)
                    return id;
            }
            p = *(Block far *)p;
        }
    }
    return 0;
}

int lock_resource(unsigned id)
{
    Block p = resource_entry(id, 0);
    if (!p || !p->name) return 0;
    return ++p->locks;
}

int unlock_resource(unsigned id)
{
    Block p = resource_entry(id, 0);
    if (!p || !p->name) return 0;
    if (p->locks) p->locks--;
    return p->locks;
}

char *resource_name(int id)
{
    Block p = resource_entry(id, 0);
    if (!p || !p->name) return 0;
    far_copy(resource_path, tag_text(PATH_GROUP, p->path));
    if (resource_path[0] && resource_path[2] &&
        (resource_path[2] != '\\' || resource_path[3]))
        far_append(resource_path, path_separator);
    far_append(resource_path, tag_text(NAME_GROUP, p->name & 0x7fff));
    return resource_path;
}

/* Repeated accesses to the current entry leave the clock unchanged. */
#define TOUCH(p) if ((p)->age != access_clock) (p)->age = ++access_clock

void far *resource_data(unsigned id)
{
    Block p = resource_entry(id, 0);
    if (!p || !p->name) return 0;
    TOUCH(p);
    return p->value.data;
}

unsigned resource_index(unsigned id)
{
    Block p = resource_entry(id, 0);
    if (!p || !p->name) return 0;
    TOUCH(p);
    return p->value.index;
}

int resource_ref_count(unsigned id)
{
    Block p = resource_entry(id, 0);
    if (!p || !p->name) return 0;
    TOUCH(p);
    return p->refs;
}

int set_resource_data(unsigned id, void far *data)
{
    Block p = resource_entry(id, 0);
    if (!p || !p->name) return 0;
    p->value.data = data;
    TOUCH(p);
    return 1;
}

int set_resource_index(unsigned id, unsigned index)
{
    Block p = resource_entry(id, 0);
    if (!p || !p->name) return 0;
    p->value.data = 0;
    p->value.index = index;
    TOUCH(p);
    return 1;
}

int resource_refs(unsigned id, int delta)
{
    Block p = resource_entry(id, 0);
    if (!p || !p->name) return 0;
    p->refs += delta;
    TOUCH(p);
    return p->refs;
}

int release_resource(unsigned handle)
{
    Block p;
    register unsigned id = handle;
    register int done;

    done = 0;
    p = resource_entry(id, 0);
    if (p && p->name) {
        p->age = ++access_clock;
        if (p->handler && handlers[p->handler](id))
            done = 1;
    }
    return done;
}

int reclaim_memory(void)
{
    Block p, block;
    unsigned long oldest, limit;
    unsigned victim;
    int done = 0;
    register unsigned left, id;

    /* release_resource advances the clock even if a handler declines.
       Only try entries that predate this pass. */
    limit = access_clock;
    while (!done) {
        oldest = -1L;
        victim = 0;
        id = 0;
        for (block = resource_blocks; block; block = NEXT(block, block_size)) {
            p = block;
            for (left = block_size; left; p++, left--) {
                id++;
                if (p->name && p->age < oldest && !p->locks) {
                    oldest = p->age;
                    victim = id;
                }
            }
        }
        if (!victim || oldest > limit) break;
        if (release_resource(victim))
            done = 1;
    }
    return done;
}

Block resource_entry(register unsigned id, int grow)
{
    Block p, last;

    if (!id || !resource_blocks) return 0;
    id--;
    p = resource_blocks;
    while (p && id >= block_size) {
        p = NEXT(p, block_size);
        id -= block_size;
    }
    if (!p && grow) {
        last = resource_blocks;
        while ((p = NEXT(last, block_size)) != 0)
            last = p;
        id += block_size;
        while (id >= block_size) {
            p = NEW_TABLE(BLOCK_BYTES(block_size));
            if (p)
                NEXT(last, block_size) = p;
            last = p;
            id -= block_size;
        }
    }
    if (p) p += id;
    if (p && id >= high_slot) high_slot = id + 1;
    return p;
}
