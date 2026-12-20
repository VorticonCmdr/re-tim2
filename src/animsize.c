/* 448B:0000. The loader, renderer and bitmap scan use this table. */
#include "animcmd.h"

#define ANIM_LENGTH(name, words) words,
unsigned command_words[ANIM_COMMAND_COUNT] = { ANIM_COMMANDS(ANIM_LENGTH) };
#undef ANIM_LENGTH
