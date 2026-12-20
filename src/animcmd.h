#ifndef TIM2_ANIMCMD_H
#define TIM2_ANIMCMD_H

/* Disk opcode order. Each length includes the opcode word itself. */
#define ANIM_COMMANDS(X) \
    X(END_FRAME,     1) \
    X(END_ANIMATION, 1) \
    X(ANIM_BITMAP,   6) \
    X(ANIM_BOX,      7) \
    X(ANIM_LINE,     6) \
    X(ANIM_PLAY,     2) \
    X(ANIM_STOP,     2)

#define ANIM_OPCODE(name, words) name,
enum { ANIM_COMMANDS(ANIM_OPCODE) ANIM_COMMAND_COUNT };
#undef ANIM_OPCODE

#endif
