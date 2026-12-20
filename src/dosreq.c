/* Overlay 55. Load/save requester, puzzle lists and DOS directory browser. */
#include "files.h"
#include "iface.h"
#include "panel.h"
#include "sound.h"
#include "help.h"

#define FILE_BOX 13001
#define CANCEL 13002
#define FILE_LIST 13004
#define BIN_BOX 26000
#define BROWSE_BOX 27000
#define BROWSE_LIST 27006
#define DIR_BOX 30000
#define DOS_BIN 6
#define FIRST_TITLE 9001

extern unsigned char far file_indices[];
extern char far file_path[];
extern int bin_mode, level_state, state_6716, turn, allow_builtin;
extern int probing_cd, disk_error, dialog_fonts[], dialog_border;
extern char level_name[];
extern int file_shift, file_action, saving, file_count, rows_drawn, page_size;
extern int file_font, first_row, file_index, row_top, row_height, list_width;
extern int show_dirs, browsing, file_anim, file_result, file_cancel;
extern TextBox path_box, file_box;
extern FileList dos_list;
extern char joined_path[94], dos_name[13], dos_title[30], new_dir[9];

void *fopen(const char *, const char *);
int fclose(void *);
int mkdir(const char *);
int sprintf(char *, const char *, ...);
int open_output(char *, char *);
int close_output(int);
int resource_seek(int, long, int);
unsigned char read_u8(int);
unsigned read_u16(int);
unsigned read_string(int, Text, unsigned);
int write_u8(int, unsigned char);
unsigned write_string(int, const char far *, unsigned);
char *build_path(const char far *);
unsigned far_length(const char far *);
Text far_copy_n(Text, const char far *, unsigned);
Text far_append(Text, const char far *);
Text far_rfind(Text, char);
int far_icmp(const char far *, const char far *);
int far_nicmp(const char far *, const char far *, unsigned);
int far_cmp(const char far *, const char far *);
void select_default_cursor(void);
void set_delay(int);
void update_mouse_bounds(int);
void close_dialog(int, int, WidgetPtr);
int update_tooltip(WidgetPtr, int);
int set_toggle(int, int);
void draw_panel(int, int, int, int, int, int, int);
int layout_text(Box, TextLayout far *, int);
void draw_text_box(Box);
int text_width(Box, Text);
int text_height(Box, Text);
Text control_text(int, int, int, int, int);
char *ov67_5c(int, int);
int ov67_75(void);
int ov67_7a(void);
int ov67_7f(int, int);
int ov67_84(int);
int ov67_8e(int);
void overlay_shutdown(int);
int ov69_3e(int);
void ov69_43(int, int);

/* Reverse order of the resident stubs, including the callback pointers. */
int file_dialog(int);
char *suggest_filename(void);
int open_file_box(char *, int);
void close_file_box(void);
void resize_file_box(void);
void file_event(int);
void list_levels(int);
int file_input(WidgetPtr, int);
void draw_files(WidgetPtr);
void draw_file_path(WidgetPtr);
int browse_folder(void);
int load_selection(void);
int save_selection(void);
void center_file_box(int);
int file_error(int);
char *file_spec(Text);
int create_folder(void);

char request_file[] = "DOSREQ.RES";
int bin_buttons[] = {26017, 26013, 26014, 26015, 26016, 26018, 26019};

#define CHOOSE_BIN() do {                       \
    if (!allow_builtin) bin_mode = DOS_BIN;      \
    else if (bin_mode != DOS_BIN) bin_mode = ov67_7a(); \
} while (0)

