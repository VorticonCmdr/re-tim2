/* 30FC:19D7. Save a screenshot as an uncompressed ILBM, including the
   lower portion of a split display. IFF integers are big-endian. */
#include "mstate.h"
extern unsigned char color_mask;
int open_output(char *, char *);
void close_output(int);
void write_byte(int, int);
void read_dac(void far *, int, int);
unsigned char get_pixel(int, int);
void pixels_to_planes(void far *, void far *, int);
void *malloc(unsigned);
void free(void *);
int ilbm_header(int);
int ilbm_palette(int);
int ilbm_body(int);
void iff_long(int, unsigned long);
void iff_word(int, unsigned);
void iff_byte(int, unsigned char);
void iff_write(int, const char far *, unsigned);

int save_ilbm(char *name)
{
    register int file, ok = 0;
    int draw, work, clip;

    if (!name) return ok;
    file = open_output(name, "wb");
    if (file) {
        draw = draw_page;
        work = work_page;
        clip = (signed char)port_enabled;
        draw_page = work_page;
        port_enabled = 0;
        ms_colors = color_mask == 255 ? 256 : 16;
        ms_planes = ms_colors == 256 ? 8 : 4;
        ms_height = screen_height + split_rows;
        ok = ilbm_header(file) && ilbm_palette(file) && ilbm_body(file);
        close_output(file);
        draw_page = draw;
        work_page = work;
        port_enabled = clip;
    }
    return ok;
}

int ilbm_header(int file)
{
    unsigned long size;
    size = ((unsigned long)screen_width * ms_height) >> 3;
    size *= ms_planes;
    size += ms_colors * 3;
    size += 48;
    iff_write(file, ms_form, 4);
    iff_long(file, size);
    iff_write(file, ms_ilbm, 4);
    iff_write(file, ms_bmhd, 4);
    iff_long(file, 20);
    iff_word(file, screen_width);
    iff_word(file, ms_height);
    iff_word(file, 0);
    iff_word(file, 0);
    iff_byte(file, ms_planes);
    iff_byte(file, 0);
    iff_byte(file, 0);
    iff_byte(file, 0);
    iff_word(file, 0);
    iff_word(file, 0x0101);
    iff_word(file, screen_width);
    iff_word(file, ms_height);
    return 1;
}

int ilbm_palette(int file)
{
    char rgb[768];
    unsigned i;
    read_dac(rgb, 0, ms_colors);
    iff_write(file, ms_cmap, 4);
    iff_long(file, ms_colors * 3);
    for (i = 0; i < ms_colors * 3; i++) rgb[i] <<= 2;
    iff_write(file, rgb, ms_colors * 3);
    return 1;
}

int ilbm_body(int file)
{
    unsigned long size;
    unsigned plane, stride;
    int x;
    char *line, *p;
    int y;

    stride = screen_width / 8 * ms_planes;
    plane = ((unsigned long)screen_width * ms_height) >> 3;
    size = (unsigned long)plane * ms_planes;
    iff_write(file, ms_body, 4);
    iff_long(file, size);
    line = malloc(screen_width * 2);
    if (!line) return 0;
    for (y = 0; y < ms_height; y++) {
        if (y == screen_height) work_page = draw_page = 0xa000;
        p = line;
        for (x = 0; x < screen_width; x++)
            *p++ = get_pixel(x, y < screen_height ? y : y - screen_height);
        pixels_to_planes(line, p, screen_width);
        iff_write(file, p, stride);
    }
    free(line);
    return 1;
}

void iff_long(int file, unsigned long value)
{
    write_byte((value >> 24) & 255, file);
    write_byte((value >> 16) & 255, file);
    write_byte((value >> 8) & 255, file);
    write_byte(value & 255, file);
}

void iff_word(int file, unsigned value)
{
    write_byte((value >> 8) & 255, file);
    write_byte(value & 255, file);
}

void iff_byte(int file, unsigned char value)
{
    write_byte(value & 255, file);
}

void iff_write(int file, const char far *data, unsigned count)
{
    while (count--) write_byte((unsigned char)*data++, file);
}
