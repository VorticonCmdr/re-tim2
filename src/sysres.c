/* Overlay 77. Load the localized system messages before the resource manager. */
#include "gameheap.h"

extern char *current_language, *no_goal_text, *save_header, *guest_name, *exit_text;
extern char *memory_error, *memory_available, *memory_required;
extern char *easy_start_disk, *easy_start_setup, *quit_prompt;
extern char *system_buffer;

void *fopen(const char *, const char *);
int fseek(void *, long, int);
long ftell(void *);
int fgetc(void *);
unsigned fread(void *, unsigned, unsigned, void *);
int fclose(void *);
int printf(const char *, ...);
void shutdown(int);

char **system_messages[] = {
    &current_language, &no_goal_text, &save_header, &guest_name, &exit_text,
    &memory_error, &memory_available, &memory_required,
    &easy_start_disk, &easy_start_setup, &quit_prompt
};
char system_name[] = "SYSTEM.RES";

void load_system_strings(char *archive)
{
    long size;
    int i, ch;
    register char *p;
    register void *file;

    if (system_buffer) {
        game_free(system_buffer);
        system_buffer = 0;
    }
    file = fopen(system_name, "rb");
    if (file) {
        fseek(file, 0L, 2);
        size = ftell(file);
        fseek(file, 0L, 0);
    }
    if (!file && (file = fopen(archive, "rb")) != 0) {
restart:
        p = system_name;
        do {
            ch = fgetc(file);
            if (ch == -1) {
                fclose(file);
                file = 0;
                break;
            }
            if ((unsigned char)*p != ch) goto restart;
        } while (*++p);
        if (file) {
            /* The archive reserves 13 bytes for the ten-character name. */
            fseek(file, 3L, 1);
            fread(&size, sizeof(size), 1, file);
        }
    }
    if (!file) {
        printf("SYSERR: 82594\n");
        shutdown(1);
    }
    system_buffer = game_calloc(size + 2, 1);
    fread(system_buffer, size, 1, file);
    fclose(file);

    /* Expand escaped line breaks in place and terminate each physical line. */
    for (p = system_buffer; p && *p; p++) {
        if (*p == '\\') {
            *p = '\r';
            p++;
            *p = '\n';
        } else if (*p == '\r')
            *p = 0;
    }
    p = system_buffer;
    for (i = 0; i < 11; i++) {
        *system_messages[i] = p;
        while (size-- && *p) p++;
        p++;
        if (*p == '\n') {
            p++;
            size--;
        }
        if (size < 0) break;
    }
}
