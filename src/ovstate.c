/* 422B:0180. Resident data shared with the overlays. Each overlay's
   block starts on a paragraph. The records within a block are packed. */
#include "iface.h"

/* Overlays 50, 51 and 52. */
TextBox control_box = {0};
char control_padding[8] = {0};
Widget tip_widget = {0};
char tip_widget_padding[8] = {0};
TextBox menu_box = {0};
char menu_padding[8] = {0};

/* 01F0. Overlay 53 scans to -1 to compare the order of two part
   types and to fill the inventory. Some IDs occur twice. */
int inventory_order[] = {
      0,   9,  68,  43,  59,  63,  87,  28,  44,   1,
    125,  83,  84,  48,  85,  56,  60,  82,  46,  47,
     97,  98,  57,  88, 106, 105, 104, 103, 102, 126,
    101,   2, 100,  99, 118, 119, 117,  63,  73,  53,
      4,  79, 109, 139,   3,  10,  76,   7,  23,  77,
     37,  27,  17, 108,  11,  25,  29,  30, 138,  45,
     78,  75,  18,  19,  36,  80,  70,  74,  22,  67,
    107,  62,  24,  51,  81, 137,  50,  26, 120,  21,
     38,  96,  91,  92,  93,  95,  94, 148,   6,  31,
      5,   8,  14,  86,  40,  89,  90,  16,  69,  39,
     64, 116,  13,  35,  58,  66,  52,  42,  12,  15,
     61,  54,  71, 136,  32,  33,  34,  65, 127, 121,
    122, 123, 124, 203, 205, 271, 280, 110, 141, 111,
    142, 112, 140, 113, 114, 143, 115, 128, 144, 145,
    129, 146, 147, 150, 151, 152, 153, 154, 155, 156,
    157, 158, 159, 160, 161, 162, 163, 164, 165, 166,
    167, 133, 134, 135, 130, 131, 132, 203, 168, 169,
    170, 171, 172, 173, 174, 175, 176, 177, 178, 179,
    180, 181, 182, 183, 184, 185, 186, 187, 188, 189,
    190, 191, 192, 193, 194, 195, 196, 197, 198, 199,
    200, 201, 202, 204, 205, 206, 207, 208, 209, 210,
    211, 212, 213, 214, 215, 216, 217, 218, 219, 220,
    221, 222, 223, 224, 225, 226, 227, 228, 229, 230,
    231, 232, 233, 234, 235, 236, 237, 238, 239, 240,
    241, 242, 243, 244, 245, 246, 247, 248, 249, 250,
    251, 252, 253, 254, 255, 256, 257, 258, 259, 260,
    261, 262, 263, 264, 265, 266, 267, 271, 268, 269,
    270, 272, 273, 274, 275, 276, 277, 278, 279, 280,
     -1
};

typedef struct InventorySlot {
    int type, count;
    Rect bounds;
} InventorySlot;
InventorySlot inventory_slots[10] = {{0}};
char inventory_padding[6] = {0};

/* 04A0. Overlay 55 uses byte indices for the DOS file list. */
unsigned char file_indices[256] = {0};
char file_path[80] = {0};

/* 05F0. Overlay 61 builds up to 16 choices from string group 11000. */
typedef struct PartChoice {
    int frame, value, label;
} PartChoice;
TextBox choice_box = {0};
PartChoice part_choices[16] = {{0}};
char choice_padding[8] = {0};

/* 0670. Overlay 65 reads and writes eight hints. The text begins
   six bytes into each 261-byte record. */
typedef struct Hint {
    int x, y, direction;
    char text[255];
} Hint;
int hint_count = 0;
Hint hints[8] = {{0}};
Widget hint_widgets[8] = {{0}};
char hint_padding[6] = {0};

/* 0FE0. Overlay 67 loads the player settings and puzzle progress
   from TIM.SAV. The last two words are at odd addresses. */
typedef struct Progress {
    char name[20], second_name[20];
    long id;
    unsigned count, current, group_start[7];
    unsigned char volume, music, effects;
    unsigned char status[250];
    unsigned option, render_flags;
} Progress;
Progress progress = {0};
char progress_padding[1] = {0};

/* 1120. Overlay 75 registers this widget with add_widget. */
Widget widget_75 = {0};

typedef char check_inventory_slot[sizeof(InventorySlot) == 12 ? 1 : -1];
typedef char check_part_choice[sizeof(PartChoice) == 6 ? 1 : -1];
typedef char check_hint[sizeof(Hint) == 261 ? 1 : -1];
typedef char check_progress[sizeof(Progress) == 319 ? 1 : -1];
