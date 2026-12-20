/* 444A:0000. String resources, shared line layout and text callbacks. */
#include "text.h"
int table_limit = 0;
StringTable far *tables = 0;
int buffer_count = 0, buffer_slot = 0;
char *near_buffers = 0;
long text_reserved = 0;
Text line_starts[50] = {0};
TextBox last_box = {0};
TextLayout last_layout = {0};
char blank[2] = " ";
StyleEntry styles[25] = {0};
int style_reserved = 0;
