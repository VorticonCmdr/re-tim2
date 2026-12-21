/* Overlay 67. Player saves, puzzle bins and completion status. */
#include "progress.h"
#include "progdata.h"
#include "field.h"
#include "sound.h"
#include "solve.h"

#define MATCH_BIN 5
#define SOLVED 1
#define SAVE_SUM 0x4d

extern Progress far progress;
extern char puzzle_file[], candidate_path[], default_save[], saved_name[];
extern char progress_path[], *save_header, *guest_name;
extern int turn, match_index, bin_mode, state_6716, speed_rating, box_volume;
extern unsigned render_flags;

char *build_path(const char far *);
unsigned far_length(const char far *);
char far *far_copy(char far *, const char far *);
int far_icmp(const char far *, const char far *);
int sprintf(char *, const char *, ...);
void *fopen(const char *, const char *);
int fgetc(void *);
int fclose(void *);
int open_output(char *, char *);
int close_output(int);
long resource_tell(int);
int resource_seek(int, long, int);
int read_byte(int);
unsigned char read_u8(int);
unsigned read_u16(int);
unsigned long read_u32(int);
unsigned read_string(int, char far *, unsigned);
int write_u8(int, unsigned char);
int write_u16(int, unsigned);
int write_u32(int, unsigned long);
unsigned write_string(int, const char far *, unsigned);

char *progress_file = default_save;

void new_progress(register char *path, char *name)
{
    register int i;

    if (path) far_copy(progress_path, path);
    else far_copy(progress_path, default_save);
    progress_file = progress_path;
    if (!far_icmp(progress_file, default_save)) last_player();
    progress.group_start[0] = 0;
    progress.group_start[1] = 40;
    progress.group_start[2] = 66;
    progress.group_start[3] = 96;
    progress.group_start[4] = 127;
    progress.group_start[5] = 156;
    progress.group_start[6] = 206;
    progress.count = 206;
    progress.current = 0;
    progress_defaults();
    /* Reset the solved bit without discarding the other status bits. */
    for (i = 0; i < MAX_PUZZLES; i++) progress.status[i] &= ~SOLVED;
    if (name) far_copy(progress.name, name);
    save_progress(progress_path);
}

void load_progress(char *path)
{
    register int i, file;

    if (!default_save[0]) far_copy(default_save, build_path("TIM.SAV"));
    if (!far_icmp(path, default_save)) new_progress(path, 0);
    if (path) {
        far_copy(progress_path, path);
        progress_file = progress_path;
        file = open_output(progress_file, "rb");
    }
    if (!path || !file) {
        new_progress(path, 0);
        return;
    }
    if (!valid_progress(file)) {
        close_output(file);
        new_progress(path, 0);
        return;
    }
    far_copy(progress_path, progress_file);
    read_u8(file);
    read_string(file, progress.name, NAME_SIZE);
    read_string(file, progress.second_name, NAME_SIZE);
    progress.id = read_u32(file);
    progress.count = read_u16(file);
    progress.current = read_u16(file);
    progress.volume = read_u8(file);
    progress.music = read_u8(file);
    progress.effects = read_u8(file);
    progress.option = read_u16(file);
    progress.render_flags = read_u16(file);
    turn = progress.current;
    for (i = 0; i <= BIN_COUNT; i++) progress.group_start[i] = read_u16(file);
    for (i = 0; i < progress.count; i++) progress.status[i] = read_u8(file);
    render_flags = progress.render_flags;
    set_advanced_goals(progress.option);
    sound_enabled(0, progress.effects);
    sound_enabled(1000, progress.music);
    sound_volume(progress.volume);
    box_volume = progress.volume;
    close_output(file);
}

