/* DS:04BA. Keep the index and descriptors together so BCC groups their
 * pointer fixups in the original 1 KiB data records. */
#include "devices.h"

int default_collide(PartPtr);
int collide_3(PartPtr);
int collide_4(PartPtr);
int collide_5(PartPtr);
int collide_6(PartPtr);
int collide_12(PartPtr);
int collide_15(PartPtr);
int collide_16(PartPtr);
int collide_19(PartPtr);
int collide_20(PartPtr);
int collide_21(PartPtr);
int collide_22(PartPtr);
int collide_25(PartPtr);
int collide_26(PartPtr);
int collide_31(PartPtr);
int collide_32(PartPtr);
int collide_33(PartPtr);
int collide_35(PartPtr);
int collide_37(PartPtr);
int collide_39(PartPtr);
int collide_42(PartPtr);
int collide_51(PartPtr);
int collide_53(PartPtr);
int collide_54(PartPtr);
int collide_55(PartPtr);
int collide_57(PartPtr);
int collide_59(PartPtr);
int collide_61(PartPtr);
int collide_64(PartPtr);
int collide_65(PartPtr);
int collide_70(PartPtr);
int collide_73(PartPtr);
int collide_74(PartPtr);
int collide_78(PartPtr);
int collide_79(PartPtr);
int collide_81(PartPtr);
int collide_88(PartPtr);
int collide_89(PartPtr);
int collide_97(PartPtr);
int collide_98(PartPtr);
int collide_109(PartPtr);
int collide_116(PartPtr);
int collide_117(PartPtr);
int collide_119(PartPtr);
int collide_136(PartPtr);
int collide_137(PartPtr);

void default_update(PartPtr);
void update_3(PartPtr);
void update_4(PartPtr);
void update_5(PartPtr);
void update_6(PartPtr);
void update_12(PartPtr);
void update_13(PartPtr);
void update_15(PartPtr);
void update_16(PartPtr);
void update_18(PartPtr);
void update_19(PartPtr);
void update_20(PartPtr);
void update_21(PartPtr);
void update_22(PartPtr);
void update_23(PartPtr);
void update_24(PartPtr);
void update_25(PartPtr);
void update_26(PartPtr);
void update_27(PartPtr);
void update_29(PartPtr);
void update_30(PartPtr);
void update_31(PartPtr);
void update_32(PartPtr);
void update_33(PartPtr);
void update_34(PartPtr);
void update_35(PartPtr);
void update_36(PartPtr);
void update_37(PartPtr);
void update_38(PartPtr);
void update_39(PartPtr);
void update_40(PartPtr);
void update_41(PartPtr);
void update_42(PartPtr);
void update_45(PartPtr);
void update_50(PartPtr);
void update_51(PartPtr);
void update_54(PartPtr);
void update_55(PartPtr);
void update_58(PartPtr);
void update_59(PartPtr);
void update_61(PartPtr);
void update_62(PartPtr);
void update_64(PartPtr);
void update_65(PartPtr);
void update_66(PartPtr);
void update_67(PartPtr);
void update_69(PartPtr);
void update_70(PartPtr);
void update_72(PartPtr);
void update_73(PartPtr);
void update_74(PartPtr);
void update_75(PartPtr);
void update_78(PartPtr);
void update_79(PartPtr);
void update_80(PartPtr);
void update_81(PartPtr);
void update_88(PartPtr);
void update_89(PartPtr);
void update_90(PartPtr);
void update_96(PartPtr);
void update_107(PartPtr);
void update_108(PartPtr);
void update_109(PartPtr);
void update_116(PartPtr);
void update_117(PartPtr);
void update_120(PartPtr);
void update_137(PartPtr);
void update_138(PartPtr);
void update_148(PartPtr);

