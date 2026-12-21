#ifndef TIM2_BACKDROP_H
#define TIM2_BACKDROP_H

extern int backdrop_active;

/* BCC -Y allocates the public stubs in reverse declaration order. */
void open_backdrop(int, char *, int);
void close_backdrop(void);
void draw_backdrop(int);

#endif