int file_dialog(int command)
{
    int saved;
    int order[] = {13028, 13026, 13024, 13023, CANCEL, 13013, 13012,
                   FILE_LIST, 13019, 13018, 0};

    saved = bin_mode;
    if (command != 1 && command != 2) goto failed;
    file_result = 0;
    if (fclose(fopen(build_path(request_file), "wb"))) {
        show_dialog(0, 31206, 31186, 0, 0);
        return 0;
    }
    saving = command == 2;
    if (saving || mode == 1 || mode == 6) CHOOSE_BIN();
    if (!*file_path) {
        far_copy(file_path, build_path(0));
        far_copy(far_rfind(file_path, '\\'), 0);
    }
    if (!open_file_box("DOSBOX.ITF", command)) {
        close_file_box();
failed:
        return 0;
    }
    widget_order(13023, CANCEL, order);
    draw_field(FILE_BOX);
    file_cancel = 0;
    file_action = FILE_BOX;
    while (file_action != CANCEL) {
        present_frame();
        finish_frame(1);
        set_delay(3);
        poll_input();
        dispatch_events(level_number, file_event);
    }
    if (file_cancel) bin_mode = saved;
    close_dialog(FILE_BOX, 1, 0);
    close_file_box();
    return file_result;
}

int open_file_box(char *name, int command)
{
    WidgetPtr list, edit;
    (void)command;
    select_default_cursor();
    if (!load_interface(name, 0)) return 0;
    file_font = load_font("10X10NOP.FNT");
    bind_widget(FILE_LIST, file_input, draw_files);
    set_edit_text(13018, dos_name, 13);
    set_edit_text(13019, dos_title, 30);
    set_edit_font(13018, file_font);
    enable_widget(13028, 0x8000);
    enable_widget(13026, 0x8000);
    if (saving) {
        CHOOSE_BIN();
        set_widget_frame(13023, 31041);
        far_copy_n(dos_title, level_name, 30);
    } else {
        enable_widget(13021, DISABLED);
        enable_widget(13018, DISABLED);
        enable_widget(13020, DISABLED);
        enable_widget(13019, DISABLED);
        list = find_widget(FILE_LIST);
        edit = find_widget(13018);
        list->bounds.h = edit->bounds.y + edit->bounds.h - list->bounds.y;
    }
    list_width = find_widget(FILE_LIST)->bounds.w;
    file_anim = ANIM(find_widget(13028))->animation;
    resize_file_box();
    list_levels(bin_mode);
    *dos_name = 0;
    suggest_filename();
    draw_widgets(FILE_LIST);
    first_row = file_index - page_size / 2;
    if (first_row > file_count - page_size) first_row = file_count - page_size;
    if (first_row < 0) first_row = 0;
    return 1;
}

void close_file_box(void)
{
    unload_interface(FILE_BOX, 0);
    free_font(file_font);
    string_table(9000, 0, 0);
    free_file_list();
    dos_list = 0;
    file_count = 0;
    file_font = 0;
}

void resize_file_box(void)
{
    static WidgetAdjustment vertical[] = {
        {13001,8}, {13002,2}, {13023,2}, {13004,8}, {13021,2},
        {13018,2}, {13020,2}, {13019,2}, {0,0}
    };
    static WidgetAdjustment left[] = {
        {13001,1}, {13004,1}, {13027,1}, {13021,1},
        {13018,1}, {13020,1}, {13019,1}, {0,0}
    };
    static WidgetAdjustment width[] = {{13001,4}, {13004,4}, {13027,4}, {0,0}};
    int disk = bin_mode == DOS_BIN;
    register int delta, visible;

    visible = !(find_widget(13024)->flags & DISABLED);
    if (disk) {
        clear_widget_flags(13024, DISABLED);
        if (!visible) adjust_widgets(vertical, 0, file_shift);
        delta = list_width - find_widget(FILE_LIST)->bounds.w;
        if (delta) {
            adjust_widgets(left, -delta, 0);
            adjust_widgets(width, delta, 0);
        }
    } else {
        enable_widget(13024, DISABLED);
        if (visible) {
            file_shift = find_widget(13023)->bounds.y - find_widget(13024)->bounds.y;
            adjust_widgets(vertical, 0, -file_shift);
        }
        delta = find_widget(13019)->bounds.w + 48 - find_widget(FILE_LIST)->bounds.w;
        if (delta) {
            adjust_widgets(left, -delta, 0);
            adjust_widgets(width, delta, 0);
        }
    }
    set_widget_frame(13027, bin_mode + 1048);
    suggest_filename();
    center_file_box(FILE_BOX);
}

