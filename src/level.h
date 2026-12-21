#ifndef TIM2_LEVEL_H
#define TIM2_LEVEL_H
#include "parts.h"

/* Borland assigns overlay 69's resident slots in reverse declaration order. */
void advance_level(void);
void load_level(char *, int);
int save_level(char *);
int is_level(char *);
PartPtr numbered_part(int);
int part_number(PartPtr);
void setup_puzzle(void);
void setup_editor(void);
void read_level_text(void);

#endif
