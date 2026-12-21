/* Overlay 78. Scrolling credits and the animated hands beside the text. */
#include "iface.h"
#include "mstate.h"
#include "backdrop.h"

#define CREDIT_GROUP 33000U
#define PLATFORM 33001U
#define HANDS 33004U
#define WINDOW 33005U
#define DONE 33006U
#define FIRST_CREDIT 13001

extern int credits_done, credits_scroll, credits_ticks, system_font;
extern void far *game_palette;
extern unsigned char text_color, text_background, text_mode;

void run_dialog(int *, void (*)(unsigned), int);
void close_dialog(int, int, WidgetPtr);
void select_default_cursor(void);
int font_slot_height(int);
int measure_text(Text);
void draw_text(Text, int, int);
void video_line(int, int, int, int);

/* BCC -Y allocates the public stubs in reverse declaration order. */
void credits(void);
void credits_event(unsigned);
int scroll_credits(WidgetPtr, int);
void draw_credits(WidgetPtr);
int animate_hands(WidgetPtr, int);

unsigned char heading_colors[] = {14, 10, 2, 9};
unsigned char underline_colors[] = {11, 3, 3, 9};
unsigned char credit_colors[] = {15, 11, 3, 9};

void credits(void)
{
    WidgetPtr box;

    if (!load_interface("CREDITS.ITF", 0)) return;
    string_table(FIRST_CREDIT, "CREDITS.RES", 0);
    open_backdrop(PLATFORM, "CREDITS.BMP", 0);
    bind_widget(WINDOW, scroll_credits, draw_credits);
    bind_widget(HANDS, animate_hands, 0);
    enable_widget(WINDOW, ALWAYS_CALL);
    enable_widget(HANDS, ALWAYS_CALL);
    widget_order(DONE, DONE, 0);
    ensure_split_screen();
    show_cursor(0);
    init_goal_bar();
    box = find_widget(PLATFORM);
    move_interface(CREDIT_GROUP, (screen_width - box->bounds.w) / 2 - box->bounds.x,
                   (screen_height + video_rows - box->bounds.h) / 2 - box->bounds.y);
    box = find_widget(CREDIT_GROUP);
    if (box) box->bounds.x = box->bounds.y = 0;
    credits_scroll = 50;
    mouse_palette(game_palette);
    draw_field(0);
    run_dialog(&credits_done, credits_event, level_number);
    close_dialog(CREDIT_GROUP, 1, 0);
    unload_interface(CREDIT_GROUP, 0);
    string_table(FIRST_CREDIT, 0, 0);
    close_backdrop();
    hide_cursor();
    draw_page = page_base;
    stipple_rect(0, 0, screen_width, screen_height, 0);
    draw_page = 0xa000;
    stipple_rect(0, 0, screen_width, video_rows, 0);
    draw_page = game_page;
    select_default_cursor();
    show_cursor(0);
}

void credits_event(unsigned id)
{
    if (id == DONE) credits_done = 1;
}

int scroll_credits(WidgetPtr w, int event)
{
    int elapsed;

    (void)event;
    w->dirty = 2;
    elapsed = credits_ticks ? 60 - credits_ticks : 0;
    credits_scroll++;
    if (elapsed >= 5) credits_scroll += elapsed / 4;
    credits_ticks = 60;
    return 0;
}

void draw_credits(WidgetPtr w)
{
    Text line;
    int center, height, half, index, top, bottom, heading, distance;
    register int shade, y;

    center = w->bounds.x + w->bounds.w / 2;
    y = w->bounds.y + w->bounds.h - credits_scroll;
    select_font(system_font);
    height = font_slot_height(0) + 2;
    text_color = 15;
    text_background = 9;
    text_mode = 0;
    index = 0;
    heading = 0;
    pen_color = fill_color = text_background;
    fill_style = 1;
    fill_box(w->bounds.x, w->bounds.y, w->bounds.w, w->bounds.h);
    top = port_top;
    bottom = port_bottom;
    port_top = w->bounds.y;
    port_bottom = w->bounds.y + w->bounds.h - 1;
    while (w->bounds.y + w->bounds.h > y) {
        line = get_string(index + FIRST_CREDIT);
        if (line) {
            shade = 0;
            distance = w->bounds.y + 20 - y;
            if (distance >= 0) shade = distance / 4;
            distance = y - (w->bounds.y + w->bounds.h - height);
            if (distance >= 0) shade = distance / 4;
            if (shade > 3) shade = 3;

            /* Both prefixes underline the text. Only '_' adds a gap below it. */
            heading = (*line == '_') - (*line == '-');
            if (w->bounds.y <= y + height) {
                if (heading) line++;
                half = (measure_text(line) + 1) / 2;
                text_color = heading ? heading_colors[shade] : credit_colors[shade];
                draw_text(line, center - half, y);
                if (heading) {
                    pen_color = underline_colors[shade];
                    video_line(center - half, y + height - 3, center + half, y + height - 3);
                }
            }
        } else
            credits_done = 1;
        index++;
        y += height + (heading > 0 ? 5 : 0);
        heading = 0;
    }
    select_font(-1);
    port_top = top;
    port_bottom = bottom;
}

int animate_hands(WidgetPtr w, int event)
{
    WidgetAnim far *anim = ANIM(w);

    (void)event;
    anim->frame++;
    if (anim->frame >= anim->count) anim->frame = 0;
    w->dirty = 2;
    return 0;
}
