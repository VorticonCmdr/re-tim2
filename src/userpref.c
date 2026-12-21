/* Overlay 76. Player preferences and language selection. */
#include "iface.h"
#include "files.h"
#include "progress.h"
#include "backdrop.h"
#include "sound.h"
#include "help.h"

#define PREF_GROUP 29000
#define PREF_BOX 29001
#define DONE 29002
#define SCENERY 29003
#define BACKGROUND_ANIM 29004
#define INFO_HANDLES 29006
#define AMBIENT_ANIM 29014
#define PREF_HELP 29015
#define EFFECTS 29017
#define LANGUAGE 29019
#define PREV_LANGUAGE 29020
#define NEXT_LANGUAGE 29021
#define FIRST_LANGUAGE 15001

extern unsigned render_flags;
extern int original_language;
extern char *current_language;

int set_toggle(int, int);
void run_dialog(int *, void (*)(unsigned), int);
void close_dialog(int, int, WidgetPtr);
void update_mouse_bounds(int);
char *build_path(const char far *);
char *near_string(unsigned);
int far_icmp(const char far *, const char far *);
int list_languages(void);
void change_language(char *);

/* BCC -Y allocates the public stubs in reverse declaration order. */
void show_preferences(void);
int open_preferences(void);
void preference_event(unsigned);

int preferences_done = 0;
char language_name[40] = "None";
int language_index = 0, language_count = 0;

void show_preferences(void)
{
    int order[] = {AMBIENT_ANIM, SCENERY, BACKGROUND_ANIM, INFO_HANDLES, EFFECTS,
                   PREV_LANGUAGE, NEXT_LANGUAGE, PREF_HELP, DONE, 0};

    if (open_preferences()) {
        widget_order(DONE, DONE, order);
        draw_field(PREF_GROUP);
        run_dialog(&preferences_done, preference_event, level_number);
        close_backdrop();
        close_dialog(PREF_BOX, 1, 0);
        unload_interface(0, level_number);
    }
    mode = 7;
    save_progress(0);
    /* Each display name is followed by the filename used to switch languages. */
    if (original_language != language_index)
        change_language(near_string(language_index * 2 + FIRST_LANGUAGE + 1));
    string_table(FIRST_LANGUAGE, 0, 0);
}

int open_preferences(void)
{
    register unsigned bit;
    register int loaded = 0;

    bit = 1;
    if (load_interface("USERPREF.ITF", 0)) {
        loaded = 1;
        open_backdrop(PREF_BOX, "sign_in.bmp", 2);
        set_toggle(INFO_HANDLES, 1);
        set_toggle(SCENERY, 0);
        set_toggle(AMBIENT_ANIM, 0);
        set_toggle(BACKGROUND_ANIM, 0);
        set_toggle(EFFECTS, 0);
        enable_widget(PREF_HELP, 0x8000);
        enable_widget(PREV_LANGUAGE, 0x8000);
        enable_widget(NEXT_LANGUAGE, 0x8000);
        enable_widget(LANGUAGE, DISABLED);
        set_edit_text(LANGUAGE, language_name, sizeof(language_name));
        for (; bit < 32; bit = bit * 2) {
            if (render_flags & bit) {
                switch (bit) {
                case 1: set_toggle(AMBIENT_ANIM, 1); break;
                case 2: set_toggle(SCENERY, 1); break;
                case 4: set_toggle(BACKGROUND_ANIM, 1); break;
                case 16: set_toggle(INFO_HANDLES, 0); break;
                }
            }
        }
    }
    if (sound_enabled(0, -1)) set_toggle(EFFECTS, 1);
    language_count = list_languages();
    string_table(FIRST_LANGUAGE, build_path("LANGUAGE.RES"), 0);
    for (language_index = 0; language_index < language_count; language_index++)
        if (!far_icmp(current_language, get_string(language_index * 2 + FIRST_LANGUAGE)))
            break;
    if (language_index >= language_count) language_index = 0;
    far_copy(language_name, current_language);
    original_language = language_index;
    return loaded;
}

void preference_event(unsigned id)
{
    register int enabled;

    /* BCC subtracts the first button ID in AX before indexing with BX. */
    _AX = id;
    switch (_AX -= DONE) {
    case AMBIENT_ANIM - DONE:
        render_flags ^= 1;
        break;
    case SCENERY - DONE:
        render_flags ^= 2;
        if (!(render_flags & 2)) {
            render_flags &= ~4;
            set_toggle(BACKGROUND_ANIM, 0);
        }
        break;
    case BACKGROUND_ANIM - DONE:
        render_flags ^= 4;
        break;
    case EFFECTS - DONE:
        enabled = sound_enabled(0, -1);
        sound_enabled(0, !enabled);
        set_toggle(EFFECTS, !enabled);
        break;
    case INFO_HANDLES - DONE:
        render_flags ^= 16;
        break;
    case 0:
        preferences_done = 1;
        break;
    case PREF_HELP - DONE:
        update_mouse_bounds(0);
        show_help(PREF_BOX);
        draw_field(0);
        break;
    case PREV_LANGUAGE - DONE:
        if (language_index) language_index--;
        else language_index = language_count - 1;
        goto update_language;
    case NEXT_LANGUAGE - DONE:
        if (language_count - 1 > language_index) language_index++;
        else language_index = 0;
update_language:
        far_copy(language_name, get_string(language_index * 2 + FIRST_LANGUAGE));
        set_widget_dirty(LANGUAGE, 0, 2);
        break;
    }
}
