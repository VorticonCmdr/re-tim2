#ifndef TIM2_DRIVER_H
#define TIM2_DRIVER_H

typedef unsigned char Byte;
typedef Byte far *Block;
typedef struct Voice Voice;
typedef struct SoundEntry SoundEntry;
typedef struct Track Track;

struct Voice {
    Byte reserved[8];
    Block far *streams;
    unsigned position[16], loop_position[16], delay[16], loop_delay[16];
    Byte channel[16], status[16], loop_status[16];
    unsigned pitch[15];
    Byte voices[15], modulation[15], pan[15], volume[15], program[15];
    Byte last_note[15], flags[15], priority[15];
    unsigned cue, ticks, loop_ticks;
    signed char signal;
    Byte kind, loop_flag[2], rank, repeat, level, reverb;
    Byte fade_end, fade_step, fade_clock, fade_rate, paused, sample;
    Block resource, data, extra;
    Voice far *next;
    Byte tail[4];
};

struct SoundEntry {
    SoundEntry far *next;
    Block data;
    unsigned size;
    int id, priority;
    Voice far *voice;
    unsigned flags;
};

/* Byte offsets used by the inline 8086 code with ES:BX as its base. */
#define V_STREAMS  8
#define V_SIGNAL   158h
#define V_RANK     15ch
#define V_REPEAT   15dh
#define V_LEVEL    15eh
#define V_RESOURCE 166h
#define V_DATA     16ah
#define V_NEXT     172h
#define E_NEXT     0
#define E_DATA     4
#define E_SIZE     8
#define E_ID       10
#define E_PRIORITY 12
#define E_VOICE    14
#define E_FLAGS    18

struct Track {
    unsigned offset, size;
    Track far *next;
};

typedef struct IndexRow {
    int id;
    long offset;
} IndexRow;

typedef struct SoundIndex {
    IndexRow far *rows;
    int version, count;
    Byte format;
} SoundIndex;

typedef char check_voice_size[sizeof(Voice) == 378 ? 1 : -1];
typedef char check_entry_size[sizeof(SoundEntry) == 20 ? 1 : -1];

enum { ALL_SOUNDS = 0, MUSIC = -1, EFFECTS = -2, NEXT_SOUND = -3 };
enum { SONG = 1, REPEAT = 2, DEFERRED = 16, VOICES = 7 };
enum { DRIVER_MEM = 1, VOICE_MEM, ENTRY_MEM, MUSIC_MEM, EFFECT_MEM = 7,
       TRACK_MEM = 9, INDEX_MEM };

extern char patch_tag[], driver_tag[], *driver_tags[], score_mode[], block_mode[];
extern int patch_number, timer_owned, music_timer, audio_timer, driver_error;
extern int track_device, play_mode, sound_bank, bank_owned, dac_enabled;
extern int filter_tracks, music_device, sample_device, sample_rate, entry_filter;
extern volatile int driver_ticks;
extern signed char timer_ready;
extern Byte *effect_options, level_curve[];
extern Block patch_data, music_driver, audio_driver;
extern SoundEntry far *sound_entries, far *current_sound_entry;
extern SoundIndex far *sound_index;
extern Voice far *effect_voices[VOICES];

void far *alloc_sound(long, int);
void free_sound(void far *, int);
int open_bank(char *);
int is_bank(int);
void close_bank(int);
long find_chunk(int, char *, int);
long bank_size(int);
int open_sound_stream(int, int, char *, long);
void close_sound_stream(int);
long sound_stream_size(int);
unsigned read_sound_stream(int, void far *, unsigned);
void seek_sound_stream(int, long, int);
int resource_seek(int, long, int);
unsigned resource_read(void *, unsigned, unsigned, int);
long read_far(void far *, long, long, int);
void copy_tag(char *, char *);
int init_dac(int, int);
void stop_dac(void);
void bind_audio(Block);
int install_tick(void (*)(void), int);
void remove_tick(int);
void video_3f2d(int);
void stop_timer(void);
void pump_stream(void);
void music_tick(void);
void driver_tick(void);
void wait_driver(void);
void music_shutdown(void);
int music_detect(Block);
int music_init(Block);
void music_volume(int);
void music_queue(Voice far *, int);
void music_stop(Voice far *);
void music_level(Voice far *, int);
int load_patch(int, int *, int);
int load_drivers(int, int, int, int);
Block load_driver_chunk(int, char *, int);
Block skip_sound_header(Block);
Block read_sound_block(int, long, long *, int);
Block read_score(int, long, long *, int);
int find_score_device(int, Byte);
Track far *read_track_list(int);
Track far *insert_track(Track far *, Track far *);
int copy_tracks(int, Track far *, Block, unsigned, Byte);
Voice far *make_voice(Block);
Voice far *find_voice(Block);
Voice far *find_playing(int);
Voice far *playing_voice(SoundEntry far *);
Voice far *linked_voice(Voice far *, int);
Voice far *start_linked_voice(Voice far *, int, int);
void stop_linked_voice(Voice far *, int);
Voice far *start_effect(Block, int, int);
void stop_effect(Block);
void stop_effects(void);
int allocate_voices(void);
int free_voices(void);
void release_drivers(void);
int driver_release(int);
int driver_stop(int);
SoundEntry far *find_sound_entry(int);
int read_sound_entry(int, Byte);

/* The library copies 32-bit values through AX:DX (high word first)
   but returns pointers in DX:AX. Inline exits preserve both registers. */
#define TEST_PAIR(value) \
    asm mov ax,word ptr value; asm or ax,word ptr value+2
#define LOAD_PAIR(value) \
    asm mov ax,word ptr value+2; asm mov dx,word ptr value
#define STORE_PAIR(value) \
    asm mov word ptr value+2,ax; asm mov word ptr value,dx
#define RETURN_PAIR(value) \
    asm mov dx,word ptr value+2; asm mov ax,word ptr value
#define RETURN_NULL _DX ^= _DX; _AX ^= _AX
#define LEAVE _SP = _BP; asm pop bp; asm retf
#define LEAVE_SI asm pop si; LEAVE
#define LEAVE_DI asm pop di; LEAVE_SI
#define LEAVE_REGS asm pop di; asm pop si; asm pop bp; asm retf
#define STORE_RESULT(value) \
    asm mov word ptr value+2,dx; asm mov word ptr value,ax
#define EFFECT_INDEX(index) _BX = index; asm shl bx,1; asm shl bx,1
#define LOAD_EFFECT \
    asm mov ax,word ptr effect_voices+2[bx]; asm mov dx,word ptr effect_voices[bx]
#define ALLOCATE(bytes, kind) \
    asm mov ax,kind; asm push ax; _AX ^= _AX; asm mov dx,bytes; \
    asm push ax; asm push dx; asm call far ptr alloc_sound; asm add sp,6

#endif