void reset_3(PartPtr);
void reset_4(PartPtr);
void reset_5(PartPtr);
void reset_6(PartPtr);
void default_reset(PartPtr);
void reset_11(PartPtr);
void reset_12(PartPtr);
void reset_13(PartPtr);
void reset_15(PartPtr);
void reset_16(PartPtr);
void reset_17(PartPtr);
void reset_18(PartPtr);
void reset_19(PartPtr);
void reset_20(PartPtr);
void reset_21(PartPtr);
void reset_22(PartPtr);
void reset_23(PartPtr);
void reset_24(PartPtr);
void reset_25(PartPtr);
void reset_26(PartPtr);
void reset_27(PartPtr);
void reset_29(PartPtr);
void reset_31(PartPtr);
void reset_32(PartPtr);
void reset_33(PartPtr);
void reset_34(PartPtr);
void reset_35(PartPtr);
void reset_36(PartPtr);
void reset_37(PartPtr);
void reset_38(PartPtr);
void reset_39(PartPtr);
void reset_40(PartPtr);
void reset_42(PartPtr);
void reset_45(PartPtr);
void reset_47(PartPtr);
void reset_50(PartPtr);
void reset_51(PartPtr);
void reset_53(PartPtr);
void reset_54(PartPtr);
void reset_55(PartPtr);
void reset_57(PartPtr);
void reset_59(PartPtr);
void reset_61(PartPtr);
void reset_62(PartPtr);
void reset_66(PartPtr);
void reset_67(PartPtr);
void reset_70(PartPtr);
void reset_71(PartPtr);
void reset_72(PartPtr);
void reset_73(PartPtr);
void reset_74(PartPtr);
void reset_75(PartPtr);
void reset_78(PartPtr);
void reset_79(PartPtr);
void reset_80(PartPtr);
void reset_81(PartPtr);
void reset_88(PartPtr);
void reset_89(PartPtr);
void reset_90(PartPtr);
void reset_94(PartPtr);
void reset_96(PartPtr);
void reset_97(PartPtr);
void reset_98(PartPtr);
void reset_108(PartPtr);
void reset_109(PartPtr);
void reset_116(PartPtr);
void reset_117(PartPtr);
void reset_119(PartPtr);
void reset_120(PartPtr);
void reset_136(PartPtr);
void reset_137(PartPtr);
void reset_138(PartPtr);
void reset_148(PartPtr);

void default_flip(PartPtr, int);
void flip_3(PartPtr, int);
void flip_6(PartPtr, int);
void flip_12(PartPtr, int);
void flip_13(PartPtr, int);
void flip_16(PartPtr, int);
void flip_18(PartPtr, int);
void flip_19(PartPtr, int);
void flip_21(PartPtr, int);
void flip_23(PartPtr, int);
void flip_24(PartPtr, int);
void flip_25(PartPtr, int);
void flip_27(PartPtr, int);
void flip_30(PartPtr, int);
void flip_31(PartPtr, int);
void flip_35(PartPtr, int);
void flip_36(PartPtr, int);
void flip_37(PartPtr, int);
void flip_40(PartPtr, int);
void flip_42(PartPtr, int);
void flip_47(PartPtr, int);
void flip_50(PartPtr, int);
void flip_51(PartPtr, int);
void flip_53(PartPtr, int);
void flip_54(PartPtr, int);
void flip_57(PartPtr, int);
void flip_61(PartPtr, int);
void flip_62(PartPtr, int);
void flip_70(PartPtr, int);
void flip_73(PartPtr, int);
void flip_75(PartPtr, int);
void flip_81(PartPtr, int);
void flip_88(PartPtr, int);
void flip_89(PartPtr, int);
void flip_90(PartPtr, int);
void flip_94(PartPtr, int);
void flip_116(PartPtr, int);
void flip_117(PartPtr, int);
void flip_119(PartPtr, int);

void default_resize(PartPtr);
void resize_5(PartPtr);
void resize_97(PartPtr);
void resize_121(PartPtr);
void resize_127(PartPtr);

void default_pull(PartPtr, PartPtr, int, int, int, long);
void pull_3(PartPtr, PartPtr, int, int, int, long);
void pull_4(PartPtr, PartPtr, int, int, int, long);
void pull_11(PartPtr, PartPtr, int, int, int, long);
void pull_17(PartPtr, PartPtr, int, int, int, long);
void pull_22(PartPtr, PartPtr, int, int, int, long);
void pull_27(PartPtr, PartPtr, int, int, int, long);
void pull_29(PartPtr, PartPtr, int, int, int, long);
void pull_31(PartPtr, PartPtr, int, int, int, long);
void pull_72(PartPtr, PartPtr, int, int, int, long);
void pull_75(PartPtr, PartPtr, int, int, int, long);
void pull_79(PartPtr, PartPtr, int, int, int, long);
void pull_89(PartPtr, PartPtr, int, int, int, long);
void pull_90(PartPtr, PartPtr, int, int, int, long);
void pull_108(PartPtr, PartPtr, int, int, int, long);

void draw_sprite(PartPtr, int);
void draw_tiled_part(PartPtr, int);
void draw_belt(PartPtr, int);
void draw_rope(PartPtr, int);
void draw_11(PartPtr, int);
void draw_17(PartPtr, int);
void draw_30(PartPtr, int);
void draw_37(PartPtr, int);
void draw_71(PartPtr, int);
void draw_77(PartPtr, int);
void draw_108(PartPtr, int);
void draw_121(PartPtr, int);
void draw_127(PartPtr, int);
void draw_136(PartPtr, int);

int create_5(PartPtr);
int create_8(PartPtr);
int create_27(PartPtr);
int create_58(PartPtr);
int create_136(PartPtr);

