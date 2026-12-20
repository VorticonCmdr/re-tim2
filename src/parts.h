#ifndef TIM2_PARTS_H
#define TIM2_PARTS_H

#define IDLE 0x1000
#define PART_TYPE_COUNT 281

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
    char unknown60[2];
    struct Part far *linked;
    char unknown66[16];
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

void clear_parts(void);
void reset_parts(void);
int grow_pool(int count);

#endif