/* BCC merges the reset with the page-down path unless the two
   page-up stores are explicit. Both lists have their own copy. */
#define PAGE_UP() do {                                      \
    first_row -= page_size;                                 \
    if (first_row < 0) { asm { mov word ptr first_row,0 } }  \
} while (0)
#define PAGE_DOWN() do {                                    \
    first_row += page_size;                                 \
    if (first_row > file_count - page_size)                 \
        first_row = file_count - page_size;                 \
    if (first_row < 0) first_row = 0;                       \
} while (0)

/* The single-pass blocks keep BCC's argument cleanup at the original
   boundaries before the shared redraw paths. */
void file_event(int id)
{
    int i;

    if ((unsigned)id == 65124U) {
        if (find_widget(BIN_BOX)) id = 26010;
        else if (find_widget(BROWSE_BOX)) id = 27003;
        else id = CANCEL;
    }
    if (id == 30005 && scan_code == 28) id = 30002;
    switch ((unsigned)id) {
    case 30002:
        if (create_folder()) {
            unload_interface(DIR_BOX, 0);
            far_append(file_path, "\\");
            far_append(file_path, new_dir);
            list_levels(bin_mode);
            suggest_filename();
            goto redraw_browser;
        } else {
            position_caret(30005, 0, 0);
            draw_field(DIR_BOX);
        }
        break;
    case 30003:
        unload_interface(DIR_BOX, 0);
        goto redraw_browser;
    case 26010:
        id = bin_buttons[bin_mode];
    case 26013: case 26014: case 26015: case 26016:
    case 26017: case 26018: case 26019:
        update_tooltip(0, 0);
        close_dialog(BIN_BOX, 0, 0);
        unload_interface(BIN_BOX, 0);
        for (i = 0; i < 6; i++)
            if (bin_buttons[i] == id) break;
        if (bin_mode != i) list_levels(i);
        close_dialog(FILE_BOX, 0, 0);
        goto resize;
    case 26011:
        do { update_mouse_bounds(BIN_BOX); } while (0);
        show_help(BIN_BOX);
        draw_field(BIN_BOX);
        break;
    case BROWSE_LIST:
        if (file_count && dos_list && file_index >= 0) {
            if (*dos_list[file_index] == '<')
                browse_folder();
            else if (*dos_list[file_index] == '[' && browse_folder()) {
                show_dirs = 1;
                find_widget(27109)->id -= 100;
                set_toggle(27009, 0);
                list_levels(DOS_BIN);
            }
        }
        break;
    case 27003:
        unload_interface(BROWSE_BOX, 0);
        browsing = 0;
        list_levels(DOS_BIN);
resize:
        resize_file_box();
        goto redraw;
    case 27009: case 27109:
        show_dirs = !show_dirs;
        find_widget(id)->id += show_dirs ? -100 : 100;
        list_levels(DOS_BIN);
        break;
    case 27005:
        PAGE_UP();
        goto dirty_browser;
    case 27004:
        PAGE_DOWN();
dirty_browser:
        set_widget_dirty(BROWSE_LIST, 0, 2);
        break;
    case 27002:
        select_default_cursor();
        present_frame();
        if (load_interface("DOSDIR.ITF", 0)) {
            int order[] = {30002, 30003, 30005, 0};
            widget_order(30002, 30002, order);
            *new_dir = 0;
            set_edit_text(30005, new_dir, 9);
            center_file_box(DIR_BOX);
            update_mouse_bounds(BROWSE_BOX);
            position_caret(30005, 0, 0);
            draw_field(DIR_BOX);
            widget_order(30002, 30003, order);
        }
        break;
    case 27001:
        do { update_mouse_bounds(BROWSE_BOX); } while (0);
        show_help(BROWSE_BOX);
        goto redraw_browser;
    case 13028:
        if (saving && !allow_builtin) {
            update_mouse_bounds(FILE_BOX);
            show_dialog(0, 31185, 31186, 0, 0);
            goto redraw;
        } else {
            select_default_cursor();
            if (load_interface("DOSBIN.ITF", 0)) {
                int order[] = {26013, 26014, 26015, 26016, 26017, 26018, 26019,
                               26011, 26010, 0};
                do {
                    widget_order(bin_buttons[bin_mode], 26010, order);
                    enable_widget(26011, 0x8000);
                    center_file_box(BIN_BOX);
                } while (0);
                update_mouse_bounds(FILE_BOX);
                draw_field(BIN_BOX);
            }
        }
        break;
    case 13024:
        select_default_cursor();
        present_frame();
        if (load_interface("DOSADV.ITF", 0)) {
            int order[] = {27005, 27004, 27009, 27001, 27002, 27003, 27006, 0};
            do {
                show_dirs = 1;
                enable_widget(27001, 0x8000);
                enable_widget(27009, 0x8000);
                center_file_box(BROWSE_BOX);
                bind_widget(BROWSE_LIST, file_input, draw_files);
                bind_widget(27007, 0, draw_file_path);
                browsing = 1;
                list_levels(DOS_BIN);
                widget_order(27003, 27003, order);
            } while (0);
            update_mouse_bounds(FILE_BOX);
redraw_browser:
            draw_field(BROWSE_BOX);
        }
        break;
    case 13013:
        PAGE_UP();
        goto dirty_list;
    case 13012:
        PAGE_DOWN();
        goto dirty_list;
    case 13018:
        file_index = -1;
dirty_list:
        set_widget_dirty(FILE_LIST, 0, 2);
        break;
    case FILE_LIST:
    case 13023:
        /* The original tests the count twice here. */
        if (file_count && file_count && file_index >= 0 &&
            (*dos_list[file_index] == '<' || *dos_list[file_index] == '[')) {
            browse_folder();
            break;
        }
        /* Saving also dismisses the dialog, but only loading asks
           the panel to redraw a newly loaded level. */
        if (!saving && load_selection()) {
            file_result = 1;
complete:
            id = CANCEL;
        } else if (saving && save_selection())
            goto complete;
        break;
    case 13026:
        update_mouse_bounds(FILE_BOX);
        if (saving) show_help(FILE_BOX);
        else show_help(13000);
redraw:
        draw_field(FILE_BOX);
        break;
    case CANCEL:
        file_cancel = 1;
        break;
    }
    file_action = id;
}

