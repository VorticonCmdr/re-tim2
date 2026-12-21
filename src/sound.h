#ifndef TIM2_SOUND_H
#define TIM2_SOUND_H

int open_sound(int, int, char *, char *);
void stop_sound(void);
int load_sound(unsigned);
int release_sound(unsigned);
int play_sound(unsigned, unsigned, int, int);
int halt_sound(unsigned);
int sound_enabled(unsigned, int);
int sound_volume(int);
long sound_position(unsigned);
int sound_state(unsigned, int);
int queue_enabled(int);
void process_sounds(void);

int start_stream(unsigned);
void close_stream(void);
void reset_stream(void);
int stream_active(int);
int stream_load(int, int);
int stream_play(int, int, int);
long stream_position(void);
int stream_range(char far *, long, long);

#endif