/* Unused IDs generally share type 110. Some higher IDs select type 121. */
extern PartType descriptors[149];
#define TYPE(n) &descriptors[n]
PartType *part_types[PART_TYPE_COUNT] = {
    TYPE(  0), TYPE(  1), TYPE(  2), TYPE(  3), TYPE(  4), TYPE(  5),
    TYPE(  6), TYPE(  7), TYPE(  8), TYPE(  9), TYPE( 10), TYPE( 11),
    TYPE( 12), TYPE( 13), TYPE( 14), TYPE( 15), TYPE( 16), TYPE( 17),
    TYPE( 18), TYPE( 19), TYPE( 20), TYPE( 21), TYPE( 22), TYPE( 23),
    TYPE( 24), TYPE( 25), TYPE( 26), TYPE( 27), TYPE( 28), TYPE( 29),
    TYPE( 30), TYPE( 31), TYPE( 32), TYPE( 33), TYPE( 34), TYPE( 35),
    TYPE( 36), TYPE( 37), TYPE( 38), TYPE( 39), TYPE( 40), TYPE( 41),
    TYPE( 42), TYPE( 43), TYPE( 44), TYPE( 45), TYPE( 46), TYPE( 47),
    TYPE( 48), TYPE( 49), TYPE( 50), TYPE( 51), TYPE( 52), TYPE( 53),
    TYPE( 54), TYPE( 55), TYPE( 56), TYPE( 57), TYPE( 58), TYPE( 59),
    TYPE( 60), TYPE( 61), TYPE( 62), TYPE( 63), TYPE( 64), TYPE( 65),
    TYPE( 66), TYPE( 67), TYPE( 68), TYPE( 69), TYPE( 70), TYPE( 71),
    TYPE( 72), TYPE( 73), TYPE( 74), TYPE( 75), TYPE( 76), TYPE( 77),
    TYPE( 78), TYPE( 79), TYPE( 80), TYPE( 81), TYPE( 82), TYPE( 83),
    TYPE( 84), TYPE( 85), TYPE( 86), TYPE( 87), TYPE( 88), TYPE( 89),
    TYPE( 90), TYPE( 91), TYPE( 92), TYPE( 93), TYPE( 94), TYPE( 95),
    TYPE( 96), TYPE( 97), TYPE( 98), TYPE( 99), TYPE(100), TYPE(101),
    TYPE(102), TYPE(103), TYPE(104), TYPE(105), TYPE(106), TYPE(107),
    TYPE(108), TYPE(109), TYPE(110), TYPE(110), TYPE(110), TYPE(110),
    TYPE(110), TYPE(110), TYPE(116), TYPE(117), TYPE(118), TYPE(119),
    TYPE(120), TYPE(121), TYPE(122), TYPE(123), TYPE(124), TYPE(125),
    TYPE(126), TYPE(127), TYPE(110), TYPE(110), TYPE(110), TYPE(110),
    TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(136), TYPE(137),
    TYPE(138), TYPE(139), TYPE(110), TYPE(110), TYPE(110), TYPE(110),
    TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(148), TYPE(110),
    TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110),
    TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110),
    TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110),
    TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110),
    TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110),
    TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110),
    TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110),
    TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110),
    TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(121),
    TYPE(110), TYPE(121), TYPE(110), TYPE(110), TYPE(110), TYPE(110),
    TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110),
    TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110),
    TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110),
    TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110),
    TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110),
    TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110),
    TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110),
    TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110),
    TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110),
    TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(110),
    TYPE(110), TYPE(121), TYPE(110), TYPE(110), TYPE(110), TYPE(110),
    TYPE(110), TYPE(110), TYPE(110), TYPE(110), TYPE(121),
};
#undef TYPE