/* Build the title resource consumed by get_string. DOS entries retain
   their far names. Built-in puzzles use the byte index table in 422B. */
void list_levels(int bin)
{
    int output, level;
    Text entry;
    char prefix[8];
    char *mask;
    int missed, index, retry, solved, number;
    unsigned magic, version;
    int old_bin, info;
    char name[PATH_SIZE], title[40];
    register int i;

    free_file_list();
    string_table(9000, 0, 0);
    dos_list = 0;
    file_count = 0;
    first_row = 0;
    file_index = 0;
    old_bin = bin_mode;
    bin_mode = bin;
    select_default_cursor();
    mask = ov67_5c(bin, 0);
    missed = 0;
    index = 0;
    if (bin == DOS_BIN) {
        retry = 1;
        while (retry) {
            probing_cd = 1;
            disk_error = 0;
            if (!browsing)
                dos_list = list_files(file_path, mask, 0x18);
            else if (show_dirs)
                dos_list = list_files(file_path, "nofiles.non", LIST_DIRS | SORT_NAME);
            else
                dos_list = list_files(file_path, "nofiles.non", LIST_DRIVES | SORT_NAME);
            probing_cd = 0;
            retry = disk_error;
            if (retry) retry = file_error(0);
        }
    }
    output = open_output(build_path(request_file), "wt");
    if (!output) return;
    while (missed < 10) {
next_entry:
        if (bin == DOS_BIN) {
            if (!dos_list || (entry = dos_list[index]) == 0) break;
            if (*entry == '[') {
                switch (drive_type((unsigned char)entry[1] - '@')) {
                case 2: far_copy(name, get_string(2194)); break;
                case 1: far_copy(name, get_string(2195)); break;
                case 8: index++; goto next_entry;
                case 4: far_copy(name, get_string(2197)); break;
                default: far_copy(name, get_string(2198)); break;
                }
                write_string(output, name, far_length(name));
                write_u8(output, '\n');
            } else if (*entry == '<') {
                far_copy(name, entry);
                write_string(output, "Directory\n", 10);
            } else
                far_copy(name, file_spec(entry));
            index++;
        } else
            sprintf(name, "%s%d.LEV", mask, ++index);
        if (browsing) {
            dos_list[file_count] = dos_list[index - 1];
            file_count++;
            continue;
        }
        if (*name && (level = open_output(name, "rb")) != 0) {
            number = ov67_7f(bin, index - 1);
            if (bin != DOS_BIN && number != -1 &&
                (info = open_output("LEVELS.INF", "rb")) != 0) {
                resource_seek(info, number * 2 + 2, 0);
                resource_seek(info, read_u16(info), 0);
                read_string(info, title, 40);
                magic = 0xacef;
                version = 0x113;
                close_output(level);
                close_output(info);
            } else {
                magic = read_u16(level);
                version = read_u16(level);
                if (version >= 0x113) {
                    read_u8(level);
                    read_u8(level);
                }
                read_string(level, title, 40);
                close_output(level);
            }
            if (magic != 0xacef || version < 0x100 || version > 0x113) goto missing;
            if (bin != DOS_BIN) {
                solved = ov67_84(ov67_7f(bin, index - 1)) == 1;
                write_u8(output, solved ? '*' : ' ');
                sprintf(prefix, "%2d. ", index);
                write_string(output, prefix, far_length(prefix));
            }
            if (*title) write_string(output, title, far_length(title));
            write_string(output, "\n", 1);
            if (bin != DOS_BIN)
                file_indices[file_count] = index - 1;
            else
                dos_list[file_count] = dos_list[index - 1];
            file_count++;
        } else {
missing:
            missed++;
        }
    }
    close_output(output);
    string_table(9000, build_path(request_file), 0);
    if (bin == DOS_BIN) {
        file_index = -1;
        for (i = 0; i < file_count && file_index == -1; i++)
            if (!far_icmp(dos_name, dos_list[i])) file_index = i;
    } else if (bin == old_bin) {
        index = ov67_75();
        for (i = 0; i < file_count && !file_index; i++)
            if (file_indices[i] == index) file_index = i;
    } else {
        number = turn;
        ov67_8e(bin);
        index = ov67_75();
        if (bin != bin_mode)
            file_index = 0;
        else
            for (i = 0; i < file_count && !file_index; i++)
                if (file_indices[i] == index) file_index = i;
        turn = number;
        overlay_shutdown(0);
        bin_mode = bin;
    }
    set_widget_dirty(browsing ? BROWSE_LIST : FILE_LIST, 0, 2);
}

