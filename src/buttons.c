/* 3908:0721. Type zero supports application-defined input and drawing. */
#include "iface.h"

int bind_widget(int id, WidgetEvent event, WidgetDraw draw)
{
    WidgetPtr w = find_widget(id);
    CustomWidget far *data;
    if (!w || w->type) return 0;
    data = (CustomWidget far *)(w + 1);
    data->callback = event;
    data->draw = draw;
    return 1;
}

int custom_event(WidgetPtr w, int inside)
{
    CustomWidget far *data = (CustomWidget far *)(w + 1);
    register int result;
    if (data->callback) result = data->callback(w, inside);
    else {
        result = NOTIFY;
        if (!data->draw && data->anim.count > 1) {
            if (++data->anim.frame >= data->anim.count) data->anim.frame = 0;
            w->dirty = 2;
        }
    }
    return result;
}

void draw_custom(WidgetPtr w)
{
    CustomWidget far *data = (CustomWidget far *)(w + 1);
    if (data->draw) data->draw(w);
    else draw_widget_frame(w);
}

void init_button(WidgetPtr w, int file)
{
    (void)file;
    if (w->type == 2) w->flags |= ALWAYS_CALL;
}

int button_event_handler(WidgetPtr w, int inside)
{
    WidgetAnim far *anim = ANIM(w);
    switch (w->type) {
    case 1:
        anim->frame++;
        w->dirty = 2;
        if (anim->frame >= anim->count) {
            capture = 0;
            anim->frame = 0;
        } else capture = w;
        break;
    case 2:
        if (inside) {
            if (++anim->frame >= anim->count) anim->frame = 1;
            w->dirty = 2;
            if (buttons & 2) return NOTIFY;
        }
        if (!inside && anim->frame) {
            anim->frame = 0;
            w->dirty = 2;
        }
        return 0;
    case 5:
        anim->frame++;
        w->dirty = 2;
        if (anim->frame >= anim->count) {
            if (buttons & 8) {
                anim->frame = 1;
                return NOTIFY;
            }
            if (!buttons) {
                capture = 0;
                anim->frame = 0;
            } else anim->frame--;
        } else capture = w;
        break;
    }
    if (!capture) return NOTIFY;
    return STOP_DISPATCH;
}
