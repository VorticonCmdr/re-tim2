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

typedef struct CDTrack {
    int id, track;
} CDTrack;

extern CDTrack cd_tracks[];
extern int cd_mode;
void init_cd(int, int);
void stop_cd(void);
char cd_drive(void);
int cd_play(int);
void cd_pause(void);
int cd_state(int);
void update_cd(int);
int cd_busy(void);

int start_stream(unsigned);
void close_stream(void);
void reset_stream(void);
int stream_active(int);
int stream_load(int, int);
int stream_play(int, int, int);
long stream_position(void);
int stream_range(char far *, long, long);

#endif
