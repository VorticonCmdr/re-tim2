#ifndef TIM2_PROFESOR_H
#define TIM2_PROFESOR_H

/* Public entry order in overlay 63. A zero widget ID skips display setup. */
void open_professor(int, unsigned);
int close_professor(void);
int professor_loaded(void);
void play_voice(unsigned);
void stop_professor(void);

#endif
