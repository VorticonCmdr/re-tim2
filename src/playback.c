/* 1FAD:0464. Dispatch by sound ID range and arbitrate sample playback. */
#include "sound.h"

int sound_priority(unsigned);
int enqueue_sound(unsigned, unsigned, int, int);
int driver_play(unsigned);
int driver_position(unsigned);
void driver_volume(int);
int cd_play(unsigned);
void cd_pause(void);
void cd_015c(int);
int cd_busy(void);
void event_2141(void);
int event_232d(int);
int stream_play(unsigned, int, int);
long stream_position(void);

int play_sound(unsigned id, unsigned priority, int restart, int load)
{
    int result = 0, i;
    if (!sound_ready) return -1;
    if (compact_audio && id < 1000) return 0;
    if (compact_audio && id < 2000)
        for (i = 0; i < 9; i++)
            if (music_from[i] == id) id = music_to[i];

    priority = sound_priority(id);
    if (queued) return enqueue_sound(id, priority, restart, 1);
    if (id < 4000 && paused[id / 1000]) {
        if (id / 1000 == 1) cd_play(id);
        return 0;
    }

    switch (id / 1000) {
    case 0:
        if (!id || !effects_on) break;
        if (load) load_sound(id);
        if (restart && sound_position(id)) halt_sound(id);
        result = driver_play(id);
        break;
    case 1:
        if (!music_on) break;
        if (music_id && id != music_id) release_sound(music_id);
        if (restart && sound_position(id)) halt_sound(id);
        if (cd_play(id)) {
            result = 1;
            break;
        }
        if (load) load_sound(id);
        result = driver_play(id);
        if (result) music_id = id;
        break;
    case 3: case 4:
        if (!effects_on) break;
        if (id != sample_id && priority < sample_priority &&
                (sound_position(sample_id) || sound_position(secondary_id)))
            break;
        sample_priority = 0;
        result = 1;
        if (id == sample_id && !restart && sound_position(id)) break;
        if (sample_id && (id != sample_id || restart)) release_sound(sample_id);
        if (secondary_id) release_sound(secondary_id);
        load_sound(id);
        event_2141();
        result = stream_play(id, 1, 0) || driver_play(id);
        if (result) {
            sample_id = id;
            sample_priority = priority;
        }
        break;
    }
    return result;
}

int halt_sound(unsigned id)
{
    int result = 0;
    if (!sound_ready) return -1;
    if (queued) return enqueue_sound(id, 0, 0, 0);
    switch (id / 1000) {
    case 0: case 1:
        result = driver_stop(id);
        break;
    case 3: case 4:
        result = driver_stop(id);
        if (id == sample_id) {
            event_2141();
            sample_id = 0;
            result = 1;
        }
        break;
    }
    return result;
}

int sound_enabled(unsigned id, int value)
{
    int old = 0;
    switch (id / 1000) {
    case 0: case 2: case 3: case 4:
        old = effects_on;
        if (value != -1) effects_on = value;
        if (!value && sound_ready) {
            driver_stop(-2);
            event_2141();
        }
        break;
    case 1:
        old = music_on;
        if (value == -2) break;
        if (value != -1) music_on = value;
        if (sound_ready) {
            if (!value) driver_stop(-1);
            else if (old != music_on && music_id) driver_play(music_id);
            if (!value) cd_pause();
            else cd_015c(0);
        }
        break;
    }
    return old;
}

int sound_volume(int request)
{
    register int value = request;
    register int old = volume;
    if (sound_ready && value >= 0 && value <= 15) {
        driver_volume(volume = value);
    }
    return old;
}

long sound_position(unsigned id)
{
    if (!sound_ready || !id) return 0L;
    switch (id / 1000) {
    case 0: case 1: case 2:
        if (driver_position(id) == -1) return 0L;
        return -1L;
    case 3: case 4:
        if ((!id || id == sample_id) && event_232d(0))
            return stream_position();
        if (driver_position(id) == -1) return 0L;
        return -1L;
    }
    return 0L;
}

int sound_state(unsigned id, int value)
{
    int result = -1;
    if (id < 4000) {
        if (value == 1) {
            paused[id / 1000] = 1;
            if (id / 1000 == 1 && music_id) driver_stop(music_id);
        }
        if (value == 0) {
            if (id / 1000 == 1 && music_id && paused[1] && !cd_busy())
                driver_play(music_id);
            paused[id / 1000] = 0;
        }
        result = paused[id / 1000];
    }
    return result;
}

int queue_enabled(int value)
{
    switch (value) {
    case 0: queued = 0; break;
    case 1: queued = 1; break;
    }
    return queued;
}
