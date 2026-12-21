/* Overlay 71. Startup and main menu intro sequences. */
#include "intro.h"
#include "mstate.h"
#include "sound.h"

#define SIERRA_SOUND 1022
#define TITLE_SOUND 1000
#define SKIP_INPUT (((buttons | other_buttons) & 2) || key_down)

extern void far *black_palette;

void cd_pause(void);
int split_screen(int);
int read_screen(int);
int load_animation(char *);
void free_animation(int);
void copy_box(int, int, int, int);
void video_line(int, int, int, int);
void set_delay(int);
int driver_level(int, int);

static char sierra_palette[] = "SIERRA##.PAL";

#define SIERRA_COLORS(n) do { \
    sierra_palette[6] = '0' + (n) / 10; \
    sierra_palette[7] = '0' + (n) % 10; \
    free_palette(set_palette(load_palette(sierra_palette))); \
} while (0)

int sierra_intro(void)
{
    Rect bounds;
    int anim, delay, skip;
    register int palette, frame;

    cd_pause();
    set_palette(black_palette);
    hide_cursor();
    video_rows = split_screen(0);
    reset_clip();
    draw_page = page_base;
    pen_color = fill_color = 0;
    fill_style = 1;
    fill_box(0, 0, screen_width, screen_height);
    read_screen((int)"SIERRA.SCR");
    play_sound(SIERRA_SOUND, 0, 1, 1);
    process_sounds();
    anim = load_animation("SIERRA.ANM");
    frame = 1;
    palette = 13;
    delay = 20;
    SIERRA_COLORS(palette);
    while (!SKIP_INPUT) {
        poll_input();
        if (!sound_position(SIERRA_SOUND)) {
            draw_page = 0xa960;
            draw_anim(anim, frame, 0, 0, 0);
            work_page = draw_page;
            draw_page = 0xa753;
            anim_bounds(anim, frame, &bounds);
            if (bounds.x + bounds.w > screen_width)
                bounds.w = screen_width - bounds.x;
            if (bounds.y >= 0)
                copy_box(bounds.x, bounds.y, bounds.w, bounds.h);
            frame++;
        }
        if (!delay--) {
            delay = 3;
            if (++palette > 17) palette = 0;
            SIERRA_COLORS(palette);
        }
        process_sounds();
        set_delay(3);
        if (frame_end(anim, frame) == -1) break;
    }
    skip = SKIP_INPUT;
    while (SKIP_INPUT) {
        poll_input();
        set_delay(3);
    }
    if (modifiers == 7) skip = 0;
    free_animation(anim);
    halt_sound(SIERRA_SOUND);
    process_sounds();
    reset_stream();
    set_palette(black_palette);
    show_cursor(0);
    return skip;
}

int title_intro(void)
{
    void far *dark, far *medium, far *light;
    int anim, hold, skip;
    register int y, frame;

    hide_cursor();
    ensure_split_screen();
    draw_page = game_page;
    read_screen((int)"TITLE.SCR");
    dark = load_palette("TTLDARK.PAL");
    medium = load_palette("TTLMED.PAL");
    light = load_palette("TTLLITE.PAL");
    mouse_palette(dark);
    draw_page = 0xa000;
    port_bottom = video_rows;
    anim = load_animation("TITLE2.ANM");
    draw_anim(anim, 0, 0, 0, 0);
    free_animation(anim);
    port_bottom = screen_height;
    play_sound(TITLE_SOUND, 0, 0, 1);
    process_sounds();
    driver_level(TITLE_SOUND, 16);
    refresh_mouse();
    anim = load_animation("TITLE.ANM");
    frame = 1;
    hold = -1;
    while (!SKIP_INPUT) {
        poll_input();
        draw_page = game_page;
        draw_anim(anim, frame, 0, 0, 0);
        switch (frame_end(anim, frame++)) {
        case 2: mouse_palette(light); break;
        case 1: case 3: mouse_palette(medium); break;
        case 4: mouse_palette(dark); break;
        case 5:
            mouse_palette(light);
            driver_level(TITLE_SOUND, 32);
            break;
        }
        finish_frame(1);
        set_delay(3);
        if (frame_end(anim, frame) == -1) {
            frame--;
            if (hold == -1) {
                driver_level(TITLE_SOUND, 63);
                hold = 60;
            }
        }
        if (hold > 0 && !--hold) break;
    }
    skip = SKIP_INPUT;
    while (SKIP_INPUT) {
        poll_input();
        set_delay(3);
    }
    if (modifiers == 7) skip = 0;
    driver_level(TITLE_SOUND, 63);
    reset_stream();
    draw_page = page_base;
    pen_color = 0;
    for (y = 0; y < screen_height; y++) video_line(0, y, screen_width, y);
    draw_page = 0xa000;
    for (y = 0; y < video_rows; y++) video_line(0, y, screen_width, y);
    draw_page = page_base;
    set_palette(black_palette);
    free_palette(dark);
    free_palette(medium);
    free_palette(light);
    free_animation(anim);
    show_cursor(0);
    return skip;
}
