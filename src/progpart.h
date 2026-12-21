#ifndef TIM2_PROGPART_H
#define TIM2_PROGPART_H

#include "parts.h"

/* 422B:0608. Each matching PROGPART.RES row supplies one choice. */
#define MAX_CHOICES 16
typedef struct PartChoice {
    int frame, preview_tag, label;
} PartChoice;

typedef char check_part_choice[sizeof(PartChoice) == 6 ? 1 : -1];

/* Type 87 keeps its material properties in the four-word block
   copied by copy_part. Mass is stored in the part itself. */
typedef struct Material {
    int density, bounce, friction, acceleration;
} Material;

void program_part(PartPtr);

#endif
