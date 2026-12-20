/* DS:31E6. Resources and layout defaults for overlay 50. */
#include "iface.h"

extern char dialog_font_a[], dialog_font_b[];
int dialog_delay = 3;
char *font_names[] = {dialog_font_a, dialog_font_b, 0};
int caret_visible = 1;

/* GENERIC.ITF uses a frame, two choices, a title, body and divider. */
WidgetAdjustment dialog_adjustments[] = {
    {65000U, 12}, {65001U, 2}, {65002U, 3}, {65005U, 4},
    {65004U, 4}, {65003U, 4}, {0, 0}
};
unsigned dialog_order[] = {65001U, 65002U, 0};

char dialog_font_a[] = "SYS12.FNT";
char dialog_font_b[] = "10x10NOP.FNT";
char corners_file[] = "CORNERS.BMP";
char interface_file[] = "INTRFACE.RES";
char format_a[] = "%s";
char format_b[] = "%s";
char generic_file[] = "GENERIC.ITF";
