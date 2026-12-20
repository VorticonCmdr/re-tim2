#ifndef TIM2_CHSTATE_H
#define TIM2_CHSTATE_H

/* 4449 holds parallel arrays for the outer chunk and one nested chunk. */
#define CHUNK_LEVELS 2

#ifndef DEFINE_CHUNK_STATE
extern unsigned far chunk_depth;
extern int far has_children[CHUNK_LEVELS];
extern long far payload_start[CHUNK_LEVELS];
#endif

#endif
