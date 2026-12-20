/* 33D1:1CDC. Fill missing drawing and measurement callbacks from the
   default style when registering a new style ID. */
#include "tstate.h"

int register_style(int id, TextStyle far *style)
{
    unsigned i;
    if (!id || !style) return 0;
    for (i = 0; i < TEXT_STYLE_LIMIT; i++)
        if (styles[i].id == id) return 0;
    for (i = 0; i < TEXT_STYLE_LIMIT; i++)
        if (!styles[i].id) break;
    if (i >= TEXT_STYLE_LIMIT) return 0;
    styles[i].id = id;
    styles[i].ops = *style;
#define INHERIT(field) if (!styles[i].ops.field) styles[i].ops.field = default_style.field
    INHERIT(draw);
    INHERIT(caret);
    INHERIT(char_width);
    INHERIT(char_height);
    INHERIT(width);
    INHERIT(height);
#undef INHERIT
    return 1;
}

int remove_style(int id)
{
    unsigned i;
    if (!id) return 0;
    for (i = 0; i < TEXT_STYLE_LIMIT; i++)
        if (styles[i].id == id) break;
    if (i >= TEXT_STYLE_LIMIT) return 0;
    styles[i].id = 0;
    return 1;
}

TextStyle far *find_style(int id)
{
    int i;
    if (id)
        for (i = 0; i < TEXT_STYLE_LIMIT; i++)
            if (styles[i].id == id) return &styles[i].ops;
    return &default_style;
}
