/* 1436:0DD9. Free list of 186-byte part records. */
typedef struct Part {
    struct Part far *next;
    char unknown04[4];
    int type;
    unsigned flags, flags2, flags3;
    char unknown10[46];
    int value3e;
    char unknown40[8];
    long size;
    char unknown4c[8];
    long default_size;
    void *buffer;
    char unknown5a[4];
    void *aux;
    char unknown60[22];
    void *extra;
    char unknown78[30];
    int value96;
    void *storage;
    char unknown9a[10];
    int index_a, index_b;
    char unknowna8[4];
    unsigned saved_flags2;
    char unknownae[12];
} Part;

typedef Part far *PartPtr;
typedef struct PartType {
    char unknown00[8];
    void (*reset)(PartPtr);
    char unknown0c[16];
    int (*create)(PartPtr);
    int value20, value22;
    unsigned flags, flags2, flags3;
    long size;
    char unknown2e[10];
    int value38;
    char unknown3a[12];
    void *shared_storage;
} PartType;

typedef char check_part_size[sizeof(Part) == 186 ? 1 : -1];
typedef char check_type_size[sizeof(PartType) == 72 ? 1 : -1];

extern PartType *part_types[];
extern PartPtr head_a, tail_a, head_b, tail_b, head_c, tail_c, current_part;
extern int view_x, view_y, view_w, view_h, saved_x, saved_y, origin_x, origin_y;
void free(void *);
void release_list(PartPtr);
void reset_view(int);
void update_view(void);
void finish_part(PartPtr);
void detach_part(PartPtr);
PartPtr create_part(int);

extern Part far *free_parts;
void far *allocate(unsigned long bytes, int kind, int flags);

int grow_pool(int count)
{
    Part far *block;
    Part far *p;

    if (count <= 0)
        return 0;
    block = allocate(count * sizeof(Part), 9, 1);
    if (!block)
        return 0;
    p = block;
    while (--count) {
        p->next = p + 1;
        p++;
    }
    p->next = free_parts;
    free_parts = block;
    return 1;
}

Part far *take_part(void)
{
    Part far *part;
    char far *p;
    unsigned i;

    part = free_parts;
    if (part) {
        free_parts = part->next;
        p = (char far *)part;
        for (i = sizeof(Part); i; --i)
            *p++ = 0;
    }
    return part;
}

void release_part(PartPtr p)
{
    if (p) {
        if (p->storage && !part_types[p->type]->shared_storage)
            free(p->storage);
        if (p->buffer && !(p->flags2 & 1))
            free(p->buffer);
        switch (p->type) {
        case 7: case 10: case 76:
            if (p->extra)
                free(p->extra);
            break;
        case 87: case 91: case 92: case 93: case 95:
            free(p->aux);
            break;
        }
        p->next = free_parts;
        free_parts = p;
    }
}

void clear_list_c(void)
{
    release_list(head_c);
    head_c = 0;
}

void clear_parts(void)
{
    clear_list_c();
    release_list(head_a);
    release_list(head_b);
    head_a = tail_a = 0;
    head_b = tail_b = 0;
    head_c = tail_c = 0;
    current_part = 0;
}

void release_list(PartPtr p)
{
    PartPtr next;
    while (p) {
        next = p->next;
        release_part(p);
        p = next;
    }
}

void reset_parts(void)
{
    clear_list_c();
    reset_view(1);
    view_x = view_y = 0;
    view_w = 67;
    view_h = 272;
    saved_x = origin_x;
    saved_y = origin_y;
    update_view();
}

int setup_part(PartPtr p, int type)
{
    if (!p)
        return 0;
    p->type = type;
    p->flags = part_types[type]->flags;
    p->flags2 = part_types[type]->flags2;
    p->flags3 = part_types[type]->flags3;
    p->default_size = part_types[type]->size;
    p->value96 = part_types[type]->value22;
    p->value3e = part_types[type]->value38;
    p->index_a = -1;
    p->index_b = -1;
    p->size = part_types[type]->size;
    if (part_types[type]->create && !part_types[type]->create(p))
        return 0;
    part_types[type]->reset(p);
    p->saved_flags2 = p->flags2;
    finish_part(p);
    return 1;
}

void reset_part_size(PartPtr p)
{
    if (p)
        p->default_size = part_types[p->type]->size;
}

PartPtr reuse_part(int type)
{
    PartPtr p;
    char far *bytes;
    unsigned i;
    p = head_b;
    while (p && (!(p->flags2 & 0x2000) || !(p->flags & 0x10) || p->type != type))
        p = p->next;
    if (p) {
        detach_part(p);
        bytes = (char far *)p;
        for (i = sizeof(Part); i; --i)
            *bytes++ = 0;
        if (!setup_part(p, type)) {
            p->flags2 |= 0x2000;
            p->flags |= 0x10;
            p = 0;
        }
    }
    if (!p)
        p = create_part(type);
    if (p)
        p->flags |= 0x10;
    return p;
}

PartPtr create_part(int type)
{
    PartPtr p;
    p = take_part();
    if (!p || !setup_part(p, type)) {
        release_part(p);
        p = 0;
    }
    return p;
}
