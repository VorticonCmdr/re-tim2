/* Overlay 73. Player sign-in, save selection and profile creation. */
#include "signin.h"
#include "progress.h"
#include "files.h"
#include "backdrop.h"
#include "help.h"
#include "sound.h"

#define SIGNIN_GROUP 25000
#define SIGNIN_BOX 25001
#define PLAYER_LIST 25002
#define NAME_EDIT 25003
#define SCROLL_UP 25005
#define SCROLL_DOWN 25006
#define ACCEPT 25007
#define SIGNIN_HELP 25010
#define CANCEL_ID 65124U
#define NAMES 12000

extern char signin_path[PATH_SIZE], signin_name[20];
extern unsigned signin_control;
extern FileList signin_files;
extern int signin_count, signin_rows, signin_capacity, signin_first, signin_index;
extern TextBox signin_box;
extern int signin_top, signin_height, signin_done;
extern int tutorial_started, idle_ticks, idle_exit, two_player, dialog_fonts[];

void *fopen(const char *, const char *);
int fclose(void *);
int open_output(char *, char *);
int close_output(int);
unsigned write_string(int, const char far *, unsigned);
char *build_path(const char far *);
unsigned far_length(const char far *);
Text far_copy_n(Text, const char far *, unsigned);
int far_icmp(const char far *, const char far *);
void select_default_cursor(void);
void update_mouse_bounds(int);
void close_dialog(int, int, WidgetPtr);
int layout_text(Box, TextLayout far *, int);
void draw_text_box(Box);
int text_height(Box, Text);
void set_default_widget(int);
void run_dialog(int *, void (*)(unsigned), int);

char signin_file[] = "SIGNIN.RES";

/* 0000. The tab order follows the filename at odd address DS:3A7B. */
int open_signin(void)
{
    int order[] = {SIGNIN_HELP, ACCEPT, SCROLL_DOWN, SCROLL_UP, NAME_EDIT, PLAYER_LIST, 0};

    if (fclose(fopen(build_path(signin_file), "wb"))) return 0;
    free_file_list();
    signin_files = list_files(0, build_path("TIM*.SAV"), SORT_NAME | 8);
    if (!signin_files) {
        free_file_list();
        return 0;
    }
    if (!load_interface("SIGNIN.ITF", 0)) return 0;
    open_backdrop(SIGNIN_BOX, "sign_in.bmp", 2);
    poll_input();
    widget_order(ACCEPT, ACCEPT, order);
    signin_count = 0;
    signin_first = 0;
    signin_index = 0;
    signin_done = 0;
    list_players();

    enable_widget(SCROLL_UP, DISABLED);
    enable_widget(SCROLL_DOWN, DISABLED);
    find_widget(SIGNIN_BOX)->bounds.w -= 25;
    find_widget(ACCEPT)->bounds.x -= 12;
    find_widget(SIGNIN_HELP)->bounds.x -= 12;
    set_edit_text(NAME_EDIT, signin_name, sizeof(signin_name));
    bind_widget(PLAYER_LIST, player_input, draw_players);
    far_copy(signin_name, get_string(signin_index + NAMES + 1));
    draw_players(find_widget(PLAYER_LIST));
    set_widget_dirty(NAME_EDIT, 0, 2);
    if (!modal_a && !modal_b) position_caret(NAME_EDIT, 20, 0);
    enable_widget(SIGNIN_HELP, 0x8000);
    recycle_regions();
    draw_field(0);
    two_player = 0;
    return 1;
}

/* 01C7. Write a string table and compact the corresponding save paths in place. */
void list_players(void)
{
    Text name, last;
    int file;
    char path[PATH_SIZE];
    register int i = 0;

    last = last_player();
    if ((file = open_output(build_path(signin_file), "wt")) != 0) {
        while (signin_files[i]) {
            far_copy(path, build_path(signin_files[i]));
            i++;
            if ((name = read_player_name(path)) != 0) {
                write_string(file, name, far_length(name));
                write_string(file, "\n", 1);
                signin_files[signin_count] = signin_files[i - 1];
                signin_count++;
                /* The original remembers the index before compaction. */
                if (!far_icmp(last, name)) signin_index = i - 1;
            }
        }
        close_output(file);
        string_table(NAMES, build_path(signin_file), 0);
        set_widget_dirty(PLAYER_LIST, 0, 2);
    }
}

/* Both acceptance paths search the one-based string table inline. */
#define FIND_PLAYER() do {                                             \
    i = 1;                                                             \
    match = 0;                                                         \
    while ((name = get_string(i + NAMES)) != 0) {                     \
        if (!far_icmp(name, signin_name)) {                            \
            far_copy(path, build_path(signin_files[i - 1]));           \
            match = path;                                              \
            break;                                                     \
        }                                                              \
        i++;                                                           \
    }                                                                  \
} while (0)

