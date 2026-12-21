/* Overlay 68. Part animations, material properties and collision outlines. */
#include "field.h"
#include "gameheap.h"

#define MIRROR_X 8
#define MIRROR_Y 16
#define MIRRORS (MIRROR_X | MIRROR_Y)
#define END_OUTLINE 0x4000

int sprintf(char *, const char *, ...);
int load_animation(char *);
void free_animation(int);
int open_bank(char *);
long find_chunk(int, char *, int);
void close_bank(int);
unsigned read_string(int, char far *, unsigned);
unsigned read_u16(int);
int far_ncmp(const char far *, const char far *, unsigned);
void shutdown(int);

void load_part_type(register int type)
{
    int file, i, frames, vertices;
    Vertex **table;
    register Vertex *v;
    Rect bounds;
    unsigned version, flags, options;
    int copies;
    char name[13];

    sprintf(name, "PART%d.ANM", type);
    part_anims[type] = load_animation(name);
    sprintf(name, "PART%d.PAR", type);
    if (!(file = open_bank(name)) || find_chunk(file, "PAR:", 0) == -1L ||
        !read_string(file, name, 4) || far_ncmp(name, "PROP", 4) ||
        !(version = read_u16(file)) || version > 0x149 || read_u16(file) != type) {
        if (file) close_bank(file);
        return;
    }

    part_types[type]->density = read_u16(file);
    part_types[type]->mass = read_u16(file);
    part_types[type]->bounce = read_u16(file);
    part_types[type]->friction = read_u16(file);
    part_types[type]->terminal_velocity = read_u16(file);
    part_types[type]->min_size.x = read_u16(file);
    part_types[type]->min_size.y = read_u16(file);
    part_types[type]->max_size.x = read_u16(file);
    part_types[type]->max_size.y = read_u16(file);
    part_types[type]->extent.x = read_u16(file);
    part_types[type]->extent.y = read_u16(file);
    options = read_u16(file);
    if (!part_types[type]->mass) part_types[type]->mass = 1000;
    frames = read_u16(file);
    vertices = read_u16(file);
    flags = options & MIRRORS;
    if (flags) {
        if (flags == MIRROR_X || flags == MIRROR_Y) copies = 1;
        else copies = 3;
    } else copies = 0;

    /* All frame pointers precede the vertices in a single allocation. */
    if (vertices) {
        table = game_calloc(copies + 1, vertices * sizeof(Vertex) + frames * sizeof(Vertex *));
        if (!table) shutdown(1);
        part_types[type]->shared_storage = table;
        part_types[type]->vertex_count = vertices / frames;
        v = (Vertex *)(table + (copies + 1) * frames);
        for (i = 0; i < frames; i++) {
            *table++ = v;
            read_u16(file);
            read_u16(file);
            do {
                flags = read_u16(file);
                v->x = read_u16(file);
                v->y = read_u16(file);
                v++;
            } while (!(flags & END_OUTLINE));
        }
    }

    if (options & MIRRORS) {
        if (options & MIRROR_X) {
            for (i = 0; i < frames; i++) {
                switch (type) {
                case 2: case 99: case 100: case 101: case 102: case 126:
                    anim_bounds(part_anims[type], i, &bounds);
                    part_types[type]->extent.x = bounds.w;
                    part_types[type]->extent.y = bounds.h;
                    break;
                }
                mirror_vertices(type, part_types[type]->shared_storage[i], v, 1);
                *table++ = v;
                v += part_types[type]->vertex_count;
            }
        }
        if (options & MIRROR_Y) {
            for (i = 0; i < frames; i++) {
                mirror_vertices(type, part_types[type]->shared_storage[i], v, 2);
                *table++ = v;
                v += part_types[type]->vertex_count;
            }
        }
        if ((options & MIRRORS) == MIRRORS) {
            for (i = 0; i < frames; i++) {
                mirror_vertices(type, part_types[type]->shared_storage[i], v, 3);
                *table++ = v;
                v += part_types[type]->vertex_count;
            }
        }
    }
    close_bank(file);
}

void free_part_type(register int type)
{
    switch (type) {
    case 92: case 93: case 99: case 100: case 101: case 102: case 126:
        break;
    default:
        if (part_types[type]->shared_storage) {
            game_free(part_types[type]->shared_storage);
            part_types[type]->shared_storage = 0;
            part_types[type]->vertex_count = 0;
        }
    }
    if (part_anims[type]) {
        free_animation(part_anims[type]);
        part_anims[type] = 0;
    }
}

void mirror_vertices(int type, register Vertex *src, register Vertex *dst, int axes)
{
    int count, i;

    if (!src || !dst || !axes) return;
    count = part_types[type]->vertex_count;
    if (!count) return;
    /* A single reflection reverses winding. Traverse the destination
       backwards to preserve the original order around the outline. */
    if (axes != 3) dst += count - 1;
    for (i = count; i; i--) {
        dst->x = axes & 1 ? part_types[type]->extent.x - src->x - 1 : src->x;
        dst->y = axes & 2 ? part_types[type]->extent.y - src->y - 1 : src->y;
        src++;
        dst += axes != 3 ? -1 : 1;
    }
}
