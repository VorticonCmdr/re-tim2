#ifndef TIM2_GAMEHEAP_H
#define TIM2_GAMEHEAP_H

/* 0000:127A, 12BF and 130C. The game checks near allocations against
   the stack limit. Borland's string library calls the CRT directly. */
void *game_malloc(unsigned);
void *game_calloc(unsigned, unsigned);
void game_free(void *);

#endif
