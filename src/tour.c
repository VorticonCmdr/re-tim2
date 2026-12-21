/* Overlay 75. Guided tour selection and replay interruption. */
#include "iface.h"
#include "files.h"
#include "progress.h"
#include "profesor.h"
#include "backdrop.h"
#include "help.h"
#include "replay.h"

#define TOUR_GROUP 28000
#define TOUR_BOX 28001
#define TOUR_HELP 28003
#define TOUR_DONE 28004
#define FIRST_TOUR 28005
#define TOUR_PROFESSOR 28012
#define TOUR_ID 65124U

extern Widget far tour_widget;
extern int video_rows, input_seen, tour_result;
extern char *progress_file, tour_path[PATH_SIZE];

int set_mouse_flags(int);
void select_default_cursor(void);
void update_mouse_bounds(int);
void run_dialog(int *, void (*)(unsigned), int);
void close_dialog(int, int, WidgetPtr);
int sprintf(char *, const char *, ...);

/* BCC -Y allocates the public stubs in reverse declaration order. */
void show_tour(void);
void tour_event(unsigned);
void draw_tour(WidgetPtr);
int tour_input(WidgetPtr, int);

void show_tour(void)
{
    WidgetPtr box;
    char name[14];
    int order[] = {FIRST_TOUR, 28006, 28007, 28008, 28009, 28010, TOUR_DONE, TOUR_HELP, 0};

    if (modal_b) set_recording(0, 0);
    if (modal_a) set_replay(0, 0);
    /* On re-entry the replay has replaced the active progress file. */
    if (find_widget(TOUR_ID)) {
        remove_widget(TOUR_ID, 0);
        load_progress(tour_path);
    } else
        far_copy(tour_path, progress_file);

    select_default_cursor();
    set_mouse_flags(1);
    if (!load_interface("TOUR.ITF", 0)) return;
    box = find_widget(TOUR_BOX);
    move_interface(TOUR_HELP, (screen_width - box->bounds.w) / 2 - box->bounds.x,
                   (screen_height + video_rows - box->bounds.h) / 2 - box->bounds.y);
    box = find_widget(TOUR_GROUP);
    box->bounds.x = box->bounds.y = 0;
    open_backdrop(TOUR_BOX, "sign_in.bmp", 2);
    enable_widget(TOUR_HELP, 0x8000);
    open_professor(TOUR_PROFESSOR, 0);
    widget_order(FIRST_TOUR, TOUR_DONE, order);
    draw_field(TOUR_GROUP);
    run_dialog(&tour_result, tour_event, level_number);
    close_dialog(TOUR_GROUP, 1, 0);
    close_backdrop();
    unload_interface(0, level_number);
    close_professor();

    if (tour_result != TOUR_DONE) {
        new_progress("TIM.SAV", 0);
        sprintf(name, "TOUR%d.REC", tour_result & 15);
        set_mouse_flags(0);
        if (set_replay(name, 1)) {
            tour_widget.flags = ALWAYS_CALL;
            tour_widget.draw = draw_tour;
            tour_widget.callback = tour_input;
            tour_widget.next = tour_widget.prev = 0;
            tour_widget.group = 65531U;
            tour_widget.id = TOUR_ID;
            add_widget(&tour_widget);
            input_seen = 0;
        }
    }
    mode = 7;
}

void tour_event(register unsigned id)
{
    switch (id) {
    case TOUR_HELP:
        update_mouse_bounds(TOUR_GROUP);
        show_help(TOUR_BOX);
        draw_field(TOUR_GROUP);
        break;
    case TOUR_DONE:
        tour_result = id;
        break;
    case FIRST_TOUR: case 28006: case 28007: case 28008: case 28009: case 28010:
        tour_result = id - FIRST_TOUR + 1;
        break;
    }
}

int tour_input(WidgetPtr w, int event)
{
    (void)w;
    (void)event;
    if (input_active || input_seen) {
        input_active = 0;
        input_seen = 1;
        return STOP_DISPATCH | NOTIFY;
    }
    return 0;
}

/* The replay widget monitors input without painting anything. */
void draw_tour(WidgetPtr w)
{
    (void)w;
}
