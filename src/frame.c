/* 1562:0767. End-of-frame audio, keyboard pause and region pool. */
#include "field.h"

extern int quit_requested, timer_paused;
extern char tim_name[];
void shutdown(int);
void ov66_20(char *);
int sound_state(int, int);
void event_2141(void);
int cd_state(int);
int ov63_3e(void);
int event_232d(int);
void cd_015c(int);
void mouse_04d8(int);
void mouse_053a(void);
void *calloc(unsigned, unsigned);
void free(void *);

void finish_frame(int update)
{
    int cursor;

    if (quit_requested)
        shutdown(1);
    if (scan_code == 0x1f && (modifiers & 2))
        ov66_20(tim_name);
    mouse_update(update, 0);
    if (level_number <= 5000 && ((buttons | other_buttons) & 2) &&
        sound_state(3000, -2))
        event_2141();
    if (cd_state(-2) && !ov63_3e() && !event_232d(0)) {
        cd_state(0);
        sound_state(0, 0);
        sound_state(1000, 0);
        sound_state(2000, 0);
        sound_state(3000, 0);
    }
    sound_0ac9();
    turn_074c();
    cd_015c(0);
    if (!modal_a && !modal_b && modifiers == 1 &&
        (key_code == 16 || key_code == 22)) {
        timer_paused = 1;
        cursor = cursor_mode(-4, 0);
        mouse_04d8(-1);
        if (key_code == 16)
            cursor_mode(42, -1);
        else
            cursor_mode(41, -1);
        key_down = 0;
        while (!key_down && !buttons && !other_buttons)
            poll_input();
        while (key_down || buttons || other_buttons)
            poll_input();
        timer_paused = 0;
        if (cursor == -2)
            mouse_053a();
        else
            cursor_mode(cursor, 0);
    }
}

int init_regions(int count)
{
    Region *r;
    int i;

    if (!free_regions && count) {
        region_pool = free_regions = r = calloc(sizeof(Region), count);
        for (i = 0; i < count - 1; r++, i++)
            r->next = r + 1;
    }
    return free_regions ? 1 : 0;
}

void close_regions(void)
{
    if (region_pool) {
        free(region_pool);
        region_pool = 0;
    }
}

void recycle_regions(void)
{
    Region *r;
    for (r = regions; r && r->next; r = r->next) {
    }
    if (r) {
        r->next = free_regions;
        free_regions = regions;
        regions = 0;
    }
}