int file_input(WidgetPtr w, int event)
{
    register int row;

    if (capture == w)
        row = file_index;
    else {
        if (!event || !file_count || !row_height) return 0;
        row = (pointer_y - row_top) / row_height + first_row;
        play_sound(3611, 0, 1, 1);
        if (row >= first_row + rows_drawn) return 0;
    }
    if (row != file_index) {
        file_index = row;
        if (file_count && dos_list && *dos_list[row] != '<' && *dos_list[row] != '[') {
            far_copy_n(dos_name, dos_list[row], 12);
            far_copy_n(dos_title, get_string(FIRST_TITLE + row), 29);
        }
        if (allow_builtin && !file_count && !browsing) {
            suggest_filename();
            far_copy_n(dos_title, get_string(FIRST_TITLE + row) + 4, 29);
        }
        if (browsing) {
            capture = w;
            set_widget_dirty(BROWSE_LIST, 0, 2);
        } else {
            set_widget_dirty(FILE_LIST, 0, 2);
            set_widget_dirty(13019, 0, 2);
            set_widget_dirty(13018, 0, 2);
        }
        return 0;
    }
    capture = 0;
    if ((buttons & 4) || browsing) return STOP_DISPATCH | NOTIFY;
    return 0;
}

#define DRAW_BOX(box) (layout_text(&(box), 0, 1), draw_text_box(&(box)))

