/* Overlay 63. Professor animation and indexed CD voice tracks. */
#include "profesor.h"
#include "iface.h"
#include "sound.h"

#define PAGE_UP 23119
#define PAGE_DOWN 23120
#define VOICES_PER_FILE 500
#define SAMPLE_RATE 11025L
#define END_CUE 0xffff
#define SPEECH_CUE 16
#define IDLE_COUNT 13

typedef struct VoiceCue {
    int pose;
    unsigned tick;
} VoiceCue;

extern char cd_letter, voice_path[20];
extern int dialog_delay, timer_67fd, professor_refs;
extern int speech_frame, mouth_frame, idle_frame, idle_choice;
extern int speech_anim, idle_anim, voice_step;
extern unsigned voice_id, voice_chain;
extern int voice_playing, voice_delay;
extern unsigned long voice_ticks;
extern VoiceCue far *voice_cues, far *next_cue;
extern char *voice_file;
extern long voice_start, voice_length;

int load_animation(char *);
void free_animation(int);
int find_resource(char far *);
unsigned random_word(void);
int cd_state(int);
char far *far_copy(char far *, const char far *);
int open_output(char *, char *);
int close_output(int);
int resource_seek(int, long, int);
long resource_tell(int);
int read_i16(int);
unsigned read_u16(int);
unsigned long read_u32(int);
void far *allocate(unsigned long, int, int);
void deallocate(void far *);
int __abs__(int);

void draw_professor(WidgetPtr);
int professor_event(WidgetPtr, int);
void finish_voice(void);
int load_voice(unsigned);

unsigned elapsed_ticks = 0xffff;
int has_voice = 1;
int speech_tags[] = {5, 25, 7, 10, 49, 52, 55, 70, 60, 61, 172};
int mouth_tags[] = {27, 34, 30, 33, 35, 37, 26, 31, 38, 28, 40, 39, 29, 36, 32, 27};
int idle_tags[IDLE_COUNT] = {32, 32, 33, 34, 31, 15, 19, 30, 22, 23, 25, 26, 27};
char *voice_names[23] = {
    0, 0, 0, 0, 0, 0, 0, 0,
    "PROFESOR.VOC", "HELP.VOC", "GOALS.VOC", "HINT1.VOC",
    "HINT2.VOC", "HINT3.VOC", "HINT4.VOC", "HINT5.VOC",
    "HINT6.VOC", "HINT7.VOC", "HINT8.VOC"
};

void open_professor(register int id, register unsigned voice)
{
    WidgetPtr w = id ? find_widget(id) : 0;
    if (id && !w) return;
    professor_refs++;
    if (!idle_anim) idle_anim = load_animation("PROFAMBT.ANM");
    if (!speech_anim) speech_anim = load_animation("PROFSPCH.ANM");
    if (!idle_anim || !speech_anim) return;
    get_bitmap(find_resource("PROFESR1.BMP"), 0);
    get_bitmap(find_resource("PROFESR2.BMP"), 0);
    get_bitmap(find_resource("PROFESR3.BMP"), 0);
    voice_step = 0;
    reset_stream();
    load_voice(voice);
    voice_id = voice;
    voice_chain = voice;
    voice_delay = 4;
    elapsed_ticks = 0xffff;
    voice_playing = 0;
    if (w) {
        w->flags |= ALWAYS_CALL;
        w->draw = draw_professor;
        w->callback = professor_event;
        speech_frame = mouth_frame = idle_frame = 0;
        professor_event(w, 0);
    }
}

/* Borland emits these shared sequences inline at each call site. */
#define RESTORE_SOUND() \
    cd_state(0); \
    sound_state(0, 0); \
    sound_state(1000, 0); \
    sound_state(2000, 0); \
    sound_state(3000, 0)

