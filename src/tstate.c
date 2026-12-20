/* 444A:0000. String resources, shared line layout and text callbacks. */
#define DEFINE_TEXT_STATE
#include "tstate.h"

int table_limit = 0;
StringTable far *tables = 0;
int buffer_count = 0, buffer_slot = 0;
char *near_buffers = 0;
long text_reserved = 0;

/* 0010. The line pointers and the cached layout share one workspace. */
Text line_starts[TEXT_LINE_LIMIT] = {0};
TextBox last_box = {0};
TextLayout last_layout = {0};
char blank[2] = " ";

/* 0100. Each slot contains an ID and a complete copy of the style. */
StyleEntry styles[TEXT_STYLE_LIMIT] = {0};
int style_reserved = 0;
