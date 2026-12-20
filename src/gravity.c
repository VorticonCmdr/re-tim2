/* Overlay 58. Gravity, air density and drawing color. */
#include "iface.h"
#include "help.h"

#define GRAVITY_BOX 18000
#define DENSITY_TRACK 18003
#define GRAVITY_TRACK 18004
#define DENSITY_KNOB 18005
#define GRAVITY_KNOB 18006
#define DONE 18007
#define HELP 18010
#define SWATCH 18011
#define PREV_COLOR 18012
#define NEXT_COLOR 18013

extern int level_state, mouse_y;
extern int slider_offset, gravity_done, new_gravity, new_density;

void select_default_cursor(void);
void update_mouse_bounds(int);
void run_dialog(int *, void (*)(unsigned), int);
void close_dialog(int, int, WidgetPtr);

void show_gravity_box(void);
void gravity_event(unsigned);
int gravity_slider(WidgetPtr, int);
void draw_swatch(WidgetPtr);

int new_color = 11;

void show_gravity_box(void)
{
    int order[] = {NEXT_COLOR, PREV_COLOR, HELP, DONE, GRAVITY_KNOB, DENSITY_KNOB, 0};

    select_default_cursor();
    if (!load_interface("GRAVITY.ITF", 0)) return;
    widget_order(NEXT_COLOR, DONE, order);
    bind_widget(GRAVITY_TRACK, gravity_slider, 0);
    bind_widget(GRAVITY_KNOB, gravity_slider, 0);
    bind_widget(DENSITY_TRACK, gravity_slider, 0);
    bind_widget(DENSITY_KNOB, gravity_slider, 0);
    enable_widget(GRAVITY_TRACK, 0x8000);
    enable_widget(DENSITY_TRACK, 0x8000);
    enable_widget(HELP, 0x8000);
    bind_widget(SWATCH, 0, draw_swatch);

    new_gravity = gravity;
    new_density = air_density;
    new_color = player_color;
    gravity_slider(find_widget(GRAVITY_KNOB), 2);
    gravity_slider(find_widget(DENSITY_KNOB), 2);
    draw_field(GRAVITY_BOX);
    run_dialog(&gravity_done, gravity_event, level_number);
    close_dialog(GRAVITY_BOX, 1, 0);
    unload_interface(0, level_number);

    if (gravity != new_gravity || air_density != new_density || player_color != new_color)
        level_state = 1;
    gravity = new_gravity;
    air_density = new_density;
    update_part_forces();
    player_color = new_color;
}

void gravity_event(unsigned id)
{
    switch (id) {
    case DONE: case 65124U:
        gravity_done = 1;
        break;
    case HELP:
        update_mouse_bounds(GRAVITY_BOX);
        show_help(GRAVITY_BOX);
        draw_field(GRAVITY_BOX);
        break;
    case PREV_COLOR:
        new_color--;
        if (new_color < 1) new_color = 15;
        set_widget_dirty(SWATCH, 0, 2);
        if (mode == 1 || mode == 6) level_state = 1;
        break;
    case NEXT_COLOR:
        new_color++;
        if (new_color > 15) new_color = 1;
        set_widget_dirty(SWATCH, 0, 2);
        if (mode == 1 || mode == 6) level_state = 1;
        break;
    }
}

int gravity_slider(WidgetPtr w, int event)
{
    WidgetPtr knob, track;
    int limit, knob_id, track_id, travel;
    register int y;
    register int *value;

    if (mode != 1 && mode != 6) {
        if (event && (buttons & 2) && mode != 3) {
            update_mouse_bounds(GRAVITY_BOX);
            show_dialog(0, 31137, 31107, 0, 300);
            draw_field(GRAVITY_BOX);
        }
        return 0;
    }
    /* Only the four bindings above call this handler. BCC subtracts
       the first ID in AX before indexing the jump table with BX. */
    _AX = w->id;
    switch (_AX -= DENSITY_TRACK) {
    case GRAVITY_TRACK - DENSITY_TRACK:
    case GRAVITY_KNOB - DENSITY_TRACK:
        value = &new_gravity;
        knob_id = GRAVITY_KNOB;
        track_id = GRAVITY_TRACK;
        limit = 512;
        break;
    case DENSITY_TRACK - DENSITY_TRACK:
    case DENSITY_KNOB - DENSITY_TRACK:
        value = &new_density;
        knob_id = DENSITY_KNOB;
        track_id = DENSITY_TRACK;
        limit = 128;
        break;
    }
    if ((knob = find_widget(knob_id)) == 0 || (track = find_widget(track_id)) == 0)
        return 0;
    travel = track->bounds.h - knob->bounds.h;
    if (event == 2) {
        /* Initialization uses unsigned division. Dragging uses signed division. */
        knob->bounds.y = track->bounds.y + (unsigned long)*value * travel / limit;
        return 0;
    }
    if (knob != capture) {
        slider_offset = w == track ? knob->bounds.h / 2 : mouse_y - knob->bounds.y;
        capture = knob;
    }
    y = (!buttons ? mouse_y : pointer_y) - slider_offset;
    if (track->bounds.y > y) y = track->bounds.y;
    if (track->bounds.y + travel < y) y = track->bounds.y + travel;
    if (knob->bounds.y != y) {
        knob->bounds.y = y;
        knob->dirty = 2;
        track->dirty = 2;
    }
    *value = (long)(y - track->bounds.y) * limit / travel;
    if (!buttons) {
        capture = 0;
        return NOTIFY;
    }
    return STOP_DISPATCH;
}

void draw_swatch(WidgetPtr w)
{
    if (!w || (w->flags & DISABLED)) return;
    port_left = w->bounds.x;
    port_right = w->bounds.x + w->bounds.w - 1;
    port_top = w->bounds.y;
    port_bottom = w->bounds.y + w->bounds.h - 2;
    pen_color = fill_color = new_color;
    fill_style = 1;
    fill_box(w->bounds.x + 6, w->bounds.y + 6, w->bounds.w - 10, w->bounds.h - 7);
    reset_clip();
}