int close_professor(void)
{
    if (professor_refs && !--professor_refs) {
        free_animation(idle_anim);
        free_animation(speech_anim);
        idle_anim = speech_anim = 0;
    }
    deallocate(voice_cues);
    if (voice_playing) reset_stream();
    voice_playing = 0;
    RESTORE_SOUND();
    idle_frame = anim_start(idle_anim, idle_tags[0]);
    speech_frame = 0;
    mouth_frame = 0;
    voice_cues = 0;
    dialog_delay = 3;
    return professor_refs;
}

int professor_loaded(void)
{
    return idle_anim || speech_anim;
}

#define INTERRUPTED (capture && capture->id != PAGE_UP && capture->id != PAGE_DOWN)

void draw_professor(WidgetPtr w)
{
    WidgetAnim far *anim;
    register int x, y;

    if (w->flags & DISABLED) return;
    port_top = w->bounds.y;
    port_bottom = w->bounds.y + w->bounds.h - 1;
    port_left = w->bounds.x & ~7;
    port_right = (w->bounds.x + w->bounds.w - 1) | 7;
    pen_color = fill_color = 11;
    fill_style = 1;
    fill_box(w->bounds.x, w->bounds.y, w->bounds.w, w->bounds.h);
    if (INTERRUPTED) professor_event(w, 0);
    anim = ANIM(w);
    x = w->bounds.x + anim->x;
    y = w->bounds.y + anim->y;
    /* The original recomputes this pointer before testing idle_frame. */
    anim = ANIM(w);
    if (idle_frame)
        draw_anim(idle_anim, idle_frame, x - 396, y, 2);
    else {
        draw_anim(speech_anim, speech_frame, x - 396, y, 2);
        draw_anim(speech_anim, mouth_frame, x - 396, y, 2);
    }
    reset_clip();
}

#define START_SPEECH() \
    speech_frame = anim_start(speech_anim, speech_tags[0]); \
    mouth_frame = anim_start(speech_anim, mouth_tags[0]); \
    idle_frame = 0

#define PLAY_LOADED() \
    play_voice(0); \
    voice_step = 0; \
    voice_ticks = 0; \
    dialog_delay = 0

int professor_event(WidgetPtr w, int active)
{
    long position;
    register unsigned tick;
    register int choice;
    int previous, delta;

    if (w->flags & DISABLED) return 0;
    if (INTERRUPTED) {
        idle_frame = anim_start(idle_anim, idle_tags[0]);
        timer_67fd = 60;
        speech_frame = mouth_frame = 0;
        if (voice_playing) reset_stream();
        voice_playing = 0;
        w->dirty = 2;
        return 0;
    }
    if (voice_delay || (active && (buttons & 2))) {
        if (!voice_delay) load_voice(voice_id);
        START_SPEECH();
        if (!voice_delay || !--voice_delay) {
            PLAY_LOADED();
        }
    } else if (speech_frame) {
        /* Correct the timer from the stream and look one update ahead. */
        position = stream_position();
        if (position != -1) {
            tick = (position * 60 + SAMPLE_RATE / 2) / SAMPLE_RATE;
            if (tick && __abs__(tick - elapsed_ticks) < 4)
                elapsed_ticks = tick;
        }
        tick = position == -1 ? 0 : elapsed_ticks;
        if (tick) {
            delta = voice_ticks ? tick - voice_ticks : 0;
            voice_ticks = tick;
            tick += delta;
        }
        if (!stream_active(0) || !tick || !next_cue || next_cue->tick == END_CUE)
            finish_voice();
        else if (next_cue) {
            previous = speech_frame;
            for (; next_cue->tick < tick; next_cue++) {
                if (next_cue->tick == END_CUE || next_cue->pose < 0) {
                    finish_voice();
                    break;
                }
                if (next_cue->pose >= 27) continue;
                if (next_cue->pose >= SPEECH_CUE)
                    speech_frame = anim_start(speech_anim,
                        speech_tags[next_cue->pose - SPEECH_CUE]);
                else
                    mouth_frame = anim_start(speech_anim, mouth_tags[next_cue->pose]);
            }
            if (speech_frame == previous && frame_end(speech_anim, ++speech_frame))
                speech_frame = anim_start(speech_anim, speech_tags[0]);
        }
    } else if (idle_frame) {
        sound_state(3000, 0);
        dialog_delay = 3;
        if (frame_end(idle_anim, ++idle_frame)) {
            idle_frame = anim_start(idle_anim, idle_tags[0]);
            if (!timer_67fd) {
                choice = idle_choice;
                while (choice == idle_choice)
                    choice = random_word() % IDLE_COUNT;
                idle_frame = anim_start(idle_anim, idle_tags[choice]);
                idle_choice = choice;
                timer_67fd = random_word() % 240 + 120;
            }
        }
    }
    w->dirty = 2;
    return 0;
}

