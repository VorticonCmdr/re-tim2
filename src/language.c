/* 0A1F. Language selection during startup and in the preferences dialog. */
#include "files.h"
#include "field.h"
#include "progress.h"
#include "text.h"

typedef struct File {
    int level;
    unsigned flags;
} File;
#define AT_EOF(file) ((file)->flags & 0x20)

File *fopen(const char *, const char *);
int fclose(File *);
int fgetc(File *);
unsigned fwrite(const void *, unsigned, unsigned, File *);
int fprintf(File *, const char *, ...);
int printf(const char *, ...);
void restore_video(void);
void shutdown(int);

int far_nicmp(const char far *, const char far *, unsigned);
Text far_find(Text, char);
Text far_rfind(Text, char);
Text far_append(Text, const char far *);
unsigned far_length(const char far *);
int far_number(Text);
void load_system_strings(char *);
void select_default_cursor(void);
int load_cd_data(char *);
int reclaim_memory(void);
int load_keymap(char *);
int load_cursors(char *, Point far *);
char *build_path(const char far *);
int open_output(char *, char *);
int close_output(int);
int read_byte(int);
int write_byte(int, int);
int resource_seek(int, long, int);
unsigned resource_write(const void *, unsigned, unsigned, int);

extern Point far cursor_points[CURSOR_COUNT];
extern char config_path[], language_archive[];
char resource_archive[] = "RESOURCE.001";
char resource_new[PATH_SIZE] = "RESOURCE.NEW";
char language_marker[] = "SYSTEM.RES";

void save_language(void);
void change_language(char *);

/* Before the resource manager starts, only the system messages are needed. */
void config_step(register int early)
{
    register File *file;
    Text p;
    char line[128];

    file = fopen(config_path, "rt");
    if (!file) goto defaults;
    while (!AT_EOF(file)) {
        p = line;
        while (!AT_EOF(file) && (*p++ = fgetc(file)) != '\n') ;
        while (p > line && (unsigned char)p[-1] <= ' ') p--;
        *p = 0;
        p = line;
        while (*p && (unsigned char)*p <= ' ') p++;
        if (!far_nicmp(p, "LANGUAGE", 8)) {
            p = far_find(p, '=');
            while (p && *p && ((unsigned char)*p <= ' ' || *p == '=')) p++;
            if (p && *p) {
                far_copy(line, p);
                fclose(file);
                if (!early) {
                    change_language(line);
                    return;
                }
                far_copy(language_archive, line);
                far_copy(far_rfind(language_archive, '.'), 0);
                far_append(language_archive, ".dat");
                if (fclose(fopen(language_archive, "rb"))) break;
                load_system_strings(language_archive);
                return;
            }
        }
    }
    /* The original closes this stream again on the fallback path. */
    fclose(file);
    far_copy(language_archive, "ENGLISH.DAT");
    if (!fclose(fopen(language_archive, "rb")))
        save_language();
    else {
        restore_video();
        printf("SYSERR:  ENGLISH.DAT\n");
        shutdown(1);
    }
    fclose(file);
defaults:
    load_system_strings(resource_archive);
}

void save_language(void)
{
    register File *file, *out;
    Text p;
    char line[128];

    file = fopen(config_path, "rt");
    if (!file) return;
    far_copy(resource_new, config_path);
    far_copy(far_rfind(resource_new, '.'), ".NEW");
    out = fopen(resource_new, "wt");
    if (!out) {
        fclose(file);
        return;
    }
    while (!AT_EOF(file)) {
        p = line;
        while (!AT_EOF(file) && (*p++ = fgetc(file)) != '\n') ;
        if (AT_EOF(file)) p--;
        /* Preserve the original terminator placement and byte count. */
        p[1] = 0;
        if (far_nicmp(far_find(line, 'L'), "LANGUAGE", 8) &&
            far_nicmp(far_find(line, 'l'), "LANGUAGE", 8))
            fwrite(line, p - line, 1, out);
        else {
            far_copy(line, language_archive);
            far_copy(far_rfind(line, '.'), 0);
            fprintf(out, " language = %s\n", line);
        }
    }
    fclose(file);
    fclose(out);
    remove_file(config_path);
    rename_file(resource_new, config_path);
}

void change_language(register char *name)
{
    register int i;
    Text text;
    int guest = is_guest();

    select_default_cursor();
    if (name) {
        far_copy(language_archive, name);
        far_copy(far_rfind(language_archive, '.'), 0);
        far_append(language_archive, ".dat");
        name = language_archive;
    }
    if (load_cd_data(name)) {
        while (reclaim_memory()) ;
        load_keymap("KEYBOARD.MAP");
        load_cursors(0, 0);
        string_table(50000U, "CURSOR.RES", 0);
        for (i = 0; i < CURSOR_COUNT; i++) {
            text = get_string(50001U + i);
            cursor_points[i].x = far_number(text);
            cursor_points[i].y = far_number(far_find(text, ',') + 1);
        }
        string_table(50000U, 0, 0);
        load_cursors("cursors.bmp", cursor_points);
        select_default_cursor();
    }
    load_system_strings(language_archive);
    save_language();
    if (guest) use_guest();
}

/* LANGUAGE.RES alternates display names and the corresponding DAT filenames. */
int list_languages(void)
{
    FileList entry, files;
    Text p;
    register int file, ch;
    int out, count = 0;
    char name[14], title[80];

    free_file_list();
    files = list_files(0, "*.DAT", SORT_NAME | 8);
    if (!files) goto done;
    out = open_output(build_path("LANGUAGE.RES"), "wt");
    if (!out) goto done;
    for (entry = files; *entry; entry++) {
        far_copy(name, *entry);
        file = open_output(name, "rb");
        if (!file) continue;
restart:
        p = language_marker;
        do {
            ch = read_byte(file);
            if (ch == -1) {
                close_output(file);
                file = 0;
                break;
            }
            if ((unsigned char)*p != ch) goto restart;
        } while (*++p);
        if (!file) continue;
        /* Skip the rest of the 13-byte name and the four-byte length. */
        resource_seek(file, 7L, 1);
        p = title;
        while ((*p++ = read_byte(file)) != '\n') ;
        while (p > title && (unsigned char)p[-1] <= ' ') p--;
        *p = 0;
        resource_write(title, far_length(title), 1, out);
        write_byte('\n', out);
        resource_write(name, far_length(name), 1, out);
        write_byte('\n', out);
        close_output(file);
        count++;
    }
    close_output(out);
done:
    return count;
}
