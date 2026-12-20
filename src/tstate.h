#ifndef TIM2_TSTATE_H
#define TIM2_TSTATE_H
#include "text.h"

/* 444A. Keep the table sizes and the limits used by 33D1 together. */
#define TEXT_LINE_LIMIT 50
#define TEXT_STYLE_LIMIT 25

typedef char check_text_style[sizeof(TextStyle) == 28 ? 1 : -1];

#ifndef DEFINE_TEXT_STATE
extern int far table_limit, far buffer_count, far buffer_slot;
extern StringTable far * far tables;
extern char * far near_buffers;
extern Text far line_starts[TEXT_LINE_LIMIT];
extern TextBox far last_box;
extern TextLayout far last_layout;
extern char far blank[2];
extern StyleEntry far styles[TEXT_STYLE_LIMIT];
extern TextStyle far default_style;
#endif

#endif