void draw_files(WidgetPtr w)
{
    Text line, entry;
    int margin, height, frame;
    char label[40];
    register int row = first_row, space = w->bounds.h - 16;

    file_box.font = dialog_fonts[0];
    height = text_height(&file_box, " ") + 2;
    rows_drawn = 0;
    page_size = space / height;
    margin = (space - height * page_size) / 2;
    space -= margin;
    file_box.y = w->bounds.y + margin + 8;
    file_box.h = height;
    row_top = file_box.y;
    row_height = height;
    if (!file_count && !browsing && bin_mode == DOS_BIN) {
        file_box.x = w->bounds.x;
        file_box.y = w->bounds.y;
        file_box.w = w->bounds.w;
        file_box.h = w->bounds.h;
        file_box.color = 15;
        file_box.font = dialog_fonts[0];
        file_box.flags = 0x702;
        file_box.text = control_text(saving ? 184 : 183, 0, 0, 0, 0);
        DRAW_BOX(file_box);
    } else {
        while ((line = get_string(row + FIRST_TITLE)) != 0 && height <= space) {
            if (row == file_index) file_box.color = 14;
            else file_box.color = 15;
            entry = file_count && dos_list ? dos_list[row] : 0;
            if (!browsing && entry) {
                far_copy(label, entry);
                far_copy(far_rfind(label, '.'), ":");
                file_box.text = label;
                file_box.flags = 0x800;
                file_box.x = w->bounds.x + 12;
                file_box.w = 78;
                file_box.font = file_font;
                DRAW_BOX(file_box);
            }
            if (browsing && entry) {
                far_copy(label, entry + 1);
                if (*entry == '<') {
                    if (row != file_index) file_box.color = 10;
                    far_copy(far_rfind(label, '>'), 0);
                } else if (*entry == '[') {
                    if (row != file_index) file_box.color = 11;
                    far_copy(far_rfind(label, ']'), line);
                }
                file_box.text = label;
                file_box.flags = 0x400;
                file_box.x = (*entry == '[' ? 8 : 24) + w->bounds.x;
                file_box.w = w->bounds.w - 16;
                file_box.font = file_font;
                DRAW_BOX(file_box);
            }
            if (!browsing) {
                file_box.font = dialog_fonts[0];
                file_box.x = (bin_mode == DOS_BIN ? 94 : 48) + w->bounds.x;
                file_box.w = w->bounds.x + w->bounds.w - file_box.x - 8;
                file_box.text = line + (bin_mode != DOS_BIN);
                file_box.flags = 0;
                DRAW_BOX(file_box);
                if (bin_mode != DOS_BIN) {
                    frame = anim_start(file_anim, *line == '*' ? 36 : 35);
                    draw_anim(file_anim, frame, w->bounds.x - 570, file_box.y - 18, 0);
                }
            }
            rows_drawn++;
            file_box.y += height;
            space -= height;
            row++;
        }
    }
    select_font(-1);
}

