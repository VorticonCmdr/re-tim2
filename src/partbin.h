#ifndef TIM2_PARTBIN_H
#define TIM2_PARTBIN_H

#include "field.h"

typedef struct InventorySlot {
    int type, count;
    Rect bounds;
} InventorySlot;

typedef char check_inventory_slot[sizeof(InventorySlot) == 12 ? 1 : -1];

/* BCC -Y assigns resident stub slots in reverse declaration order. */
void open_bin(void);
void close_bin(void);
void configure_bin(void);
void reset_view(int);
void bin_event(int);
void commit_bin_pick(PartPtr);
void remember_bin_pick(PartPtr);
int can_pick_from_bin(void);
void bin_shortcut(void);
Bitmap far *part_icon(int);
int earlier_type(int, int);
int bin_input(WidgetPtr, int);
void draw_bin(WidgetPtr);

#endif
