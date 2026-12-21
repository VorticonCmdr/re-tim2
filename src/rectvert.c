/* Overlay 82. Generate and resize rectangular collision outlines. */
#include "behave.h"
#include "gameheap.h"

void rectangle_vertices(PartPtr p)
{
    register Vertex *v;
    if (!p->storage) p->storage = game_calloc(p->vertex_count, sizeof(Vertex));
    if (p->storage) {
        v = p->storage;
        v->x = v->y = 0;
        v++;
        v->x = p->size.x - 1;
        v->y = 0;
        v++;
        v->x = p->size.x - 1;
        v->y = p->size.y - 1;
        v++;
        v->x = 0;
        v->y = p->size.y - 1;
        vertex_angles(p);
    }
}

void inset_vertices(PartPtr p)
{
    register Vertex *v;
    register int left;
    int right, top, bottom;
    if (!p->storage) p->storage = game_calloc(p->vertex_count, sizeof(Vertex));
    if (p->size.y > p->size.x) {
        top = 0;
        bottom = 1;
        if (p->flags2 & 0x20) { left = 3; right = 1; }
        else { left = 0; right = 4; }
    } else {
        left = 0;
        right = 1;
        if (p->flags2 & 0x20) { top = 3; bottom = 1; }
        else { top = 0; bottom = 4; }
    }
    if (p->storage) {
        v = p->storage;
        v->x = left;
        v->y = top;
        v++;
        v->x = p->size.x - right;
        v->y = top;
        v++;
        v->x = p->size.x - right;
        v->y = p->size.y - bottom;
        v++;
        v->x = left;
        v->y = p->size.y - bottom;
        vertex_angles(p);
    }
}

void resize_rectangle(PartPtr p)
{
    register Vertex *bottom_right, *top_right;
    Vertex *bottom_left;
    switch (tool) {
    case 0x8003: case 0x8004:
        if (p->type == 118) p->default_size.y = 32;
        else p->default_size.y = 16;
        break;
    case 0x8005: case 0x8006:
        if (p->type == 118) p->default_size.x = 32;
        else p->default_size.x = 16;
    }
    p->size.x = p->default_size.x;
    p->size.y = p->default_size.y;
    top_right = p->storage + 1;
    bottom_right = top_right + 1;
    bottom_left = bottom_right + 1;
    top_right->x = bottom_right->x = p->size.x - 1;
    bottom_right->y = bottom_left->y = p->size.y - 1;
}
