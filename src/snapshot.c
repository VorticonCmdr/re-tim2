/* 30FC:2111. Choose a numbered DOS filename and temporarily hide the
   cursor while capturing the display. Preserve the original strict digit
   comparisons at 10, 100 and 1000 and the fclose-based existence test. */
#include "mstate.h"
extern char **_argv;
char far *far_copy(char far *, const char far *);
char far *far_rfind(const char far *, int);
unsigned far_length(const char far *);
void *fopen(char *, char *);
int fclose(void *);
int save_ilbm(char *);

void snapshot(char far *name)
{
    char far *end, far *p;
    char path[80];
    int i, rows;

    if (!name) name = _argv[0];
    far_copy(path, name);
    end = far_rfind(path, '.');
    if (end && far_rfind(path, '\\') < end) *end = 0;
    name = far_rfind(path, '\\');
    if (!name) name = far_rfind(path, ':');
    if (!name++) name = path;
    end = name + far_length(name);
    if (end - name >= 8) end = name + 7;
    for (i = 0; i < 10000; i++) {
        if (i == 10 && end - name >= 7) end--;
        if (i == 100 && end - name >= 6) end--;
        if (i == 1000 && end - name >= 5) end--;
        p = end;
        if (i > 1000) *p++ = i / 1000 + '0';
        if (i > 100) *p++ = i % 1000 / 100 + '0';
        if (i > 10) *p++ = i % 100 / 10 + '0';
        *p++ = i % 10 + '0';
        far_copy(p, ".LBM");
        if (fclose(fopen(path, "rb"))) break;
    }
    if (i < 10000) {
        if (work_page == page_base) hide_cursor();
        rows = video_rows;
        if (rows && split_rows) {
            video_rows = 0;
            if (restrict_mouse) mouse_position(screen_width / 2, screen_height / 2);
        }
        save_ilbm(path);
        video_rows = rows;
        if (work_page == page_base) show_cursor(0);
    }
}
