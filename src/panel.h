#ifndef TIM2_PANEL_H
#define TIM2_PANEL_H

extern int menu_edit;

/* Reverse declaration order gives the seven resident entry slots. */
void show_panel(void);
void hide_panel(void);
void panel_event(int);
void set_panel_toggle(int);
void lock_parts(int);
void unlock_parts(int);
void close_panel(void);

#endif
