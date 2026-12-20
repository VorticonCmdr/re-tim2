/* 1436:00AF and 1436:03DA. Near handles and far resource pointers. */
typedef struct CursorPoint {
    int x, y;
} CursorPoint;

typedef struct Node {
    struct Node *next;
    char unknown[8];
} Node;

extern CursorPoint far cursor_points[];
extern void far *game_palette, far *logo_palette, far *black_palette;
extern int screen_width, screen_height, audio_a, audio_b;
extern char cd_letter;
extern int speed_rating, small_font, system_font;
extern int bitmap_flags, no_ems, ems_pages, handles_bmp, handles_anm;
extern unsigned char ems_available;
extern Node *pool_base, *pool_free, *pool_active;
extern int probing_cd, has_voice;
extern void far *audio_driver;

void open_resources(void);
void load_cd_data(char *);
void init_1358(int, int, int, int, int);
void init_strings(int, int);
void init_events(int, int, int);
void init_sound(void);
int grow_pool(int);
int open_video(int, int, char *);
void release_memory(int);
void exit(int);
void far *load_palette(char *);
void set_palette(void far *);
void video_48f6(int);
void video_5cd2(void);
void video_3f2d(int);
void timer_tick(void);
void install_tick(void (*callback)(void), int rate);
void string_table(unsigned, char *, int);
char far *get_string(unsigned);
int far_number(char far *);
char far *far_find(char far *, char);
void init_mouse(int, int);
void mouse_speed(int);
void mouse_position(int, int);
int cursor_mode(int, int);
void open_sound(int, int, char *, char *);
void sound_enable(int);
int get_directory(int, char far *);
char cd_drive(void);
int toupper(int);
void cd_015c(int);
void cd_0001(int, int);
int calibrate(void);
void sound_02b4(int);
int load_font(char *);
int load_bitmap(char *, int);
int load_animation(char *);
void ov51_39(void);
void config_step(int);
void ov50_6b(void);
void ov51_34(void);
void init_4de9(void);
int init_regions(int);
void ov67_98(int);
void *calloc(unsigned, unsigned);
char far *far_copy(char far *, const char far *);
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
    init_sound();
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
    for (i = 0; i < 50; i++) {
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
    sound_enable(1);
    get_directory(0, cwd);
    cd_letter = cd_drive();
    if (toupper((unsigned char)cwd[0]) != cd_letter) {
        cd_015c(3);
        cd_0001(0, 0);
    }
    speed_rating = calibrate();
    for (i = 1; i < 999; i++)
        sound_02b4(i);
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
    ov51_39();
    config_step(0);
    ov50_6b();
    ov51_34();
    init_4de9();
    init_regions(180);
    ov67_98(0);

    pool_active = 0;
    pool_free = node = calloc(20, sizeof(Node));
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

void ov50_66(void);
void ov54_39(void);
void ov53_57(void);
void close_00d8(void);
void clear_parts(void);
void clear_all(void);
void close_regions(void);
void free(void *);
void ov53_2f(int);
void free_bitmap(int);
void free_animation(int);
void free_font(int);
void free_palette(void far *);
void close_mouse(void);
void close_strings(void);
void close_1358(int);
void close_events(void);

void cleanup_game(void)
{
    ov50_66();
    ov50_66();
    ov54_39();
    ov53_57();
    close_00d8();
    clear_parts();
    clear_all();
    close_regions();
    if (pool_base)
        free(pool_base);
    ov53_2f(-1);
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
