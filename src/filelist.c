/* 3A7F:007A. DOS directory search and the file picker's shared list. */
#include "files.h"

#define FILE_TAGS 0x5fc2
#define FA_DIREC 0x10

struct ffblk {
    char reserved[21];
    unsigned char attrib;
    unsigned time, date;
    long size;
    char name[13];
};

int findfirst(const char *, struct ffblk *, int);
int findnext(struct ffblk *);
unsigned far_length(const char far *);
char far *far_append(char far *, const char far *);
int far_icmp(const char far *, const char far *);
char far *far_rfind(char far *, char);
unsigned clear_tags(unsigned);
unsigned add_tag(unsigned, unsigned, char far *);
FileList tag_names(unsigned);
void deallocate(void far *);
extern FileList far file_names;

FileList list_files(const char far *path, const char far *mask, register unsigned flags)
{
    FileList a, b;
    FileName temp;
    FileList list;
    /* Keep the search status on the stack so BCC holds flags in DI. */
    volatile int status;
    int drive;
    struct ffblk ff;
    char spec[PATH_SIZE], label[16];
    register int cmp;

    if (file_names)
        return 0;
    clear_tags(FILE_TAGS);
    if (flags & LIST_DRIVES) {
        for (drive = 1; drive <= 26; drive++) {
            if (drive_type(drive)) {
                far_copy(label, "[?:]");
                label[1] = drive + 'A' - 1;
                add_tag(FILE_TAGS, 0, label);
            }
        }
    }

    if (flags & LIST_DIRS) {
        far_copy(spec, path);
        if (*spec && spec[far_length(spec) - 1] != '\\')
            far_append(spec, "\\");
        far_append(spec, "*.*");
        if (path[1] != ':' || (path[2] && path[2] != '\\') || path[3])
            add_tag(FILE_TAGS, 0, "<..>");
        for (status = findfirst(spec, &ff, FA_DIREC); !status; status = findnext(&ff)) {
            if ((ff.attrib & FA_DIREC) && ff.name[0] != '.') {
                label[0] = '<';
                far_copy(label + 1, ff.name);
                far_append(label, ">");
                add_tag(FILE_TAGS, 0, label);
            }
        }
    }

    far_copy(spec, path);
    if (*spec && spec[far_length(spec) - 1] != '\\')
        far_append(spec, "\\");
    far_append(spec, mask ? mask : "*.*");
    for (status = findfirst(spec, &ff, 0); !status; status = findnext(&ff))
        add_tag(FILE_TAGS, 0, ff.name);

    list = tag_names(FILE_TAGS);
    file_names = list;
    if (!list)
        return 0;

    if (flags & (SORT_NAME | SORT_EXT)) {
        for (a = list; *a; a++) {
            for (b = a + 1; *b; b++) {
                cmp = 0;
                if (**a == '<' && **b != '<')
                    cmp = **b == '[' ? 1 : -1;
                if (**a == '[' && **b != '[')
                    cmp = -1;
                if (!cmp && (flags & SORT_EXT))
                    cmp = far_icmp(far_rfind(*a, '.'), far_rfind(*b, '.'));
                if (!cmp)
                    cmp = far_icmp(*a, *b);
                if (cmp > 0) {
                    temp = *a;
                    *a = *b;
                    *b = temp;
                }
            }
        }
    }
    return list;
}

/* 3A7F:040D. The tag group owns the strings, the caller borrows the array. */
void free_file_list(void)
{
    if (file_names) {
        clear_tags(FILE_TAGS);
        deallocate(file_names);
        file_names = 0;
    }
}
