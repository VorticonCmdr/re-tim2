#ifndef TIM2_ESTATE_H
#define TIM2_ESTATE_H

/* 448C. Navigation and random_word share one far data segment. */
#define TAB_LIMIT 512
#define RANDOM_WORDS 56

#ifndef DEFINE_EVENT_STATE
extern int far tab_order[TAB_LIMIT];
extern unsigned far random_a, far random_b;
extern unsigned far random_table[RANDOM_WORDS];
#endif

#endif