#define STOP_SPEECH() \
    speech_frame = mouth_frame = 0; \
    idle_frame = anim_start(idle_anim, idle_tags[0]); \
    timer_67fd = 60; \
    if (voice_playing) reset_stream(); \
    voice_playing = 0; \
    RESTORE_SOUND()

/* Four help entries have a second recording. Otherwise close the mouth
   before switching back to the ambient animation. */
void finish_voice(void)
{
    register int follow = 0, neutral;
    switch (voice_chain) {
    case 4563: follow = 4684; break;
    case 4584: follow = 4685; break;
    case 4587: follow = 4686; break;
    case 4606: follow = 4687; break;
    }
    if (follow && load_voice(follow)) {
        START_SPEECH();
        elapsed_ticks = 0;
        PLAY_LOADED();
        voice_chain = 0;
    } else follow = 0;
    if (!follow) {
        neutral = anim_start(speech_anim, mouth_tags[0]);
        if (mouth_frame == neutral) {
            STOP_SPEECH();
        } else mouth_frame = neutral;
    }
}

void play_voice(register unsigned voice)
{
    if (voice) load_voice(voice);
    if (voice_length) {
        cd_state(1);
        sound_state(1000, 1);
        sound_state(2000, 1);
        sound_state(3000, 1);
        stream_range(voice_file, voice_start, voice_length);
        voice_playing = 1;
        next_cue = voice_cues;
        elapsed_ticks = 0;
    }
}

void stop_professor(void)
{
    STOP_SPEECH();
}

int load_voice(unsigned voice)
{
    VoiceCue far *cue;
    unsigned count;
    register int file, n;

    if (voice_cues) {
        deallocate(voice_cues);
        voice_cues = 0;
    }
    if (!has_voice || !voice || modal_b || modal_a) {
        voice_length = 0;
        voice_start = 0;
        voice_file = "";
        return 0;
    }
    voice_path[0] = cd_letter;
    voice_path[1] = ':';
    far_copy(voice_path + 2, voice_names[voice / VOICES_PER_FILE]);
    cd_state(1);
    /* An open failure leaves the prior stream range intact. */
    if ((file = open_output(voice_path, "rb")) != 0) {
        count = read_u16(file);
        if (voice % VOICES_PER_FILE >= count) {
            close_output(file);
            voice_length = 0;
            voice_start = 0;
            voice_file = "";
            return 0;
        }
        resource_seek(file, (voice % VOICES_PER_FILE) * 4, 1);
        resource_seek(file, read_u32(file), 0);
        n = read_u32(file) / sizeof(VoiceCue);
        if (n) {
            if ((cue = voice_cues = allocate(n * sizeof(VoiceCue), 9, 1)) != 0) {
                /* Skip the leading word. The final tick has no pose. */
                read_i16(file);
                while (n--) {
                    cue->tick = read_i16(file);
                    if (cue->tick != END_CUE) cue->pose = read_i16(file);
                    else cue->pose = 0;
                    cue++;
                }
            } else resource_seek(file, n * 4, 1);
        }
        voice_length = read_u32(file);
        voice_start = resource_tell(file);
        voice_file = voice_path;
        close_output(file);
    }
    return voice_cues != 0;
}
