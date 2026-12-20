/* 422B:00D0. Each class supplies a loader, optional cleanup, drawing
   and input callbacks, and the number of bytes after the header. */
#include "iface.h"

void load_control(WidgetPtr, int);
void paint_control(WidgetPtr);
void paint_editor(WidgetPtr);
int toggle_event(WidgetPtr, int);

unsigned widget_type_count = 6;
WidgetClass widget_types[] = {
    {load_control, 0, paint_control, custom_event, sizeof(CustomWidget)},
    {load_control, 0, paint_control, button_event_handler, sizeof(WidgetAnim)},
    {load_control, 0, paint_control, button_event_handler, sizeof(WidgetAnim)},
    {load_control, 0, paint_control, toggle_event, sizeof(WidgetAnim) + sizeof(int)},
    {load_control, 0, paint_editor, edit_event, sizeof(EditWidget)},
    {load_control, 0, paint_control, button_event_handler, sizeof(WidgetAnim)}
};
char class_reserved[2] = {0};
