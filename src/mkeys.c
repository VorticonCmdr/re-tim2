/* 30FC:0A39. Publish the latched mouse events and translate keypresses
   before invoking the two optional input hooks. */
extern int mouse_x, mouse_y, raw_x, raw_y, two_player, input_active;
extern int polling_buttons, key_motion;
extern WidgetPtr capture;
int read_key(void);
int key_pressed(int);
unsigned char translate_key(unsigned char, int);
void poll_mouse(int *, int *);
void move_mouse(int, int);
int mouse_button(int);
void get_position(int *, int *);
int button_event(int, int);

void read_input(void)
{
    int x, y;
    if (mouse_ready) {
        get_position(&x, &y);
        pointer_x = x;
        pointer_y = y;
    } else {
        pointer_x = cursor_x;
        pointer_y = cursor_y;
    }
    ms_lock = 2;
    buttons = ms_left;
    other_buttons = ms_right;
    ms_left &= 9;
    ms_right &= 9;
    restrict_mouse = mouse_visible;
    ms_lock = 0;
    key_down = read_key();
    key_code = key_down & 0x7f;
    scan_code = (unsigned)key_down >> 8;
    modifiers = 0;
    if (key_pressed(0x1d) || (key_down & 0x80)) modifiers |= 1;
    if (key_pressed(0x38)) {
        modifiers |= 2;
        if (key_pressed(0xe0)) modifiers |= 8;
    }
    if (key_pressed(0x2a) || key_pressed(0x36)) modifiers |= 4;
    if ((key_down & 0x80) && (unsigned)key_code >= 'A') key_code -= 64;
    else key_code = translate_key(key_code, modifiers);
    input_active = buttons || other_buttons || key_down;
    if (modal_b) modal_b();
    if (modal_a) modal_a();
}

void get_position(int *x, int *y)
{
    poll_mouse(&raw_x, &raw_y);
    if (two_player) mouse_visible = 0;
    else if (!ms_flipping) mouse_visible = video_rows && raw_y >= screen_height;
    if (mouse_visible) {
        raw_y -= raw_y >= screen_height ? screen_height : raw_y;
        if (raw_y >= video_rows) raw_y = video_rows - 1;
    }
    if (x) *x = raw_x < 0 ? 0 : raw_x >= screen_width ? screen_width - 1 : raw_x;
    if (y) *y = raw_y < 0 ? 0 : raw_y >= screen_height ? screen_height - 1 : raw_y;
}

int mouse_position(int x, int y)
{
    if (x < 0 || y < 0 || x >= screen_width || y >= screen_height + video_rows)
        return 0;
    move_mouse(x, y);
    paint_cursor(0);
    return 1;
}

void clear_buttons(void)
{
    ButtonState far *b;
    int i;
    ms_lock = 2;
    b = ms_button;
    for (i = 2; i; b++, i--) {
        b->event = 0;
        b->down = 0;
        b->clicks = 0;
        b->ticks = 0;
    }
    ms_left = ms_right = 0;
    buttons = other_buttons = 0;
    ms_lock = 0;
}

int set_mouse_flags(int flags)
{
    int old = ms_flags;
    ms_flags = flags;
    return old;
}

void select_cursor(int frame)
{
    int old = ms_page[0].requested;
    if (frame < ms_count && old != HIDDEN &&
        ms_frames[frame]->width == ms_frames[old]->width &&
        ms_frames[frame]->height == ms_frames[old]->height) {
        ms_page[0].requested = frame;
        ms_page[0].drawn = frame;
        ms_replace = 1;
        move_mouse(cursor_x, cursor_y + (mouse_visible ? screen_height : 0));
        ms_replace = 0;
    }
}

void mouse_speed(int speed)
{
    if (speed > 0 && speed < 32) {
        asm mov cx,speed
        asm mov dx,cx
        _AX = 15;
        asm int 33h
    }
}

void mouse_callback(void)
{
    if (!in_mouse_callback++ && !(ms_lock & 1)) paint_cursor(0);
    in_mouse_callback--;
    ms_from_mouse = 1;
    poll_buttons();
    ms_from_mouse = 0;
}

/* The timer also drives keypad movement. Shift quadruples the step.
   Keep the held and drag bits until read_input consumes the click bits. */
void poll_buttons(void)
{
    int scale, event, down;
    if (!polling_buttons++ && !(ms_lock & 2)) {
        key_motion = 0;
        if ((ms_flags & KEYBOARD_MOUSE) && !capture) {
            scale = key_pressed(0x2a) || key_pressed(0x36) ? 4 : 1;
            if (key_pressed(0x47) || key_pressed(0x4b) || key_pressed(0x4f)) {
                cursor_x -= ms_step * scale;
                key_motion |= 4;
            }
            if (key_pressed(0x49) || key_pressed(0x4d) || key_pressed(0x51)) {
                cursor_x += ms_step * scale;
                key_motion |= 8;
            }
            if (key_pressed(0x47) || key_pressed(0x48) || key_pressed(0x49)) {
                cursor_y -= ms_step * scale;
                key_motion |= 1;
            }
            if (key_pressed(0x4f) || key_pressed(0x50) || key_pressed(0x51)) {
                cursor_y += ms_step * scale;
                key_motion |= 2;
            }
            if (key_motion) move_mouse(cursor_x, cursor_y);
        }
        down = mouse_ready && mouse_button(0);
        event = key_pressed(0x39) || key_pressed(0x1c) || key_pressed(0x52) ||
                key_pressed(0x4e) || key_pressed(0x4c);
        down |= (ms_flags & KEYBOARD_MOUSE) && event && !capture;
        event = button_event(0, down);
        if (event <= 1) event = ms_left & ~8;
        ms_left = (event & ~1) | down;

        down = mouse_ready && mouse_button(1);
        event = 0;
        down |= (ms_flags & KEYBOARD_MOUSE) && event;
        event = button_event(1, down);
        if (event <= 1) event = ms_right & ~8;
        ms_right = (event & ~1) | down;
    }
    polling_buttons--;
}