void draw_file_path(WidgetPtr w)
{
    char path[PATH_SIZE];

    draw_panel(dialog_border, 32, w->bounds.x, w->bounds.y, w->bounds.w, w->bounds.h, 5);
    path_box.text = path;
    path_box.limit = PATH_SIZE;
    path_box.x = w->bounds.x + 8;
    path_box.y = w->bounds.y;
    path_box.w = w->bounds.w - 16;
    path_box.h = w->bounds.h;
    path_box.font = file_font;
    path_box.flags = CENTER_Y;
    path_box.color = 15;
    far_copy(path, file_path);
    if (far_length(path) > 17 && text_width(&path_box, path) >= path_box.w) {
        path[2] = path[3] = path[4] = '.';
        while (text_width(&path_box, path) >= path_box.w)
            far_copy(path + 5, path + 6);
    }
    DRAW_BOX(path_box);
    select_font(-1);
}

int browse_folder(void)
{
    Text entry;
    int failed = 0, drive;
    register int top, retry;

    /* The caller admits only directory or drive labels here. */
    if (file_count && dos_list) {
        entry = dos_list[file_index];
        if (*entry == '<') {
            if (!far_cmp(entry, "<..>")) {
                if (far_length(file_path) > 3)
                    far_copy(far_rfind(file_path, '\\'), 0);
                if (!file_path[2]) {
                    file_path[2] = '\\';
                    file_path[3] = 0;
                }
            } else {
                if (file_path[far_length(file_path)-1] != '\\')
                    far_append(file_path, "\\");
                far_append(file_path, entry + 1);
                far_copy(far_rfind(file_path, '>'), 0);
            }
            if (*dos_list[first_row] != '[') {
                for (top = file_index; top && *dos_list[top] != '['; top--)
                    ;
            } else top = first_row;
        } else if (*entry == '[') {
            retry = 1;
            drive = (unsigned char)*file_path;
            while (retry) {
                probing_cd = 1;
                disk_error = 0;
                get_directory((unsigned char)entry[1] - '@', file_path);
                if (!disk_error) {
                    fclose(fopen(file_spec("badname.bad"), "rb"));
                    if (disk_error) get_directory(drive - '@', file_path);
                }
                probing_cd = 0;
                retry = disk_error;
                if (retry) {
                    failed = 1;
                    retry = file_error(0);
                }
            }
            top = first_row;
        }
        list_levels(bin_mode);
        suggest_filename();
        set_widget_dirty(BROWSE_LIST, 0, 2);
        set_widget_dirty(27007, 0, 2);
        first_row = top;
    }
    if (failed) draw_field(BROWSE_BOX);
    return !failed;
}

int load_selection(void)
{
    int solved;
    char name[PATH_SIZE];

    if (file_index < 0) return 0;
    if (bin_mode != DOS_BIN && (mode == 1 || mode == 6)) {
        solved = ov67_84(ov67_7f(bin_mode, file_indices[file_index])) == 1;
        if (!solved && !allow_builtin) {
            update_mouse_bounds(FILE_BOX);
            show_dialog(0, 31210, 31186, 0, 0);
            draw_field(FILE_BOX);
            return 0;
        }
    }
    if (file_count && dos_list) {
        far_copy(name, file_spec(dos_list[file_index]));
        state_6716 = DOS_BIN;
    } else {
        far_copy(name, ov67_5c(bin_mode, file_indices[file_index] + 1));
        turn = ov67_7f(bin_mode, file_indices[file_index]);
        overlay_shutdown(0);
        state_6716 = bin_mode;
    }
    ov69_43((int)name, mode);
    level_state = 0;
    set_panel_toggle(0);
    if (mode == 1 || mode == 8 || mode == 6) state_6716 = DOS_BIN;
    return 1;
}

