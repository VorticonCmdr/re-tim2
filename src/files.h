#ifndef TIM2_FILES_H
#define TIM2_FILES_H

#define PATH_SIZE 80
typedef char far *FileName;
typedef FileName far *FileList;
typedef char check_file_name_size[sizeof(FileName) == 4 ? 1 : -1];
typedef char check_file_list_size[sizeof(FileList) == 4 ? 1 : -1];

/* 44D6:0000 points to a null-terminated array of far name pointers. */
#ifndef DEFINE_FILE_STATE
extern FileList far file_names;
#endif

enum { LIST_DIRS = 1, SORT_NAME = 0x10, SORT_EXT = 0x20, LIST_DRIVES = 0x80 };

int change_directory(const char far *);
int get_directory(int, char far *);
int remove_file(const char far *);
int rename_file(const char far *, const char far *);
int drive_type(int);
FileList list_files(const char far *, const char far *, unsigned);
void free_file_list(void);

char far *far_copy(char far *, const char far *);

#endif
