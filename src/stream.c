/* 36A0:1EF1. Find a stream buffer that stays within one 64K DMA page.
   Hold rejected blocks until the search ends, then free them in reverse. */
#include "sound.h"

void far *stream_buffer = 0;
char stream_name[] = "SX_0000.RAW";
extern void far *audio_driver;
extern int sample_rate;
extern long stream_ticks;
extern unsigned char streaming;
extern unsigned stream_size;
extern int stream_id, stream_priority, stream_timer;

void set_sample_rate(int);
void pump_stream(void);
void prepare_stream(char far *, long, long, void far *, long);
void prime_stream(void);
void play_stream(void);
void stop_stream(void);
long sample_position(void);
void locate_resource(char *, char *, long *, long *);
void far *alloc_pixels(long, int, int);
void free_pixels(void far *);
int resize_block(void far *, long);
int install_tick(void (*)(void), int);
void remove_tick(int);
void stream_tick(void);
int load_stream_file(char far *, int);

int start_stream(unsigned size)
{
    void far *block, far *selected = 0;
    long available, address, offset;
    void far *held[100];
    register int i;
    if (!audio_driver) return 0;
    if (!size) size = 10241;
    if (streaming) close_stream();
    set_sample_rate(sample_rate);
    for (i = 0; i < 100 && !selected; i++) {
        available = (long)alloc_pixels(-1L, 0, 0);
        if (available && size <= available) {
            block = alloc_pixels(available, 0, 0);
            if (!block) continue;
            address = ((long)(unsigned)((unsigned long)block >> 16) << 4) + (unsigned)block;
            offset = (unsigned)address;
            if (size + offset < 65536L && !resize_block(block, size)) {
                selected = block;
                held[i] = 0;
            } else {
                offset = 65536L - offset;
                if (offset > 16) resize_block(block, offset - 16);
                held[i] = block;
            }
        }
    }
    /* As in the original, an unsuccessful allocation can leave an
       uninitialized slot in this cleanup loop. */
    while (i--)
        if (held[i]) free_pixels(held[i]);
    if (selected) {
        stream_buffer = selected;
        stream_size = size;
        streaming = 1;
        stream_timer = install_tick(stream_tick, 4);
    }
    return selected ? 1 : 0;
}

void close_stream(void)
{
    if (stream_timer) {
        remove_tick(stream_timer);
        stream_timer = 0;
    }
    if (streaming) {
        reset_stream();
        pump_stream();
        sample_rate = 11025;
        set_sample_rate(sample_rate);
        if (stream_buffer) {
            free_pixels(stream_buffer);
            stream_buffer = 0;
            stream_size = 0;
        }
        streaming = 0;
    }
}

void reset_stream(void)
{
    stream_ticks = 0;
    if (streaming) stop_stream();
}

int stream_load(register int id, int probe)
{
    int result = 0;
    if (streaming) {
        stream_name[3] = '0' + id / 1000;
        stream_name[4] = '0' + id % 1000 / 100;
        stream_name[5] = '0' + id % 100 / 10;
        stream_name[6] = '0' + id % 10;
        result = load_stream_file(stream_name, probe);
        if (result) stream_id = id;
    }
    return result;
}

int load_stream_file(char far *name, int probe)
{
    long length, start;
    char far *src;
    char path[14];
    register char *dst;
    int result = 0;
    if (streaming) {
        src = name;
        dst = path;
        while ((*dst++ = *src++) != 0) ;
        start = length = 0;
        locate_resource(path, path, &start, &length);
        name = path;
        if (probe) return length ? 1 : 0;
        stream_id = 0;
        if (length) {
            reset_stream();
            prepare_stream(name, start, length, stream_buffer, stream_size);
            prime_stream();
            stream_ticks = 0;
            stream_id = -1;
            result = 1;
        }
    }
    stream_ticks = 0;
    return result;
}

int stream_play(register int id, register int priority, int restart)
{
    if (streaming || stream_ticks) {
        if (streaming) {
            if (priority < stream_priority && stream_active(0)) return 0;
            if ((!id || id == stream_id) && !restart && stream_active(id)) return 1;
            if (id && !stream_load(id, 0)) return 0;
            if (stream_id) play_stream();
            stream_priority = priority;
            return 1;
        }
    }
    return 0;
}

int stream_active(register int id)
{
    if (!streaming || (id && id != stream_id)) {
        if (!streaming && stream_id) return stream_ticks ? 1 : 0;
        return 0;
    }
    return sample_position() != -1L ? 1 : 0;
}

long stream_position(void)
{
    if (!streaming) return stream_ticks ? stream_ticks : -1L;
    return sample_position();
}

int stream_range(char far *name, long start, long length)
{
    if (streaming && name && length) {
        reset_stream();
        prepare_stream(name, start, length, stream_buffer, stream_size);
        play_stream();
        stream_ticks = 0;
        stream_id = -1;
        return 1;
    }
    return 0;
}

void stream_tick(void)
{
    if (streaming && audio_driver) pump_stream();
    else if (stream_ticks) stream_ticks += 185;
}