int save_selection(void)
{
    Text ext;
    int answer, failed;
    char name[PATH_SIZE];
    register int result, retry;

    if (modal_a || modal_b) return 1;
    if (!*dos_name) {
        update_mouse_bounds(FILE_BOX);
        answer = show_dialog(0, 31193, 31188, 31189, 0);
        draw_field(FILE_BOX);
        if (!answer || !*dos_name) return 0;
    }
    far_copy(name, file_spec(dos_name));
    ext = far_rfind(name, '.');
    if (!ext || far_rfind(name, '\\') > ext)
        far_append(name, ".TIM");
    else
        far_copy(ext, ".TIM");
    probing_cd = 1;
    disk_error = 0;
    retry = 1;
    failed = 0;
    while (retry) {
        result = 0;
        if (bin_mode == DOS_BIN && !fclose(fopen(name, "rb"))) {
            update_mouse_bounds(FILE_BOX);
            answer = show_dialog(11190, 31191, 31192, 31189, 0);
            draw_field(FILE_BOX);
            if (!answer) return 0;
        }
        if (!disk_error) {
            far_copy(level_name, dos_title);
            result = ov69_3e((int)name);
            retry = !result;
        }
        if (!disk_error && result == -1) {
            failed = 1;
            file_error(2);
            continue;
        }
        if (!retry && !disk_error) {
            ov69_43((int)name, mode);
            level_state = 0;
            result = 1;
        }
        if (retry || disk_error) {
            failed = 1;
            retry = file_error(!disk_error);
        }
    }
    if (failed) draw_field(FILE_BOX);
    probing_cd = 0;
    return result == 1;
}

void center_file_box(register int id)
{
    WidgetPtr w = find_widget(id);

    if (w)
        move_interface(id, (screen_width - 32 - w->bounds.w) / 2 - w->bounds.x,
                       (screen_height - w->bounds.h) / 2 - w->bounds.y);
}

char *suggest_filename(void)
{
    Text title;
    register int i;
    register char *path;

    if (allow_builtin && bin_mode != DOS_BIN && file_index != -1) {
        far_copy(dos_name, ov67_5c(bin_mode, file_indices[file_index] + 1));
    } else if (!*dos_name || !far_nicmp(dos_name, "HOME", 4)) {
        for (i = 0; i < file_count; i++) {
            title = get_string(i + FIRST_TITLE);
            if (title && *title && !far_icmp(title, dos_title)) {
                far_copy(dos_name, dos_list[i]);
                return dos_name;
            }
        }
        for (i = 1; i < 10000; i++) {
            sprintf(dos_name, "HOME%04d.TIM", i);
            path = file_spec(dos_name);
            if (fclose(fopen(path, "rb"))) return dos_name;
        }
        *dos_name = 0;
    }
    return dos_name;
}

int file_error(int reason)
{
    int drive;
    register int result, error = reason;

    update_mouse_bounds(browsing ? BROWSE_BOX : FILE_BOX);
    drive = drive_type((unsigned char)file_path[0] - '@');
    if (error == 1)
        result = show_dialog(0, 31203, 31201, 31202, 0);
    else if (error == 2) {
        if (drive == 4)
            result = show_dialog(0, 31208, 0, 31186, 0);
        else if (drive == 8)
            result = show_dialog(0, 31205, 0, 31186, 0);
        else
            result = show_dialog(0, 31203, 0, 31186, 0);
    } else if (error == 3)
        result = show_dialog(0, 31212, 0, 31186, 0);
    else if (disk_error != 16)
        result = show_dialog(11199, 31200, 31201, 31202, 0);
    else
        result = show_dialog(11199, 31204, 31201, 31202, 0);
    update_mouse_bounds(0);
    refresh_mouse();
    disk_error = 0;
    return result;
}

char *file_spec(Text name)
{
    far_copy(joined_path, file_path);
    if (joined_path[far_length(joined_path)-1] != '\\')
        far_append(joined_path, "\\");
    far_append(joined_path, name);
    return joined_path;
}

int create_folder(void)
{
    char path[PATH_SIZE];
    register int result;

    far_copy(path, file_path);
    if (path[far_length(path)-1] != '\\') far_append(path, "\\");
    far_append(path, new_dir);
    disk_error = 0;
    probing_cd = 1;
    result = mkdir(path);
    probing_cd = 0;
    if (result) file_error(disk_error ? 0 : 3);
    return !result;
}
