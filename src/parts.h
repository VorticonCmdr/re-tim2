#ifndef TIM2_PARTS_H
#define TIM2_PARTS_H

#define IDLE 0x1000
#define PART_TYPE_COUNT 281

typedef struct Point {
    int x, y;
} Point;

typedef struct Vertex {
    int x, y, angle;
} Vertex;

typedef struct Anchor {
    signed char x, y;
} Anchor;

typedef struct Part {
    struct Part far *next;
    struct Part far *prev;
    int type;
    unsigned flags, flags2, flags3;
    int frame;
    char unknown12[6];
    unsigned char redraw;
    char unknown19[9];
    Point position;
    char unknown26[8];
    Point draw_pos, prev_pos, old_pos;
    char unknown3a[4];
    int value3e;
    char unknown40[4];
    Point extent;
    Point size, prev_size, old_size, default_size;
    struct Belt *buffer;
    unsigned char belt_x, belt_y;
    int radius;
    union {
        void *aux;
        struct Part far *links[2];
    } connection;
    struct Part far *saved_links[2];
    char unknown6e[8];
    struct Rope *ropes[2];
    Anchor anchor[2];
    char unknown7e[6];
    struct Part far *in_layer[2], far *effect_next;
    char unknown90[5];
    unsigned char layer;
    int vertex_count;
    struct Vertex *storage;
    char unknown9a[10];
    int index_a, index_b;
    char unknowna8[4];
    unsigned saved_flags2;
    /* Tile types store their two junction codes at AE and B4. */
    int span_a[3], span_b[3];
} Part;

typedef Part far *PartPtr;

typedef struct Belt {
    int unknown00;
    PartPtr owner;
    PartPtr first, last;
    Point ends[4];
    Point previous[4], old[4];
} Belt;

typedef struct Rope {
    PartPtr owner, first, last;
    PartPtr saved_first, saved_last;
    unsigned char first_slot, last_slot;
    unsigned char saved_first_slot, saved_last_slot;
    char unknown18[6];
    Point ends[2];
    Point previous[2], old[2];
} Rope;

typedef struct PartType {
    char unknown00[8];
    void (*reset)(PartPtr);
    void (*flip)(PartPtr, int);
    char unknown10[8];
    void (*draw)(PartPtr, int);
    int (*create)(PartPtr);
    unsigned char layers[2];
    int value22;
    unsigned flags, flags2, flags3;
    Point size;
    char unknown2e[10];
    int value38;
    char unknown3a[12];
    struct Vertex *shared_storage;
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
