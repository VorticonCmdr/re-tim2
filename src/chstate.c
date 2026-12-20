/* 4449:0000. The writer starts with no open chunks. */
#define DEFINE_CHUNK_STATE
#include "chstate.h"

unsigned chunk_depth = 0;
int has_children[CHUNK_LEVELS] = {0};
long payload_start[CHUNK_LEVELS] = {0};
