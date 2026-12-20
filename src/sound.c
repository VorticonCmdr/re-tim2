/* 1FAD:00FC. Driver setup and TIM2.SX resource management. */
#include "sound.h"

int music_on = 1, effects_on = 1, volume = 15;
unsigned music_from[] = {1004, 1007, 1009, 1010, 1011, 1012, 1013, 1016, 1022};
unsigned music_to[] = {1000, 1001, 1002, 1003, 1005, 1006, 1008, 1014, 1015};
unsigned priorities[64] = {
       0, 3707, 3706, 3006, 3033, 3032, 3029, 3019,
    3754, 3654, 3254, 3212, 3206, 3200, 3108, 3090,
    3089, 3117, 3067, 3042, 3031, 3016, 3012, 3454,
    3306, 3237, 3231, 3139, 3137, 3088, 3078, 3075,
    3073, 3066, 3063, 3055, 3054, 3037, 3025, 3022,
    3021, 3015, 3013, 3003, 3354, 3236, 3312, 3136,
    3116, 3081, 3077, 3070, 3036, 3554, 3337, 3261,
    3080, 3061, 3058, 3035, 3004, 3027, 3018, 3211
};
int cached_ids[] = {-1};
int pool_count = 20;
long music_bytes = 0;
int effect_bytes = 1024;
int *cache_list = cached_ids;

extern int compact_audio, sound_ready, bank, queued;
extern int music_available, samples_available, loading_id, extra_buffer;
extern unsigned music_id, secondary_id, sample_id, sample_priority;
extern char bank_name[], paused[];
extern void far *music_driver, far *audio_driver;

int start_drivers(int, int, int, char *);
void stop_drivers(void);
int start_stream(int);
void close_stream(void);
int open_bank(char *);
void close_bank(int);
int driver_stop(int);
int driver_release(int);
int driver_load(int, unsigned);
int reclaim_memory(void);
int stream_load(unsigned, int);
char far *far_copy(char far *, const char far *);
int far_icmp(const char far *, const char far *);
int select_bank(char *);
void clear_sound_queue(void);

int open_sound(int samples, int music, char *driver, char *filename)
{
    int failed, buffer_size = 8192;
    if (samples == -2 && music == -2) return 1;
    loading_id = 0;
    extra_buffer = 0;
    pool_count = 20;
    music_bytes = 44000L;
    effect_bytes = 0;
    if (compact_audio) {
        music_bytes = 22000L;
        buffer_size = 4096;
    }
    failed = !start_drivers(music, samples, 0, driver);
    if (!failed)
        failed = !start_stream(buffer_size) && samples != -2;
    if (!failed) {
        sound_ready = 1;
        music_available = music && music_driver;
        samples_available = audio_driver ? 1 : 0;
        select_bank(filename);
    }
    return sound_ready;
}

void stop_sound(void)
{
    if (sound_ready) {
        driver_stop(-2);
        driver_release(-2);
        close_stream();
        stop_drivers();
        if (bank) close_bank(bank);
        bank = 0;
        sound_ready = 0;
        music_available = 0;
        samples_available = 0;
    }
}

int select_bank(char *name)
{
    if (!sound_ready) return 0;
    if (bank && !far_icmp(name, bank_name)) return 1;
    if (bank) {
        clear_sound_queue();
        driver_release(0);
        close_bank(bank);
        bank = 0;
    }
    if (name) {
        bank = open_bank(name);
        far_copy(bank_name, name);
    }
    return bank ? 1 : 0;
}

int load_sound(unsigned id)
{
    if (!sound_ready) return -1;
    if (compact_audio && id < 1000) return 0;
    loading_id = id;
    switch (id / 1000) {
    case 0:
        if (id && bank && music_available)
            return driver_load(bank, id) ? 1 : 0;
        break;
    case 1:
        if (music_id != id) {
            if (music_id) driver_release(music_id);
            while (music_available && bank && !driver_load(bank, id) && reclaim_memory()) {
            }
            if (!sound_ready || !music_available) music_id = 0;
            else music_id = bank && driver_load(bank, id) ? id : 0;
        }
        return music_id ? 1 : 0;
    case 3: case 4:
        if (!sound_ready || !samples_available) return 0;
        return stream_load(id, 1) || (bank && driver_load(bank, id));
    }
    return 0;
}

int release_sound(unsigned id)
{
    int saved;
    if (!sound_ready) return -1;
    saved = queued;
    queued = 0;
    halt_sound(id);
    queued = saved;
    if (id == music_id) music_id = 0;
    if (id == secondary_id) secondary_id = 0;
    if (id == sample_id) sample_id = 0;
    return driver_release(id);
}
