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
    int prev_frame, old_frame, state;
    unsigned char redraw;
    char unknown19;
    long fixed_x, fixed_y;
    Point position;
    Point prev_position, old_position;
    Point draw_pos, prev_pos, old_pos;
    Point velocity;
    int mass;
    long force;
    Point extent;
    Point size, prev_size, old_size, default_size;
    struct Belt *buffer;
    struct { unsigned char x, y; } hub;
    int radius;
    union {
        void *aux;
        struct {
            struct Part far *live[2], far *saved[2], far *sockets[2];
        } paths;
        struct Part far *links[6];
    } connection;
    struct Rope *ropes[2];
    Anchor anchor[2];
    char unknown7e[4];
    Anchor contact;
    struct Part far *in_layer[2], far *effect_next;
    Point separation;
    unsigned char socket;
    unsigned char layer;
    int vertex_count;
    struct Vertex *storage;
    struct Part far *neighbor;
    int unknown9e, impact_angle, edge;
    Point saved_position;
    int saved_frame, saved_state;
    unsigned saved_flags2;
    /* Tile types store their two junction codes at AE and B4. */
    int span_a[3], span_b[3];
} Part;

typedef Part far *PartPtr;

typedef struct Node {
    struct Node *next;
    PartPtr part;
    long force;
} Node;

extern Node *pool_base, *pool_free, *pool_active;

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
    int history[3];
    Point ends[2];
    Point previous[2], old[2];
} Rope;

typedef struct PartType {
    int (*collide)(PartPtr);
    void (*update)(PartPtr);
    void (*reset)(PartPtr);
    void (*flip)(PartPtr, int);
    void (*resize)(PartPtr);
    void (*pull)(PartPtr, PartPtr, int, int, int, long);
    void (*draw)(PartPtr, int);
    int (*create)(PartPtr);
    unsigned char layers[2];
    int vertex_count;
    unsigned flags, flags2, flags3;
    Point size;
    Point max_size, min_size;
    int density, mass, bounce, friction, acceleration, terminal_velocity;
    Point extent;
    struct Vertex **shared_storage;
} PartType;

typedef char check_node_size[sizeof(Node) == 10 ? 1 : -1];
typedef char check_belt_size[sizeof(Belt) == 62 ? 1 : -1];
typedef char check_rope_size[sizeof(Rope) == 54 ? 1 : -1];
typedef char check_vertex_size[sizeof(Vertex) == 6 ? 1 : -1];
typedef char check_part_size[sizeof(Part) == 186 ? 1 : -1];
typedef char check_type_size[sizeof(PartType) == 72 ? 1 : -1];

extern PartType *part_types[];
extern PartPtr head_a, tail_a, head_b, tail_b, head_c, tail_c, current_part;
extern int view_x, view_y, air_density, gravity, saved_x, saved_y, origin_x, origin_y;

/* Overlay 68. Declaration order fixes the three resident entry slots. */
void load_part_type(int);
void free_part_type(int);
void mirror_vertices(int, Vertex *, Vertex *, int);

void clear_parts(void);
void reset_parts(void);
void update_part_forces(void);
int grow_pool(int count);

#endif
