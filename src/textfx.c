/* 1FAD:0006. Register the two embossed text styles. */
typedef struct TextStyle {
    int unknown00, font;
    char unknown04[10];
    unsigned char color;
} TextStyle;

extern unsigned char text_color, text_mode;
extern char far shadow_style[], far highlight_style[];
void register_style(int, void far *);
void select_font(int);
void draw_text(const char far *, int, int);

void init_text_styles(void)
{
    register_style(2, shadow_style);
    register_style(3, highlight_style);
}

#define DRAW_STYLE(shade) \
    select_font(style->font); \
    text_mode = 1; \
    text_color = shade; \
    draw_text(text, x - 1, y - 1); \
    text_color = 15; \
    draw_text(text, x + 1, y + 1); \
    text_color = style->color; \
    draw_text(text, x, y)

void draw_shadow(TextStyle far *style, const char far *text, int x, int y)
{
    DRAW_STYLE(6);
}

void draw_highlight(TextStyle far *style, const char far *text, int x, int y)
{
    DRAW_STYLE(14);
}

#undef DRAW_STYLE
