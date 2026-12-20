/* 1FAD:0997. Pending requests and playing sounds share ten slots. */
#include "sound.h"

#define QUEUE_SIZE 10
enum { START, STOP, PLAYING };

typedef struct SoundRequest {
    unsigned id, priority;
    int restart, state;
} SoundRequest;

typedef char check_request_size[sizeof(SoundRequest) == 8 ? 1 : -1];
extern SoundRequest requests[QUEUE_SIZE];

int enqueue_sound(unsigned id, unsigned priority, int restart, int play)
{
    SoundRequest far *p, far *slot;
    int i;
    if (!sound_ready) return 0;
    slot = 0;
    for (p = requests, i = QUEUE_SIZE; i; p++, i--) {
        if (play && p->state == play && p->id >= 2000 && p->id < 4000 &&
                id >= 2000 && id < 4000) {
            if (p->priority > priority) return 0;
            slot = p;
            break;
        }
        if (p->id == id && (play ? START : STOP) == p->state) {
            slot = p;
            break;
        }
        if (!p->id && !slot) slot = p;
    }
    if (!slot) return 0;
    slot->id = id;
    slot->priority = priority;
    slot->restart = restart;
    slot->state = play ? START : STOP;
    return 1;
}

void clear_sound_queue(void)
{
    SoundRequest far *p;
    int i;
    if (sound_ready) {
        for (p = requests, i = QUEUE_SIZE; i; p++, i--)
            if (p->state == START || p->state == STOP) p->id = 0;
        process_sounds();
    }
}

void process_sounds(void)
{
    SoundRequest far *p, far *q;
    int saved, i, j;
    if (!sound_ready) return;
    saved = queued;
    queued = 0;

    /* Cancel pending starts before releasing a playing instance. */
    for (p = requests, i = QUEUE_SIZE; i; p++, i--) {
        if (p->id && p->state == STOP)
            for (q = requests, j = QUEUE_SIZE; j; q++, j--)
                if (q->id == p->id && q->state == START) {
                    q->id = p->id = 0;
                    break;
                }
        if (p->id && p->state == STOP)
            for (q = requests, j = QUEUE_SIZE; j; q++, j--)
                if (q->id == p->id && q->state == PLAYING) {
                    release_sound(p->id);
                    q->id = p->id = 0;
                    break;
                }
        if (p->id && p->state == STOP) p->id = 0;
    }

    /* Effects below 1000 must be requested again each frame. */
    for (p = requests, i = QUEUE_SIZE; i; p++, i--) {
        if (p->id && p->id < 1000 && p->state == PLAYING) {
            for (q = requests, j = QUEUE_SIZE; j; q++, j--)
                if (q->id == p->id && q->state == START) {
                    q->restart = 0;
                    break;
                }
            if (!j) {
                halt_sound(p->id);
                p->id = 0;
            }
        }
    }

    for (p = requests, i = QUEUE_SIZE; i; p++, i--) {
        if (p->id && p->state == START)
            for (q = requests, j = QUEUE_SIZE; j; q++, j--)
                if (q->id == p->id && q->state == PLAYING) {
                    if (p->restart) {
                        halt_sound(p->id);
                        play_sound(p->id, p->priority, p->restart, 1);
                    }
                    p->id = 0;
                    break;
                }
        if (p->id && p->state == START) {
            play_sound(p->id, p->priority, p->restart, 1);
            p->state = PLAYING;
        }
    }

    for (p = requests, i = QUEUE_SIZE; i; p++, i--) {
        if (p->id && p->state == PLAYING && !sound_position(p->id)) {
            if (paused[p->id / 1000]) p->state = START;
            else {
                release_sound(p->id);
                p->id = 0;
            }
        }
    }
    queued = saved;
}

int sound_priority(unsigned id)
{
    int i;
    if (id >= 4000 && id <= 4999) return 1000;
    if (id < 3000 || id > 3999) return 0;
    for (i = 63; i; --i)
        if (priorities[i] == id) break;
    return i;
}
