/* 1436:00AF and 1436:03DA. Near handles and far resource pointers. */
#include "progress.h"
#include "ems.h"
#include "partbin.h"
#include "files.h"
#include "config.h"
#include "sound.h"
#include "field.h"
#include "text.h"
#include "gameheap.h"
#include "panel.h"

extern Point far cursor_points[CURSOR_COUNT];
extern void far *game_palette, far *logo_palette, far *black_palette;
extern char cd_letter;
extern int speed_rating, small_font, system_font;
extern int bitmap_flags, handles_bmp, handles_anm;
extern int probing_cd, has_voice;
extern void far *audio_driver;

void open_resources(void);
void load_cd_data(char *);
void init_1358(int, int, int, int, int);
int init_events(unsigned, unsigned, unsigned);
void init_text_styles(void);
int grow_pool(int);
int open_video(int, int, char *);
void exit(int);
void far *load_palette(char *);
void set_palette(void far *);
void video_48f6(int);
void video_5cd2(void);
void video_3f2d(int);
void timer_tick(void);
int install_tick(void (*callback)(void), int rate);
int far_number(char far *);
char far *far_find(char far *, char);
int init_mouse(int, unsigned);
void mouse_speed(int);
int mouse_position(int, int);
int cursor_mode(int, int);
char cd_drive(void);
int toupper(int);
void cd_015c(int);
void cd_0001(int, int);
int calibrate(void);
int load_bitmap(char *, int);
int load_animation(char *);
void load_tooltips(void);
void config_step(int);
int load_dialog_resources(void);
void release_tooltips(void);
void init_holidays(void);
void *fopen(const char *, const char *);
int fclose(void *);

void init_game(void)
{
    char far *text;
    char cwd[80], voice[80];
    int i;
    Node *node;

    /* Clear Scroll Lock, Num Lock and Caps Lock in the BIOS keyboard flags. */
    *(unsigned char far *)0x417L &= 0x8f;
    open_resources();
    load_cd_data("CDROM.DAT");
    init_1358(640, 10, 640, 0, 0);
    init_strings(10, 4);
    init_events(5, 800, 0);
    init_text_styles();
    grow_pool(150);
    if (!open_video(13, 128, "vm.ovl")) {
        release_memory(0);
        exit(0);
    }
    game_palette = load_palette("tim.pal");
    logo_palette = load_palette("dynamix.pal");
    black_palette = load_palette("black.pal");
    set_palette(game_palette);
    video_48f6(0);
    video_5cd2();
    video_3f2d(13);
    install_tick(timer_tick, 4);

    string_table(50000U, "CURSOR.RES", 0);
    for (i = 0; i < CURSOR_COUNT; i++) {
        text = get_string(50001U + i);
        if (text && *text) {
            cursor_points[i].x = far_number(text);
            cursor_points[i].y = far_number(far_find(text, ',') + 1);
        }
    }
    string_table(50000U, 0, 0);
    init_mouse(1, 0);
    mouse_speed(3);
    mouse_position(screen_width / 2, screen_height / 2);
    cursor_mode(1, -1);
    open_sound(audio_a, audio_b, "sx.ovl", "tim2.sx");
    queue_enabled(1);
    get_directory(0, cwd);
    cd_letter = cd_drive();
    if (toupper((unsigned char)cwd[0]) != cd_letter) {
        cd_015c(3);
        cd_0001(0, 0);
    }
    speed_rating = calibrate();
    for (i = 1; i < 999; i++)
        load_sound(i);
    small_font = load_font("memofnt8.fnt");
    system_font = load_font("SYS12.FNT");
    bitmap_flags = 0;
    if (!no_ems && ems_available) {
        bitmap_flags = 1;
        if (ems_pages > 8)
            bitmap_flags |= 4;
    }
    handles_bmp = load_bitmap("handles.bmp", bitmap_flags);
    handles_anm = load_animation("handles.anm");
    load_tooltips();
    config_step(0);
    load_dialog_resources();
    release_tooltips();
    init_holidays();
    init_regions(180);
    load_progress(0);

    pool_active = 0;
    pool_free = node = game_calloc(20, sizeof(Node));
    pool_base = node;
    for (i = 19; i; i--) {
        node->next = node + 1;
        node++;
    }
    voice[0] = cd_letter;
    voice[1] = ':';
    far_copy(voice + 2, "PROFESOR.VOC");
    probing_cd = 1;
    has_voice = audio_driver && !fclose(fopen(voice, "rb"));
    probing_cd = 0;
}

void release_dialog_resources(void);
void clear_parts(void);
void clear_all(void);
int free_bitmap(int);
void free_animation(int);
void free_palette(void far *);
void close_mouse(void);
void close_1358(int);
void close_events(void);

void cleanup_game(void)
{
    release_dialog_resources();
    release_dialog_resources();
    hide_panel();
    close_bin();
    close_goal_bar();
    clear_parts();
    clear_all();
    close_regions();
    if (pool_base)
        game_free(pool_base);
    part_icon(-1);
    free_bitmap(handles_bmp);
    free_animation(handles_anm);
    free_font(small_font);
    free_font(system_font);
    free_palette(black_palette);
    free_palette(logo_palette);
    free_palette(game_palette);
    close_mouse();
    close_strings();
    close_1358(0);
    close_events();
}
