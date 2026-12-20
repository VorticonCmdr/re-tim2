#ifndef TIM2_TEXT_H
#define TIM2_TEXT_H

typedef char far *Text;
typedef struct StringTable {
    Text data;
    Text far *lines;
    unsigned group;
    int handle, count, flags;
} StringTable;

int add_resource(char far *, void far *, unsigned, int (*)(int));
void remove_resource(int, int);
char *resource_name(int);
int init_strings(int, int);
void close_strings(void);
int string_table(unsigned, char *, int);
Text get_string(unsigned);
int load_font(char *);
void free_font(int);
int select_font(int);
int font_height(int);

typedef struct TextBox {
    int style, font, x, y, w, h;
    unsigned flags;
    int color;
    Text text;
    unsigned limit;
    int skip;
} TextBox;
typedef TextBox far *Box;
typedef struct TextLayout {
    Box box;
    int width, height, count;
    Text far *lines;
} TextLayout;
typedef struct TextRect {
    int x, y, w, h;
} TextRect;

typedef struct TextStyle {
    void (*draw)(Box, Text, int, int);
    void (*caret)(Box, Text, int);
    int (*char_width)(Box, unsigned char);
    int (*char_height)(Box, unsigned char);
    int (*width)(Box, Text);
    int (*height)(Box, Text);
    long reserved;
} TextStyle;
typedef struct StyleEntry {
    int id;
    TextStyle ops;
} StyleEntry;

typedef char check_string_table[sizeof(StringTable) == 16 ? 1 : -1];
typedef char check_text_box[sizeof(TextBox) == 24 ? 1 : -1];
typedef char check_text_layout[sizeof(TextLayout) == 14 ? 1 : -1];
typedef char check_style_entry[sizeof(StyleEntry) == 30 ? 1 : -1];

#define MULTILINE 0x0002
#define CENTER_X  0x0100
#define CENTER_Y  0x0200
#define ALIGN_RIGHT 0x0800
#define ALIGN_CENTER 0x1000

int register_style(int, TextStyle far *);
TextStyle far *find_style(int);
int caret_bounds(Box, Text, TextRect far *);
void default_text_draw(Box, Text, int, int);
void default_caret(Box, Text, int);
int default_char_width(Box, unsigned char);
int default_char_height(Box, unsigned char);
int default_width(Box, Text);
int default_height(Box, Text);
#endif
