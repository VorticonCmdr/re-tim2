/* 1436:0485. A zero argument only requests exit from the main loop. */
extern int quit_requested;
extern char *exit_text;
void overlay_shutdown(int);
void stop_cd(void);
void stop_sound(void);
void close_resources(void);
void stop_video(void);
void restore_video(void);
int printf(const char *, ...);
char *build_path(const char far *);
int remove_file(const char far *);
void release_memory(int);
void exit(int);

void shutdown(int now)
{
    if (!now) {
        quit_requested = 1;
        return;
    }
    overlay_shutdown(0);
    stop_cd();
    stop_sound();
    close_resources();
    stop_video();
    restore_video();
    printf(exit_text);
    remove_file(build_path("SIGNIN.RES"));
    remove_file(build_path("LANGUAGE.RES"));
    remove_file(build_path("DOSREQ.RES"));
    remove_file(build_path("TEMP.LEV"));
    release_memory(0);
    exit(0);
}

/* 1436:052A. Scan argv including argv[0]. */
extern int use_ems, memory_override, holiday;
int far_icmp(const char far *, const char far *);

void parse_args(int argc, char **argv)
{
    char *arg;

    while (argc-- && *argv) {
        arg = *argv++;
        if (!far_icmp(arg, "override"))
            memory_override = 1;
        else if (!far_icmp(arg, "noems"))
            use_ems = 0;
        else if (!far_icmp(arg, "holiday"))
            holiday = 1;
    }
}

/* 1436:0598. The callback also runs during startup calibration. */
extern unsigned elapsed_ticks, level_number;
extern int extra_tick, idle_ticks;
extern int timer_paused, timer_active, timed_ticks;
extern int timer_67eb, timer_67fd, timer_73b0, input_active;
extern volatile int delay_ticks;
extern int cursor_frame, cursor_wait;
extern char cursor_frames[];
int cursor_mode(int mode, int arg);
void select_cursor(int frame);

void timer_tick(void)
{
    int mode;
    if (elapsed_ticks == 0xffff)
        extra_tick = 70;
    else {
        elapsed_ticks++;
        if (!extra_tick--) {
            elapsed_ticks++;
            extra_tick = 70;
        }
    }
    if (!timer_paused) {
        if (timer_active && level_number < 5100 && timed_ticks)
            timed_ticks--;
        if (timer_67eb) timer_67eb--;
        if (timer_67fd) timer_67fd--;
        if (timer_73b0) timer_73b0--;
        if (delay_ticks) delay_ticks--;
        if (input_active)
            idle_ticks = 3600;
        else if (idle_ticks)
            idle_ticks--;
        mode = cursor_mode(-4, 0);
        if (mode > 0 && mode < 4 && !cursor_wait--) {
            cursor_frame++;
            if (cursor_frame >= 4)
                cursor_frame = 0;
            cursor_wait = 15;
            select_cursor(cursor_frames[cursor_frame]);
        }
    }
}

void set_delay(int ticks)
{
    while (delay_ticks) {
        /* Wait for the previous delay to expire. */
    }
    delay_ticks = ticks;
}

/* 1436:0686. The original loop copies uninitialized stack bytes for timing.
   Preserve its instruction sequence, including the periodic file access. */
void *fopen(const char *, const char *);
int fclose(void *);

int calibrate(void)
{
    char buffer[500];
    unsigned i, j;
    timer_active = 1;
    timed_ticks = 240;
    for (j = 0; j < 10000; j++) {
        if (j % 30 == 0)
            fclose(fopen("resource.001", "rb"));
        for (i = 0; i < sizeof(buffer); i++)
            buffer[i] = buffer[499-i];
    }
    timer_active = 0;
    return timed_ticks;
}

/* 1436:06F3 */
extern char path_buffer[], base_path[];
char far *far_copy(char far *, const char far *);
char far *far_append(char far *, const char far *);

char *build_path(const char far *name)
{
    far_copy(path_buffer, base_path);
    far_append(path_buffer, name);
    return path_buffer;
}

extern char config_path[], temp_path[];
char far *far_rfind(char far *, char);
int get_directory(int drive, char far *path);
int change_directory(const char far *);
char cd_drive(void);
int toupper(int);
void config_step(int);

void find_config(char **argv)
{
    char cwd[80];
    get_directory(0, cwd);
    far_copy(config_path, "?:RESOURCE.CFG");
    config_path[0] = cwd[0];
    if (argv[1] && !fclose(fopen(argv[1], "rb"))) {
        if (argv[1][1] == ':')
            far_copy(config_path, argv[1]);
        else
            far_copy(config_path + 2, argv[1]);
    }
    far_copy(base_path, cwd);
    far_append(base_path, "\\");
    if (cd_drive() == toupper((unsigned char)base_path[0])) {
        far_copy(base_path, config_path);
        if (far_rfind(base_path, '\\'))
            far_copy(far_rfind(base_path, '\\') + 1, 0);
        else
            far_copy(base_path + 2, "\\");
        if (cd_drive() == toupper((unsigned char)base_path[0]))
            far_copy(base_path, "C:\\");
    }
    far_copy(temp_path, build_path("TEMP.LEV"));
    if (fclose(fopen(config_path, "rb"))) {
        far_copy(cwd, argv[0]);
        far_copy(far_rfind(cwd, '\\'), 0);
        change_directory(cwd);
    }
    config_step(1);
}
