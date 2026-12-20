/* 1562:0002. Input state and the M/S sound shortcuts. */
#include "field.h"

extern int mouse_x, mouse_y;
extern int input_active, input_seen, restrict_mouse, mode_flag;
extern volatile int cursor_ticks;
extern WidgetPtr capture;

void read_input(void);
int turn_0336(int);
int sound_mute(int, int);
void play_sound(int, int, int, int);
void set_delay(int);

void poll_input(void)
{
    cursor_mode(-3, 0);
    read_input();
    if (buttons & 4)
        buttons |= 2;
    if ((buttons | other_buttons) & 6) {
        pointer_x = mouse_x;
        pointer_y = mouse_y;
    }
    if (input_active)
        input_seen = 1;
    if (restrict_mouse && (mode != 3 || mode_flag) &&
        (action == 0x2000 || tool == 9 || !turn_0336(0)))
        pointer_y = screen_height;
    if ((modal_a || modal_b) && ((buttons | other_buttons) & 2)) {
        cursor_mode(40, -1);
        cursor_mode(-3, 0);
        cursor_ticks = 60;
        while (cursor_ticks) {
        }
    }
    if (modal_a && (input_active || input_seen) && capture) {
        if (capture->callback)
            capture->callback(capture, 2);
        capture = 0;
    }
    if (!modal_a && !modal_b && (modifiers & 1)) {
        switch (scan_code) {
        case 0x32:
            if (!find_widget(15000))
                if (!sound_mute(1000, !sound_mute(1000, -1)))
                    play_sound(sound_id, 0, 0, 1);
            break;
        case 0x1f:
            if (!find_widget(15000))
                sound_mute(3000, !sound_mute(3000, -1));
            break;
        }
    }
}

void wait_release(void)
{
    do {
        poll_input();
        set_delay(3);
    } while (((buttons | other_buttons) & 2) || key_down);
}
