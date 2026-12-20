/* 30FC:0198. Driver setup and cursor frame selection. */
#include "mstate.h"

#define HIDDEN (-2)
#define KEYBOARD_MOUSE 1
#define ON_RELEASE 2
#define SINGLE_ONLY 4
#define COPY_PAGE 8
extern unsigned char mouse_ready, timer_ready, keyboard_ready;
extern unsigned cursor_priority;
extern int cursor_x, cursor_y;
int video_rows = 80;
static int in_mouse_callback = 0;

void start_mouse(void);
int video_3f2d(int);
int video_48f6(int);
unsigned long pixel_bytes(int, int);
void far *allocate(unsigned long, int, int);
void deallocate(void far *);
void install_mouse(void (*)(void));
void install_tick(void (*)(void), int);
Bitmap **read_frames(char *);
void free_frames(Bitmap **);
int count_frames(Bitmap **);
int reclaim_memory(void);
void close_mouse(void);
int load_cursors(char *, Point far *);
void mouse_callback(void);
void poll_buttons(void);
void paint_cursor(int);

int init_mouse(int flags, unsigned bytes)
{
    int i;
    close_mouse();
    if (!mouse_ready) start_mouse();
    if (!timer_ready && !video_3f2d(13)) return 0;
    if ((flags & KEYBOARD_MOUSE) && !keyboard_ready && !video_48f6(0)) return 0;
    if (!bytes) bytes = ms_capacity = pixel_bytes(64, 64);
    for (i = 0; i < 2; i++) {
        ms_page[i].background = allocate(bytes, 0, 0);
        ms_page[i].requested = HIDDEN;
        ms_page[i].drawn = HIDDEN;
        if (!ms_page[i].background) {
            close_mouse();
            return 0;
        }
    }
    install_mouse(mouse_callback);
    install_tick(poll_buttons, 12);
    ms_flags = flags;
    return 1;
}

void close_mouse(void)
{
    int i;
    load_cursors(0, 0);
    for (i = 0; i < 2; i++) {
        deallocate(ms_page[i].background);
        ms_page[i].background = 0;
    }
}

int load_cursors(char *name, Point far *hotspots)
{
    cursor_mode(HIDDEN, -1);
    if (ms_frames) {
        free_frames(ms_frames);
        ms_frames = 0;
    }
    if (!name) {
        ms_count = 0;
        ms_hotspots = 0;
        return 0;
    }
    if (!ms_frames && name)
        while ((ms_frames = read_frames(name)) == 0 && reclaim_memory()) ;
    ms_count = count_frames(ms_frames);
    ms_hotspots = hotspots;
    return ms_frames ? 1 : 0;
}

int cursor_mode(int frame, int priority)
{
    if (!ms_frames) return 0;
    if (frame == -4) {
        if (ms_hidden) return HIDDEN;
        return ms_selected;
    }
    if (frame == -3) frame = 0;
    if (frame == -1) frame = ms_selected;
    if (ms_count <= frame && frame != HIDDEN) return 0;
    if (frame != HIDDEN && pixel_bytes(ms_frames[frame]->width,
            ms_frames[frame]->height) > ms_capacity) return 0;
    if (priority >= cursor_priority) {
        ms_selected = frame;
        cursor_priority = priority;
    }
    if (priority == -1) {
        if (!ms_hidden) {
            ms_page[0].requested = frame;
            paint_cursor(0);
        }
        cursor_priority = 0;
        return 2;
    }
    if (ms_selected == frame) return 2;
    return 1;
}

int show_cursor(int reset)
{
    if (reset == -1) ms_hidden = 0;
    if (ms_hidden) ms_hidden--;
    if (!ms_hidden) {
        ms_page[0].requested = ms_selected;
        paint_cursor(0);
    }
    return !ms_hidden;
}

void hide_cursor(void)
{
    ms_hidden++;
    ms_page[0].requested = HIDDEN;
    paint_cursor(0);
}

void mouse_palette(void far *palette)
{
    ms_palette = palette;
}
