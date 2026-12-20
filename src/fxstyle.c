/* 422B:0140. register_style inherits the other callbacks from the
   default style. Keep both draw relocations in one object. */
#include "text.h"

void draw_shadow(Box, Text, int, int);
void draw_highlight(Box, Text, int, int);

TextStyle shadow_style = {draw_shadow};
TextStyle highlight_style = {draw_highlight};
char style_padding[8] = {0};
