#ifndef TIM2_BEHAVE_H
#define TIM2_BEHAVE_H

#include "sim.h"
#include "sound.h"

/* In the register-level callbacks arguments are already on the stack.
   Let BCC choose the same near or far call as in the other modules. */
#define CALL(fn) ((void (*)(void))(fn))()
#define CURRENT ((PartPtr)(((unsigned long)_ES << 16) | _BX))

extern int part_mode, part_frames[], behavior_state[];
extern int effect_left, effect_right, effect_top, effect_bottom;
extern int text_color, text_mode;
void shift_left_long(void);
void shift_right_long(void);
void divide_long(void);
void video_25b7(int, int *, int *);
void video_4e33(void);
void video_4e8d(void);
void video_5196(void);
unsigned event_1a43(void);
void ov82_b6(PartPtr, int, int, int, int);
void ov82_ca(void);
void ov82_cf(void);
void ov82_101(void);
void *calloc(unsigned, unsigned);
PartPtr create_part(int);
PartPtr reuse_part(int);
void mark_rope(PartPtr, int);
void draw_sprite(PartPtr, int);
int part_angle(PartPtr, PartPtr);
int overlaps_part(PartPtr);
void update_rope(Rope *);
void insert_part(PartPtr, PartPtr *, int);
PartPtr copy_part(PartPtr);
void vertex_angles(PartPtr);
void mark_moving_part(PartPtr);
PartPtr belt_partner(PartPtr);
int rope_direction(Rope *, int, int);
PartPtr rope_partner(PartPtr, Rope *);
void set_velocity(PartPtr, int, int);
int can_pull(PartPtr, PartPtr);
void find_in_box(PartPtr, unsigned, int, int, int, int);
void find_on_line(PartPtr, unsigned, Edge *);
int between(int, int, int);
void limit_velocity(PartPtr);
void resolve_motion(PartPtr);
int load_font(char *);
void select_font(int);

/* Several callbacks read only some of the common arguments. Assembly
   also accesses arguments by their BP offsets and locals by byte offset. */
#pragma warn -par

/* Displacements from Part in parts.h for Borland's inline assembler.
   An ES:BX register pair can also be accessed as CURRENT in C. */
#define P_NEXT               0x00
#define P_NEXT_HI            0x02
#define P_PREV               0x04
#define P_PREV_HI            0x06
#define P_PREV_TOP           0x07
#define P_TYPE               0x08
#define P_FLAGS              0x0a
#define P_FLAGS_HI           0x0b
#define P_FLAGS2             0x0c
#define P_FLAGS2_HI          0x0d
#define P_FLAGS3             0x0e
#define P_FRAME              0x10
#define P_PREV_FRAME         0x12
#define P_OLD_FRAME          0x14
#define P_STATE              0x16
#define P_REDRAW             0x18
#define P_FIXED_X            0x1a
#define P_FIXED_X_HI         0x1c
#define P_FIXED_Y            0x1e
#define P_FIXED_Y_HI         0x20
#define P_X                  0x22
#define P_Y                  0x24
#define P_PREV_X             0x26
#define P_PREV_Y             0x28
#define P_OLD_X              0x2a
#define P_OLD_Y              0x2c
#define P_DRAW_X             0x2e
#define P_DRAW_Y             0x30
#define P_VX                 0x3a
#define P_VY                 0x3c
#define P_MASS               0x3e
#define P_FORCE              0x40
#define P_FORCE_HI           0x42
#define P_WIDTH              0x48
#define P_HEIGHT             0x4a
#define P_DEFAULT_W          0x54
#define P_DEFAULT_H          0x56
#define P_BELT               0x58
#define P_HUB_X              0x5a
#define P_HUB_Y              0x5b
#define P_RADIUS             0x5c
#define P_LINK               0x5e
#define P_LINK_HI            0x60
#define P_LINK2              0x62
#define P_LINK2_HI           0x64
#define P_SOCKET0            0x6e
#define P_SOCKET0_HI         0x70
#define P_SOCKET1            0x72
#define P_SOCKET1_HI         0x74
#define P_ROPE               0x76
#define P_ROPE2              0x78
#define P_ANCHOR             0x7a
#define P_ANCHOR_Y           0x7b
#define P_ANCHOR2            0x7c
#define P_CONTACT            0x82
#define P_CONTACT_Y          0x83
#define P_EFFECT_NEXT        0x8c
#define P_EFFECT_NEXT_HI     0x8e
#define P_SEPARATION_X       0x90
#define P_SEPARATION_Y       0x92
#define P_VERTEX_COUNT       0x96
#define P_STORAGE            0x98
#define P_NEIGHBOR           0x9a
#define P_NEIGHBOR_HI        0x9c
#define P_IMPACT_ANGLE       0xa0
#define P_EDGE               0xa2
#define P_SAVED_FRAME        0xa8
#define P_SAVED_STATE        0xaa
#define P_SPAN_A             0xae
#define P_SPAN_B             0xb4
#endif