/* The part loader fills in the remaining fields from the PAR resources. */
PartType descriptors[149] = {
    /*   0 */ {
        default_collide, roll_ball, reset_ball, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x0000, 0x0000, 0x8008, {0, 0}
    },
    /*   1 */ {
        default_collide, default_update, rectangle_vertices, default_flip,
        resize_rectangle, default_pull, draw_tiled_part, 0,
        {4, 255}, 4, 0x4000, 0x0180, 0x2000, {32, 16}
    },
    /*   2 */ {
        default_collide, default_update, wall_vertices, flip_wall,
        resize_wall, default_pull, draw_sprite, init_wall,
        {4, 255}, 0, 0x4600, 0x0080, 0x0000, {32, 32}
    },
    /*   3 */ {
        collide_3, update_3, reset_3, flip_3,
        default_resize, pull_3, draw_sprite, 0,
        {4, 255}, 0, 0x4400, 0x000c, 0x0000, {0, 0}
    },
    /*   4 */ {
        collide_4, update_4, reset_4, default_flip,
        default_resize, pull_4, draw_sprite, 0,
        {3, 255}, 0, 0x0020, 0x0004, 0x8408, {0, 0}
    },
    /*   5 */ {
        collide_5, update_5, reset_5, default_flip,
        resize_5, default_pull, draw_sprite, create_5,
        {4, 255}, 0, 0x4000, 0x0081, 0x0000, {48, 16}
    },
    /*   6 */ {
        collide_6, update_6, reset_6, flip_6,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4400, 0x0801, 0x8000, {0, 0}
    },
    /*   7 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, init_two_anchors,
        {1, 255}, 0, 0x4000, 0x0004, 0x0008, {0, 0}
    },
    /*   8 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_belt, create_8,
        {0, 255}, 0, 0x4000, 0x0000, 0x0000, {0, 0}
    },
    /*   9 */ {
        default_collide, roll_ball, reset_ball, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x0000, 0x0000, 0x8008, {0, 0}
    },
    /*  10 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_rope, init_rope,
        {0, 255}, 0, 0x4000, 0x0000, 0x0000, {0, 0}
    },
    /*  11 */ {
        default_collide, default_update, reset_11, default_flip,
        default_resize, pull_11, draw_11, 0,
        {5, 2}, 0, 0x0020, 0x0004, 0x8008, {0, 0}
    },
    /*  12 */ {
        collide_12, update_12, reset_12, flip_12,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x0400, 0x8000, 0x8008, {0, 0}
    },
    /*  13 */ {
        default_collide, update_13, reset_13, flip_13,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x4400, 0x0001, 0x8000, {0, 0}
    },
    /*  14 */ {
        collide_gear, update_gear, reset_gear, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4000, 0x0001, 0x0000, {32, 32}
    },
    /*  15 */ {
        collide_15, update_15, reset_15, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4000, 0x0000, 0x8008, {0, 0}
    },
    /*  16 */ {
        collide_16, update_16, reset_16, flip_16,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4400, 0x0000, 0x8008, {0, 0}
    },
    /*  17 */ {
        default_collide, default_update, reset_17, default_flip,
        default_resize, pull_17, draw_17, 0,
        {6, 2}, 0, 0x0020, 0x0004, 0x8008, {0, 0}
    },
    /*  18 */ {
        default_collide, update_18, reset_18, flip_18,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4600, 0x0000, 0x800c, {0, 0}
    },
    /*  19 */ {
        collide_19, update_19, reset_19, flip_19,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x0420, 0x0000, 0x800c, {0, 0}
    },
    /*  20 */ {
        collide_20, update_20, reset_20, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x0000, 0x0000, 0x0008, {0, 0}
    },
    /*  21 */ {
        collide_21, update_21, reset_21, flip_21,
        default_resize, default_pull, draw_sprite, 0,
        {5, 255}, 0, 0x4200, 0x0000, 0x0002, {0, 0}
    },
    /*  22 */ {
        collide_22, update_22, reset_22, default_flip,
        default_resize, pull_22, draw_sprite, 0,
        {4, 255}, 0, 0x4000, 0x0004, 0x8008, {0, 0}
    },
    /*  23 */ {
        default_collide, update_23, reset_23, flip_23,
        default_resize, default_pull, draw_sprite, 0,
        {1, 255}, 0, 0x4200, 0x0004, 0x0008, {0, 0}
    },
    /*  24 */ {
        default_collide, update_24, reset_24, flip_24,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4400, 0x0000, 0x8009, {0, 0}
    },
    /*  25 */ {
        collide_25, update_25, reset_25, flip_25,
        default_resize, default_pull, draw_sprite, 0,
        {1, 255}, 0, 0x4400, 0x0000, 0x8008, {0, 0}
    },
    /*  26 */ {
        collide_26, update_26, reset_26, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {5, 255}, 0, 0x4000, 0x0001, 0x000a, {0, 0}
    },
    /*  27 */ {
        default_collide, update_27, reset_27, flip_27,
        default_resize, pull_27, draw_sprite, create_27,
        {4, 255}, 0, 0x4400, 0x0004, 0x8408, {0, 0}
    },
    /*  28 */ {
        default_collide, roll_small_ball, reset_ball, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x0000, 0x0000, 0x8008, {0, 0}
    },
    /*  29 */ {
        default_collide, update_29, reset_29, default_flip,
        default_resize, pull_29, draw_sprite, 0,
        {2, 255}, 0, 0x4000, 0x0004, 0x8008, {0, 0}
    },
    /*  30 */ {
        default_collide, update_30, default_reset, flip_30,
        default_resize, default_pull, draw_30, 0,
        {3, 255}, 0, 0x4400, 0x0000, 0x0008, {0, 0}
    },
    /*  31 */ {
        collide_31, update_31, reset_31, flip_31,
        default_resize, pull_31, draw_sprite, 0,
        {4, 255}, 0, 0x4400, 0x0805, 0x8008, {0, 0}
    },
    /*  32 */ {
        collide_32, update_32, reset_32, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x0000, 0x0000, 0x0008, {0, 0}
    },
    /*  33 */ {
        collide_33, update_33, reset_33, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x0400, 0x0000, 0x0008, {0, 0}
    },
    /*  34 */ {
        default_collide, update_34, reset_34, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4000, 0x0000, 0x8009, {0, 0}
    },
    /*  35 */ {
        collide_35, update_35, reset_35, flip_35,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x4400, 0x0000, 0x8008, {0, 0}
    },
    /*  36 */ {
        default_collide, update_36, reset_36, flip_36,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x0600, 0x0000, 0x800c, {0, 0}
    },
    /*  37 */ {
        collide_37, update_37, reset_37, flip_37,
        default_resize, default_pull, draw_37, 0,
        {4, 0}, 0, 0x4400, 0x0000, 0x8008, {0, 0}
    },
    /*  38 */ {
        default_collide, update_38, reset_38, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {5, 255}, 0, 0x4000, 0x0000, 0x000a, {0, 0}
    },
    /*  39 */ {
        collide_39, update_39, reset_39, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {5, 255}, 0, 0x4000, 0x0000, 0x0008, {0, 0}
    },
    /*  40 */ {
        default_collide, update_40, reset_40, flip_40,
        default_resize, default_pull, draw_sprite, 0,
        {2, 255}, 0, 0x4400, 0x0801, 0x8008, {0, 0}
    },
    /*  41 */ {
        default_collide, update_41, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {0, 255}, 0, 0x0000, 0x0000, 0x0008, {0, 0}
    },
    /*  42 */ {
        collide_42, update_42, reset_42, flip_42,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x0400, 0x8000, 0x8008, {0, 0}
    },
    /*  43 */ {
        default_collide, idle_animation, reset_ball, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x0000, 0x0000, 0x8008, {0, 0}
    },
    /*  44 */ {
        default_collide, roll_small_ball, reset_ball, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x0000, 0x0000, 0x8008, {0, 0}
    },
    /*  45 */ {
        default_collide, update_45, reset_45, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x0420, 0x0000, 0x800c, {0, 0}
    },
    /*  46 */ {
        default_collide, default_update, rectangle_vertices, default_flip,
        resize_rectangle, default_pull, draw_tiled_part, 0,
        {4, 255}, 4, 0x4000, 0x0180, 0x2000, {32, 16}
    },
    /*  47 */ {
        default_collide, default_update, reset_47, flip_47,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4600, 0x0000, 0x0000, {0, 0}
    },
    /*  48 */ {
        default_collide, default_update, rectangle_vertices, default_flip,
        resize_rectangle, default_pull, draw_tiled_part, 0,
        {4, 255}, 4, 0x4000, 0x0180, 0x2000, {32, 16}
    },
    /*  49 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, 0, init_anchor,
        {4, 255}, 0, 0x0000, 0x0004, 0x0008, {0, 0}
    },
    /*  50 */ {
        default_collide, update_50, reset_50, flip_50,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4400, 0x0801, 0x8009, {0, 0}
    },
    /*  51 */ {
        collide_51, update_51, reset_51, flip_51,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4400, 0x0000, 0x8009, {0, 0}
    },
    /*  52 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x0000, 0x0000, 0x8008, {0, 0}
    },
    /*  53 */ {
        collide_53, default_update, reset_53, flip_53,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4600, 0x0000, 0x0008, {0, 0}
    },
    /*  54 */ {
        collide_54, update_54, reset_54, flip_54,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x0420, 0x8000, 0x8408, {0, 0}
    },
    /*  55 */ {
        collide_55, update_55, reset_55, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4000, 0x0000, 0x8008, {0, 0}
    },
    /*  56 */ {
        default_collide, default_update, rectangle_vertices, default_flip,
        resize_rectangle, default_pull, draw_tiled_part, 0,
        {4, 255}, 4, 0x4000, 0x0180, 0x2000, {32, 16}
    },
    /*  57 */ {
        collide_57, default_update, reset_57, flip_57,
        default_resize, default_pull, draw_sprite, 0,
        {1, 255}, 0, 0x4e00, 0x0000, 0x0000, {0, 0}
    },
    /*  58 */ {
        default_collide, update_58, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, create_58,
        {5, 255}, 0, 0x4000, 0x0000, 0x8408, {0, 0}
    },
    /*  59 */ {
        collide_59, update_59, reset_59, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x0000, 0x0000, 0x8008, {0, 0}
    },
    /*  60 */ {
        default_collide, default_update, rectangle_vertices, default_flip,
        resize_rectangle, default_pull, draw_tiled_part, 0,
        {4, 255}, 4, 0x4000, 0x0180, 0x2000, {32, 16}
    },
    /*  61 */ {
        collide_61, update_61, reset_61, flip_61,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4400, 0x0000, 0x8000, {0, 0}
    },
    /*  62 */ {
        default_collide, update_62, reset_62, flip_62,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x0420, 0x0000, 0x8008, {0, 0}
    },
    /*  63 */ {
        default_collide, damp_velocity, reset_ball, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x0000, 0x0000, 0x8408, {0, 0}
    },
    /*  64 */ {
        collide_64, update_64, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4000, 0x0000, 0x0008, {0, 0}
    },
    /*  65 */ {
        collide_65, update_65, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x0000, 0x0000, 0x8008, {0, 0}
    },
    /*  66 */ {
        default_collide, update_66, reset_66, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {5, 255}, 0, 0x4000, 0x0000, 0x8008, {0, 0}
    },
    /*  67 */ {
        default_collide, update_67, reset_67, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4000, 0x0000, 0x8009, {0, 0}
    },
    /*  68 */ {
        default_collide, roll_ball, reset_ball, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x0000, 0x0000, 0x8008, {0, 0}
    },
    /*  69 */ {
        default_collide, update_69, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4000, 0x0000, 0x8000, {0, 0}
    },
    /*  70 */ {
        collide_70, update_70, reset_70, flip_70,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x0600, 0x0000, 0x800c, {0, 0}
    },
    /*  71 */ {
        default_collide, default_update, reset_71, default_flip,
        default_resize, default_pull, draw_71, 0,
        {4, 0}, 0, 0x4000, 0x0000, 0x0400, {0, 0}
    },
    /*  72 */ {
        default_collide, update_72, reset_72, default_flip,
        default_resize, pull_72, draw_sprite, 0,
        {0, 255}, 0, 0x0000, 0x0000, 0x0008, {0, 0}
    },
    /*  73 */ {
        collide_73, update_73, reset_73, flip_73,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4400, 0x0000, 0x8000, {0, 0}
    },
    /*  74 */ {
        collide_74, update_74, reset_74, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x0000, 0x0000, 0x8008, {0, 0}
    },
    /*  75 */ {
        default_collide, update_75, reset_75, flip_75,
        default_resize, pull_75, draw_sprite, 0,
        {1, 255}, 0, 0x4400, 0x0004, 0x8008, {0, 0}
    },
    /*  76 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_rope, init_rope,
        {0, 255}, 0, 0x4000, 0x0000, 0x0000, {0, 0}
    },
    /*  77 */ {
        collide_37, update_37, reset_37, flip_37,
        default_resize, default_pull, draw_77, 0,
        {4, 0}, 0, 0x4400, 0x0000, 0x8008, {0, 0}
    },
    /*  78 */ {
        collide_78, update_78, reset_78, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x4000, 0x0000, 0x8008, {0, 0}
    },
    /*  79 */ {
        collide_79, update_79, reset_79, default_flip,
        default_resize, pull_79, draw_sprite, 0,
        {2, 255}, 0, 0x0020, 0x0004, 0x800c, {0, 0}
    },
    /*  80 */ {
        default_collide, update_80, reset_80, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x0000, 0x0000, 0x840c, {0, 0}
    },
    /*  81 */ {
        collide_81, update_81, reset_81, flip_81,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4400, 0x0000, 0x8409, {0, 0}
    },
    /*  82 */ {
        default_collide, default_update, rectangle_vertices, default_flip,
        resize_rectangle, default_pull, draw_tiled_part, 0,
        {4, 255}, 4, 0x4000, 0x0180, 0x2000, {32, 16}
    },
    /*  83 */ {
        default_collide, default_update, rectangle_vertices, default_flip,
        resize_rectangle, default_pull, draw_tiled_part, 0,
        {4, 255}, 4, 0x4000, 0x0180, 0x2000, {32, 16}
    },
    /*  84 */ {
        default_collide, default_update, rectangle_vertices, default_flip,
        resize_rectangle, default_pull, draw_tiled_part, 0,
        {4, 255}, 4, 0x4000, 0x0180, 0x2000, {32, 16}
    },
    /*  85 */ {
        default_collide, default_update, rectangle_vertices, default_flip,
        resize_rectangle, default_pull, draw_tiled_part, 0,
        {4, 255}, 4, 0x4000, 0x0180, 0x2000, {32, 16}
    },
    /*  86 */ {
        collide_gear, update_gear, reset_gear, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4000, 0x0001, 0x0000, {16, 16}
    },
    /*  87 */ {
        default_collide, roll_material, reset_material, default_flip,
        default_resize, default_pull, draw_sprite, init_material,
        {3, 255}, 0, 0x0000, 0x0000, 0x8408, {0, 0}
    },
    /*  88 */ {
        collide_88, update_88, reset_88, flip_88,
        default_resize, default_pull, draw_sprite, 0,
        {1, 255}, 0, 0x4e00, 0x0000, 0x0000, {0, 0}
    },
    /*  89 */ {
        collide_89, update_89, reset_89, flip_89,
        default_resize, pull_89, draw_sprite, 0,
        {3, 255}, 0, 0x4600, 0x0805, 0x0008, {0, 0}
    },
    /*  90 */ {
        default_collide, update_90, reset_90, flip_90,
        default_resize, pull_90, draw_sprite, 0,
        {3, 255}, 0, 0x4200, 0x0005, 0x0008, {0, 0}
    },
    /*  91 */ {
        default_collide, update_laser, reset_laser, flip_laser,
        default_resize, default_pull, draw_laser, init_laser,
        {3, 255}, 0, 0x4600, 0x0000, 0x8009, {0, 0}
    },
    /*  92 */ {
        default_collide, update_laser, reset_laser, flip_laser,
        default_resize, default_pull, draw_laser, init_laser,
        {3, 255}, 0, 0x4600, 0x0000, 0x8009, {0, 0}
    },
    /*  93 */ {
        default_collide, update_laser, reset_laser, flip_laser,
        default_resize, default_pull, draw_laser, init_laser,
        {3, 255}, 0, 0x4600, 0x0000, 0x8009, {0, 0}
    },
    /*  94 */ {
        default_collide, default_update, reset_94, flip_94,
        default_resize, default_pull, draw_sprite, 0,
        {5, 255}, 0, 0x4600, 0x0000, 0x0008, {0, 0}
    },
    /*  95 */ {
        default_collide, update_mixer, reset_mixer, flip_mixer,
        default_resize, default_pull, draw_laser, init_laser,
        {3, 255}, 0, 0x4600, 0x0000, 0x0008, {0, 0}
    },
    /*  96 */ {
        default_collide, update_96, reset_96, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {5, 255}, 0, 0x4000, 0x0000, 0x040a, {0, 0}
    },
    /*  97 */ {
        collide_97, default_update, reset_97, default_flip,
        resize_97, default_pull, draw_tiled_part, 0,
        {1, 255}, 8, 0x4800, 0x0180, 0x0000, {48, 38}
    },
    /*  98 */ {
        collide_98, default_update, reset_98, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {1, 255}, 0, 0x4800, 0x0000, 0x0000, {80, 80}
    },
    /*  99 */ {
        default_collide, default_update, wall_vertices, flip_wall,
        resize_wall, default_pull, draw_sprite, init_wall,
        {4, 255}, 0, 0x4600, 0x0080, 0x0000, {32, 32}
    },
    /* 100 */ {
        default_collide, default_update, wall_vertices, flip_wall,
        resize_wall, default_pull, draw_sprite, init_wall,
        {4, 255}, 0, 0x4600, 0x0080, 0x0000, {32, 32}
    },
    /* 101 */ {
        default_collide, default_update, wall_vertices, flip_wall,
        resize_wall, default_pull, draw_sprite, init_wall,
        {4, 255}, 0, 0x4600, 0x0080, 0x0000, {32, 32}
    },
    /* 102 */ {
        default_collide, default_update, wall_vertices, flip_wall,
        resize_wall, default_pull, draw_sprite, init_wall,
        {4, 255}, 0, 0x4600, 0x0080, 0x0000, {32, 32}
    },
    /* 103 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4000, 0x0000, 0x0000, {0, 0}
    },
    /* 104 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4000, 0x0000, 0x0000, {0, 0}
    },
    /* 105 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4000, 0x0000, 0x0000, {0, 0}
    },
    /* 106 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4000, 0x0000, 0x0000, {0, 0}
    },
    /* 107 */ {
        default_collide, update_107, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4000, 0x0000, 0x8009, {0, 0}
    },
    /* 108 */ {
        default_collide, update_108, reset_108, default_flip,
        default_resize, pull_108, draw_108, 0,
        {6, 2}, 0, 0x0020, 0x0004, 0x8408, {0, 0}
    },
    /* 109 */ {
        collide_109, update_109, reset_109, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x0400, 0x0000, 0x8008, {0, 0}
    },
    /* 110 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {7, 255}, 0, 0x4600, 0x0000, 0x1008, {0, 0}
    },
    /* 111 */ {
        default_collide, default_update, default_reset, default_flip,
        resize_121, default_pull, draw_121, 0,
        {6, 255}, 0, 0x4000, 0x0180, 0x1000, {64, 64}
    },
    /* 112 */ {
        default_collide, default_update, default_reset, default_flip,
        resize_121, default_pull, draw_121, 0,
        {6, 255}, 0, 0x4000, 0x0180, 0x1000, {64, 64}
    },
    /* 113 */ {
        default_collide, default_update, default_reset, default_flip,
        resize_121, default_pull, draw_121, 0,
        {6, 255}, 0, 0x4000, 0x0180, 0x1000, {64, 64}
    },
    /* 114 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {7, 255}, 0, 0x4600, 0x0000, 0x1008, {0, 0}
    },
    /* 115 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {6, 255}, 0, 0x4000, 0x0000, 0x1008, {0, 0}
    },
    /* 116 */ {
        collide_116, update_116, reset_116, flip_116,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4400, 0x0000, 0x0008, {0, 0}
    },
    /* 117 */ {
        collide_117, update_117, reset_117, flip_117,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x4600, 0x0000, 0x8008, {0, 0}
    },
    /* 118 */ {
        default_collide, default_update, inset_vertices, default_flip,
        resize_rectangle, default_pull, draw_tiled_part, 0,
        {4, 255}, 4, 0x4200, 0x0180, 0x2000, {32, 32}
    },
    /* 119 */ {
        collide_119, default_update, reset_119, flip_119,
        default_resize, default_pull, draw_sprite, 0,
        {4, 255}, 0, 0x4600, 0x0000, 0x8000, {0, 0}
    },
    /* 120 */ {
        default_collide, update_120, reset_120, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {5, 255}, 0, 0x4000, 0x0000, 0x000a, {0, 0}
    },
    /* 121 */ {
        default_collide, default_update, default_reset, default_flip,
        resize_121, default_pull, draw_121, 0,
        {8, 255}, 0, 0x4000, 0x0180, 0x1080, {64, 64}
    },
    /* 122 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_121, 0,
        {8, 255}, 0, 0x4000, 0x0180, 0x1080, {96, 80}
    },
    /* 123 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_121, 0,
        {8, 255}, 0, 0x4000, 0x0180, 0x1080, {64, 64}
    },
    /* 124 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_121, 0,
        {8, 255}, 0, 0x4000, 0x0180, 0x1080, {80, 48}
    },
    /* 125 */ {
        default_collide, default_update, rectangle_vertices, default_flip,
        resize_rectangle, default_pull, draw_tiled_part, 0,
        {4, 255}, 4, 0x4000, 0x0180, 0x2000, {32, 16}
    },
    /* 126 */ {
        default_collide, default_update, wall_vertices, flip_wall,
        resize_wall, default_pull, draw_sprite, init_wall,
        {4, 255}, 0, 0x4600, 0x0080, 0x0000, {32, 32}
    },
    /* 127 */ {
        default_collide, default_update, default_reset, default_flip,
        resize_127, default_pull, draw_127, 0,
        {8, 255}, 0, 0x4000, 0x0180, 0x1480, {48, 48}
    },
    /* 128 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {6, 255}, 0, 0x4400, 0x0000, 0x1008, {0, 0}
    },
    /* 129 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {6, 255}, 0, 0x4400, 0x0000, 0x1008, {0, 0}
    },
    /* 130 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {6, 255}, 0, 0x4400, 0x0000, 0x1008, {0, 0}
    },
    /* 131 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {6, 255}, 0, 0x4400, 0x0000, 0x1008, {0, 0}
    },
    /* 132 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {6, 255}, 0, 0x4400, 0x0000, 0x1008, {0, 0}
    },
    /* 133 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {6, 255}, 0, 0x4400, 0x0000, 0x1008, {0, 0}
    },
    /* 134 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {6, 255}, 0, 0x4000, 0x0000, 0x1008, {0, 0}
    },
    /* 135 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {6, 255}, 0, 0x4000, 0x0000, 0x1008, {0, 0}
    },
    /* 136 */ {
        collide_136, default_update, reset_136, default_flip,
        default_resize, default_pull, draw_136, create_136,
        {6, 255}, 0, 0x4000, 0x0000, 0x8408, {0, 0}
    },
    /* 137 */ {
        collide_137, update_137, reset_137, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {6, 255}, 0, 0x4400, 0x0000, 0x8408, {0, 0}
    },
    /* 138 */ {
        default_collide, update_138, reset_138, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {3, 255}, 0, 0x0020, 0x0000, 0x800c, {0, 0}
    },
    /* 139 */ {
        collide_3, update_3, reset_3, flip_3,
        default_resize, pull_3, draw_sprite, 0,
        {4, 255}, 0, 0x4400, 0x000c, 0x0000, {0, 0}
    },
    /* 140 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {6, 255}, 0, 0x4400, 0x0000, 0x1008, {0, 0}
    },
    /* 141 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {6, 255}, 0, 0x4400, 0x0000, 0x1008, {0, 0}
    },
    /* 142 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {6, 255}, 0, 0x4400, 0x0000, 0x1008, {0, 0}
    },
    /* 143 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {6, 255}, 0, 0x4600, 0x0000, 0x1008, {0, 0}
    },
    /* 144 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {6, 255}, 0, 0x4400, 0x0000, 0x1008, {0, 0}
    },
    /* 145 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {6, 255}, 0, 0x4400, 0x0000, 0x1008, {0, 0}
    },
    /* 146 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {6, 255}, 0, 0x4400, 0x0000, 0x1008, {0, 0}
    },
    /* 147 */ {
        default_collide, default_update, default_reset, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {6, 255}, 0, 0x4400, 0x0000, 0x1008, {0, 0}
    },
    /* 148 */ {
        default_collide, update_148, reset_148, default_flip,
        default_resize, default_pull, draw_sprite, 0,
        {5, 255}, 0, 0x4000, 0x0000, 0x8008, {0, 0}
    },
};

unsigned level_number = 5000;