void save_progress(char *path)
{
    register int file, i;
    long start;
    int bin;
    unsigned char sum;

    if (path) far_copy(progress_path, path);
    progress_file = progress_path;
    if (modal_a || modal_b || !*progress_file) return;
    /* Head-to-head games leave the single-player resume point intact. */
    if ((bin = current_bin()) != MATCH_BIN) progress.current = turn;
    (void)bin;
    match_index = puzzle_index();
    progress.volume = sound_volume(-1);
    progress.effects = sound_enabled(0, -1);
    progress.music = sound_enabled(1000, -1);
    progress.render_flags = render_flags;
    file = open_output(progress_file, "wb+");
    if (!file) return;
    write_string(file, save_header, 0);
    start = resource_tell(file);
    write_u8(file, 0x1a);
    write_string(file, progress.name, 0);
    write_string(file, progress.second_name, 0);
    write_u32(file, progress.id);
    write_u16(file, progress.count);
    write_u16(file, progress.current);
    write_u8(file, progress.volume);
    write_u8(file, progress.music);
    write_u8(file, progress.effects);
    write_u16(file, advanced_goals());
    write_u16(file, progress.render_flags);
    for (i = 0; i <= BIN_COUNT; i++) write_u16(file, progress.group_start[i]);
    for (i = 0; i < progress.count; i++) write_u8(file, progress.status[i]);

    /* TIM.SAV ends in a literal marker. Named saves sum to the marker. */
    sum = 0;
    i = resource_tell(file) - start;
    resource_seek(file, start, 0);
    while (i--) sum += read_u8(file);
    resource_seek(file, resource_tell(file), 0);
    if (far_icmp(progress_file, default_save)) write_u8(file, SAVE_SUM - sum);
    else write_u8(file, SAVE_SUM);
    close_output(file);
}

int valid_progress(int handle)
{
    register int file = handle, valid;
    long start;
    unsigned char sum;
    int value, last;
    char header[256];

    valid = file && read_string(file, header, far_length(save_header) + 1) &&
            !far_icmp(header, save_header);
    if (valid) {
        sum = 0;
        start = resource_tell(file);
        /* Like the original, assume at least one byte follows the header. */
        while ((value = read_byte(file)) != -1) {
            last = value;
            sum += value;
        }
        valid = last == SAVE_SUM || sum == SAVE_SUM;
        resource_seek(file, start, 0);
    }
    return valid;
}

#define FIRST(b) progress.group_start[b]
#define END(b) progress.group_start[(b) + 1]

char *next_puzzle(register int bin)
{
    register int i = progress.current;
    char *name;

    /* An unspecified bin resumes from the saved puzzle. Search forward
       first, then wrap within the bin before trying other bins. */
    if (bin == -1)
        for (bin = 0; i >= END(bin); bin++) {}
    if (i < FIRST(bin) || i >= END(bin)) i = FIRST(bin);
    while (progress.status[i] && i < END(bin)) i++;
    if (i >= END(bin)) {
        i = FIRST(bin);
        while (progress.status[i] && i < END(bin)) i++;
    }
    if (i >= END(bin) && bin != MATCH_BIN) {
        for (i = 0; progress.status[i] && i < FIRST(MATCH_BIN); i++) {}
        if (i >= FIRST(MATCH_BIN)) {
            i = progress.current + 1;
            while (i < FIRST(MATCH_BIN) && progress.status[i] >= 2) i++;
            if (i >= FIRST(MATCH_BIN)) i = 0;
        }
    } else if (i >= END(bin) && bin == MATCH_BIN)
        i = FIRST(bin) + match_index;

    for (bin = 0; i >= END(bin); bin++) {}
    turn = i;
    match_index = i - FIRST(bin);
    bin_mode = bin;
    state_6716 = bin;
    name = puzzle_name(bin, match_index + 1);
    save_progress(0);
    return name;
}

int record_solution(void)
{
    register int i, bin;
    int flag;

    if (progress.status[turn] == SOLVED) return 0;
    progress.status[turn] = SOLVED;
    save_progress(0);
    for (bin = 0; turn >= END(bin); bin++) {}
    for (i = FIRST(bin); i < END(bin); i++)
        if (progress.status[i] != SOLVED) break;
    if (i >= END(bin) || progress.status[i] == 4) {
        i = 0;
        /* The original tests this local even though it stays zero. */
        flag = 0;
        while (i < progress.count && (progress.status[i] == SOLVED ||
               (mode != 2 && i >= FIRST(MATCH_BIN) && i < END(MATCH_BIN)))) i++;
        if (i < progress.count) return 1;
        if (!flag) return 4;
    }
    if (!progress.status[i]) return 0;
    for (; i < END(bin); i++)
        if (progress.status[i] == 2) progress.status[i] = 0;
    save_progress(0);
    return 2;
}

int puzzle_status(int number)
{
    if (number < 0 || number >= progress.count) return -1;
    return progress.status[number];
}

int puzzle_number(int bin, int index)
{
    int number;
    if (bin < 0 || bin >= BIN_COUNT) return -1;
    number = FIRST(bin) + index;
    if (number >= progress.count) return -1;
    return number;
}

int current_bin(void)
{
    int bin;
    for (bin = 0; turn >= END(bin); bin++) {}
    return bin;
}

