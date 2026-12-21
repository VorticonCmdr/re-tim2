/* 0A83:0001. Translate sound IDs into CD tracks and resume background music. */
#include "sound.h"

int mscdex_drive(void);
int mscdex_play(int);
void mscdex_stop(void);
int mscdex_playing(void);
unsigned random_word(void);

extern int cd_current, cd_available, cd_requested, cd_suspended, cd_track;

void init_cd(int a, int b)
{
    (void)a;
    (void)b;
    cd_available = mscdex_drive();
}

void stop_cd(void)
{
    mscdex_stop();
}

char cd_drive(void)
{
    return mscdex_drive();
}

int cd_play(register int id)
{
    register int i;

    if (cd_available && cd_current != id) {
        for (i = 0; cd_tracks[i].id && cd_tracks[i].id != id; i++) ;
        if (!cd_tracks[i].id) {
            if (!id || (id > 1000 && cd_current > 1000)) {
                cd_pause();
                cd_requested = 0;
            }
            return 0;
        }
        if ((cd_suspended || stream_active(0) || !sound_enabled(1000, -2)) && id >= 1000) {
            cd_requested = id;
            return cd_requested;
        }
        cd_pause();
        if (mscdex_play(cd_tracks[i].track)) {
            cd_current = id;
            cd_track = cd_tracks[i].track;
            if (id >= 1000) cd_requested = cd_current;
        } else if (id >= 1000) cd_requested = 0;
    }
    return cd_current;
}

void cd_pause(void)
{
    if (cd_current) {
        mscdex_stop();
        cd_current = 0;
    }
}

int cd_state(register int state)
{
    if (state == 1) {
        cd_suspended = 1;
        if (!cd_requested) cd_requested = cd_current;
        cd_pause();
    } else if (!state) {
        cd_suspended = 0;
        update_cd(0);
    }
    return cd_suspended;
}

void update_cd(int mode)
{
    register int track, i;
    int previous;

    if (mode >= 1 && mode <= 3) cd_mode = mode;
    if (!cd_available || cd_suspended) return;
    track = 0;
    if (cd_current && !mscdex_playing()) {
        cd_current = 0;
        for (i = 0; cd_tracks[i].id && cd_tracks[i].id != cd_requested; i++) ;
        switch (cd_mode) {
        case 2: /* Sequential playback. Wrap to the first ID on failure. */
            track = cd_tracks[i].track;
            while (track++) {
                for (i = 0; cd_tracks[i].id && cd_tracks[i].track != track; i++) ;
                if (cd_tracks[i].id && cd_play(cd_tracks[i].id)) break;
                i = track = 0;
            }
            cd_requested = cd_tracks[i].id;
            break;
        case 3: /* Shuffle without immediately repeating the last track. */
            previous = cd_tracks[i].track;
            for (;;) {
                while ((track = random_word() % 19) == previous) ;
                for (i = 0; cd_tracks[i].id && cd_tracks[i].track != track; i++) ;
                if (cd_tracks[i].id && cd_play(cd_tracks[i].id)) break;
                if (cd_tracks[i].id && i < 2) {
                    i = 0;
                    break;
                }
            }
            cd_requested = cd_tracks[i].id;
            break;
        }
    }
    if (!cd_current && cd_requested >= 1000) cd_play(cd_requested);
}

int cd_busy(void)
{
    if (!cd_available || cd_suspended || (cd_current && !mscdex_playing())) return 0;
    return cd_requested;
}