/* 0304 */
void signin_event(unsigned id)
{
    Text name;
    char path[PATH_SIZE];
    register int i;
    register char *match = 0;

    switch (id) {
    case SCROLL_UP:
        if (signin_first) {
            signin_first--;
            set_widget_dirty(PLAYER_LIST, 0, 2);
        }
        break;
    case SCROLL_DOWN:
        if (signin_count - signin_capacity > signin_first) {
            signin_first++;
            set_widget_dirty(PLAYER_LIST, 0, 2);
        }
        break;
    case CANCEL_ID:
        signin_name[0] = 0;
        signin_index = 0;
        capture = 0;
        /* Fall through to load the first save on timeout. */
    case PLAYER_LIST:
    case ACCEPT:
        set_default_widget(id);
        if (!signin_name[0] && signin_index != -1) {
            far_copy(path, build_path(signin_files[signin_index]));
            load_progress(path);
            remember_player();
            sound_id = 1000;
            play_sound(sound_id, 0, 0, 1);
            signin_done = 1;
        } else if (signin_name[0]) {
            FIND_PLAYER();
            if (match) {
                load_progress(match);
                remember_player();
                sound_id = 1000;
                play_sound(sound_id, 0, 0, 1);
                signin_done = 1;
            } else {
                update_mouse_bounds(0);
                if (show_dialog(0, 31174, 31114, 31115, 0)) {
                    match = unused_save_path();
                    new_progress(match, signin_name);
                    load_progress(match);
                    remember_player();
                    signin_done = 1;
                    tutorial_started = 0;
                    sound_id = 1000;
                    play_sound(sound_id, 0, 0, 1);
                } else
                    position_caret(NAME_EDIT, 20, 0);
                draw_field(0);
            }
        } else {
            update_mouse_bounds(0);
            show_dialog(0, 31175, 31107, 0, 0);
            position_caret(NAME_EDIT, 20, 0);
            draw_field(SIGNIN_GROUP);
            position_caret(NAME_EDIT, 20, 0);
        }
        break;
    case NAME_EDIT:
        name = signin_name;
        while (*name && (unsigned char)*name <= ' ') name++;
        far_copy(signin_name, name);
        name = signin_name + far_length(signin_name);
        while (name > signin_name && (unsigned char)*name <= ' ') name--;
        name[1] = 0;
        signin_index = -1;
        FIND_PLAYER();
        if (match && scan_code == 28) {
            load_progress(match);
            remember_player();
            sound_id = 1000;
            play_sound(sound_id, 0, 0, 1);
            signin_done = 1;
        } else if (signin_name[0] && scan_code == 28) {
            update_mouse_bounds(0);
            if (show_dialog(0, 31174, 31114, 31115, 0)) {
                match = unused_save_path();
                new_progress(match, signin_name);
                load_progress(match);
                remember_player();
                signin_done = 1;
                sound_id = 1000;
                play_sound(sound_id, 0, 0, 1);
                tutorial_started = 0;
            } else
                position_caret(NAME_EDIT, 20, 0);
            draw_field(0);
        }
        break;
    case SIGNIN_HELP:
        set_default_widget(id);
        update_mouse_bounds(0);
        show_help(SIGNIN_BOX);
        draw_field(0);
        break;
    }
    signin_control = id;
}

/* 06CB */
int player_input(WidgetPtr w, int event)
{
    register int i;

    (void)w;
    if (event && signin_count && signin_height) {
        i = (pointer_y - signin_top) / signin_height + signin_first;
        if (signin_first + signin_rows > i) {
            if (i != signin_index) {
                signin_index = i;
                if (signin_files && signin_files[i][0] != '<') {
                    far_copy(signin_path, build_path(signin_files[i]));
                    far_copy_n(signin_name, get_string(i + NAMES + 1), 19);
                }
                set_widget_dirty(PLAYER_LIST, 0, 2);
                set_widget_dirty(NAME_EDIT, 0, 2);
                return 0;
            } else if (buttons & 4)
                return STOP_DISPATCH | NOTIFY;
        }
    }
    return 0;
}

/* 07AB */
void sign_in(void)
{
    select_default_cursor();
    if (open_signin()) {
        idle_exit = 1;
        idle_ticks = 3600;
        run_dialog(&signin_done, signin_event, level_number);
        idle_exit = 0;
        if (!signin_done) signin_event(CANCEL_ID);
        close_dialog(SIGNIN_GROUP, 1, 0);
        unload_interface(0, level_number);
        string_table(NAMES, 0, 0);
        close_backdrop();
        free_file_list();
    }
    mode = 7;
}

/* 082D. Make room for scroll buttons only when some names do not fit. */
void draw_players(WidgetPtr w)
{
    Text name;
    int i = signin_first, margin;
    register int avail, height;

    avail = w->bounds.h - 12;
    signin_box.font = dialog_fonts[0];
    height = text_height(&signin_box, " ") + 2;
    signin_rows = 0;
    signin_capacity = avail / height;
    margin = avail % height / 2 + 1;
    avail -= margin;
    signin_box.y = w->bounds.y + margin + 8;
    signin_box.h = height;
    signin_top = signin_box.y;
    signin_height = height;
    while ((name = get_string(i + NAMES + 1)) != 0 && height <= avail) {
        if (i == signin_index)
            signin_box.color = 12;
        else
            signin_box.color = 9;
        signin_box.font = dialog_fonts[0];
        signin_box.x = w->bounds.x + 30;
        signin_box.w = w->bounds.x + w->bounds.w - signin_box.x - 8;
        signin_box.text = name;
        signin_box.flags = 0;
        layout_text(&signin_box, 0, 1);
        draw_text_box(&signin_box);
        signin_rows++;
        signin_box.y += height;
        avail -= height;
        i++;
    }
    if (signin_count != signin_rows && (find_widget(SCROLL_UP)->flags & DISABLED)) {
        clear_widget_flags(SCROLL_UP, DISABLED);
        clear_widget_flags(SCROLL_DOWN, DISABLED);
        find_widget(SIGNIN_BOX)->bounds.w += 25;
        set_widget_dirty(SIGNIN_BOX, 0, 2);
        find_widget(ACCEPT)->bounds.x += 25;
        find_widget(SIGNIN_HELP)->bounds.x += 25;
    }
    select_font(-1);
}