int puzzle_index(void)
{
    int bin;
    for (bin = 0; turn >= END(bin); bin++) {}
    return turn - FIRST(bin);
}

int unsolved_count(void)
{
    int i, count = 0;
    for (i = 0; i < progress.count; i++) count += progress.status[i] != SOLVED;
    return count;
}

void unlock_puzzles(void)
{
    register int i;
    for (i = 0; i < progress.count; i++)
        if (progress.status[i] >= 2) progress.status[i] = 0;
    save_progress(0);
}

long system_id(void)
{
    register int c;
    register void *file;
    long id = 0;
    if ((file = fopen("c:\\autoexec.bat", "rb")) == 0) return 0;
    while ((c = fgetc(file)) != -1) id += c;
    fclose(file);
    if ((file = fopen("c:\\config.sys", "rb")) == 0) return 0;
    while ((c = fgetc(file)) != -1) id += c;
    fclose(file);
    return id;
}

int check_system_id(int update)
{
    long id = system_id();
    if (update) {
        progress.id = id;
        save_progress(0);
    }
    return progress.id == id;
}

char *bin_names[] = {"TLEV", "ELEV", "MLEV", "HLEV", "RLEV", "HH", "*.TIM"};

char *puzzle_name(register int bin, register int number)
{
    if (bin < 0 || bin > BIN_COUNT) return 0;
    if (!number) return bin_names[bin];
    sprintf(puzzle_file, "%s%d.LEV", bin_names[bin], number);
    return puzzle_file;
}

int bin_solved(int bin)
{
    int i, solved = 1;
    /* The original uses OR here and assumes a valid bin from its callers. */
    if (bin >= 0 || bin >= BIN_COUNT) {
        for (i = FIRST(bin); i < END(bin); i++)
            if (progress.status[i] != SOLVED) {
                solved = 0;
                break;
            }
    }
    return solved;
}

unsigned bin_size(int bin)
{
    return END(bin) - FIRST(bin);
}

void progress_defaults(void)
{
    far_copy(progress.name, guest_name);
    progress.volume = 15;
    progress.music = 1;
    progress.effects = 1;
    progress.option = 0;
    progress.current = 0;
    turn = 0;
    sound_enabled(0, progress.effects);
    sound_enabled(1000, progress.music);
    sound_volume(progress.volume);
    if (speed_rating > 40) render_flags = 7;
    else if (speed_rating > 20) render_flags = 6;
    else render_flags = 0;
}

char far *read_player_name(register char *path)
{
    register int file;
    char far *name = 0;
    if ((file = open_output(path, "rb")) != 0) {
        if (valid_progress(file)) {
            read_u8(file);
            if (!far_icmp(path, default_save)) far_copy(saved_name, guest_name);
            else read_string(file, saved_name, NAME_SIZE);
            name = saved_name;
        }
        close_output(file);
    }
    return name;
}

char *unused_save_path(void)
{
    register int i, file;
    for (i = 1; i <= 100; i++) {
        sprintf(candidate_path, "tim%02d.sav", i);
        far_copy(candidate_path, build_path(candidate_path));
        file = open_output(candidate_path, "rb");
        if (file) close_output(file);
        else return candidate_path;
    }
    return 0;
}

char far *player_name(void)
{
    char far *name = progress.name;
    return name;
}

char far *last_player(void)
{
    register int file;
    char far *name;
    file = open_output(default_save, "rb");
    if (valid_progress(file)) {
        read_u8(file);
        read_string(file, saved_name, NAME_SIZE);
        read_string(file, progress.second_name, NAME_SIZE);
    } else far_copy(progress.second_name, guest_name);
    close_output(file);
    name = progress.second_name;
    return name;
}

void remember_player(void)
{
    register int file;
    if (far_icmp(progress_file, default_save)) {
        file = open_output(default_save, "r+b");
        if (valid_progress(file)) {
            read_u8(file);
            read_string(file, saved_name, NAME_SIZE);
            resource_seek(file, 0, 1);
            write_string(file, progress.name, NAME_SIZE);
            resource_seek(file, 0, 2);
        }
        close_output(file);
    }
}

int puzzle_solved(int number)
{
    if (progress.status[number] == SOLVED) return 1;
    return 0;
}

void use_guest(void)
{
    far_copy(progress.name, guest_name);
    save_progress(0);
}

int is_guest(void)
{
    return !far_icmp(progress.name, guest_name);
}
