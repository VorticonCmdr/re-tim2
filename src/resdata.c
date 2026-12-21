/* DS:01B2. CD audio, resource files and setup. */
#include "sound.h"

/* Multiple sound IDs can select the same physical track. */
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
/* DS:0218. Each compression method uses a 14-byte descriptor.
   The callbacks are near offsets within VIDEO_TEXT. */
typedef int (near *StreamProc)();
typedef struct {
    unsigned buffer, read_workspace, write_workspace;
    StreamProc decode, encode, init_write, init_read;
} StreamMethod;

int near copy_stream_bytes(void);
int near unpack_runs(void);
int near flush_raw(void);
int near decode_lzw(void);
int near init_lzw(void);
int near decompress_lzh(void);
int near init_lzh_reader(void);

StreamMethod stream_methods[] = {
    {128,      0, 0, copy_stream_bytes, flush_raw, 0, 0},
    {128,      0, 0, unpack_runs,       0,         0, 0},
    {128, 0x3ab3, 0, decode_lzw,        0,         0, init_lzw},
    {128, 0x2163, 0, decompress_lzh,    0,         0, init_lzh_reader}
};
/* The startup prompt and retry keep separate copies of the literals. */
char install_probe[] = "INSTALL.EXE", probe_mode[] = "rb";
char install_retry[] = "INSTALL.EXE", retry_mode[] = "rb";
char install_program[] = "INSTALL.EXE";
unsigned char key_indices[] = {0, 1, 6, 7};
unsigned char key_weights[] = "RichRayl@JTP";
char map_name[] = "RESOURCE.MAP";
char read_modes[][3] = {"rb", "rb", "rb", "rb", "rb", "rb"};
char path_separator[] = "\\";
char config_path[80] = "RESOURCE.CFG";
char temp_path[80] = "TEMP.LEV";
