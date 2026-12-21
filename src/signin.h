#ifndef TIM2_SIGNIN_H
#define TIM2_SIGNIN_H
#include "iface.h"

/* BCC -Y allocates the public stubs in reverse declaration order. */
void sign_in(void);
void list_players(void);
void signin_event(unsigned);
void draw_players(WidgetPtr);
int player_input(WidgetPtr, int);
int open_signin(void);

#endif
