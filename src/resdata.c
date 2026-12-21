/* DS:00A2. Resource manager filenames, language selection and setup. */
#include "sound.h"

char resource_archive[] = "RESOURCE.001";
char resource_new[80] = "RESOURCE.NEW";
char language_strings[] =
    "SYSTEM.RES\0rt\0LANGUAGE\0.dat\0rb\0ENGLISH.DAT\0rb\0"
    "SYSERR:  ENGLISH.DAT\n\0rt\0.NEW\0wt\0LANGUAGE\0LANGUAGE\0"
    " language = %s\n\0.dat\0KEYBOARD.MAP\0CURSOR.RES\0cursors.bmp\0"
    "*.DAT\0LANGUAGE.RES\0wt\0rb";

/* DS:01B2. Multiple sound IDs can select the same physical track. */
CDTrack cd_tracks[] = {
    {1001,  2}, {1007,  3}, {1002,  4}, {1003,  5},
    {1004,  6}, {1005,  7}, {1006,  8}, {1013,  9},
    {1011, 10}, {1021, 11}, {1014, 12}, {1012, 13},
    {1017, 14}, {1015, 15}, {1016, 16}, {1018, 17},
    {1019, 18}, {1020, 19}, {1000, 20}, {1008, 12},
    {1009, 17}, {1010,  7}, {1023, 15}, {0, 0}
};

int cd_mode = 1;
unsigned char far *frame_scratch = 0;
unsigned resource_0218[][7] = {
    {128,     0, 0,    6, 125, 0,    0},
    {128,     0, 0,   45,   0, 0,    0},
    {128, 15027, 0, 2182,   0, 0, 1944},
    {128,  8547, 0, 8085,   0, 0, 4904}
};
char install_strings[] = "INSTALL.EXE\0rb\0INSTALL.EXE\0rb\0INSTALL.EXE";
unsigned char key_indices[] = {0, 1, 6, 7};
unsigned char key_weights[] = "RichRayl@JTP";
char map_name[] = "RESOURCE.MAP";
char read_modes[][3] = {"rb", "rb", "rb", "rb", "rb", "rb"};
char path_separator[] = "\\";
char config_path[80] = "RESOURCE.CFG";
char temp_path[80] = "TEMP.LEV";
