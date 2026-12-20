/* Overlay 56. Music and sound effect selection, previews and volume. */
#include "iface.h"
#include "sound.h"
#include "help.h"

#define MUSIC_BOX 15000
#define MUSIC_NAME 15006
#define EFFECT_NAME 15012
#define VOLUME_BAR 15018
#define MUSIC_STRINGS 3001
#define EFFECT_STRINGS 4001

typedef struct SoundToggle {
    WidgetAnim anim;
    int off;
} SoundToggle;

#define TOGGLE(w) ((SoundToggle far *)((w) + 1))

extern int compact_audio, level_state, dialog_fonts[], box_volume;
extern TextBox sound_label;
extern int music_done, track_index, last_track, track_id, track_count;
extern int effect_index, last_effect, effect_id, last_effect_id, effect_count;

void select_default_cursor(void);
int cd_busy(void);
void cd_pause(void);
int cd_play(unsigned);
void cd_015c(int);
int far_number(Text);
void set_delay(int);
void close_dialog(int, int, WidgetPtr);
void overlay_shutdown(int);
void update_mouse_bounds(int);
void draw_text_box(Box);

/* BCC -Y allocates the five resident entries in reverse order. */
void show_music_box(void);
void music_event(int);
void draw_sound_name(WidgetPtr);
void init_sound_toggle(int, int);
int update_volume_bar(WidgetPtr, int);

char volume_steps[] = {0, 3, 5, 8, 10, 13, 15};

void show_music_box(void)
{
    int delay;
    int order[] = {15003, 15004, 15005, 15002, 15020, 15011, 15010,
                   15009, 15019, 15017, 15015, 15014, 0};

    select_default_cursor();
    if (!load_interface("MUSICBOX.ITF", 0)) return;
    string_table(MUSIC_STRINGS, compact_audio ? "MUSIC2.RES" : "MUSIC.RES", 0);
    string_table(EFFECT_STRINGS, "SOUND.RES", 0);
    widget_order(15017, 15017, order);
    bind_widget(MUSIC_NAME, 0, draw_sound_name);
    bind_widget(EFFECT_NAME, 0, draw_sound_name);
    bind_widget(VOLUME_BAR, update_volume_bar, 0);
    enable_widget(VOLUME_BAR, 0x8000 | ALWAYS_CALL);
    enable_widget(15002, 0x8000);
    enable_widget(15020, 0x8000);
    enable_widget(15019, 0x8000);
    init_sound_toggle(15003, 1000);
    init_sound_toggle(15009, 0);
    update_volume_bar(find_widget(VOLUME_BAR), 0);
    if (cd_busy() != sound_id) {
        cd_pause();
        cd_play(sound_id);
        cd_015c(1);
    }
    last_effect = effect_index;
    last_effect_id = effect_id = far_number(get_string(EFFECT_STRINGS + effect_index));
    last_track = -1;
    track_index = 0;
    delay = 0;
    for (track_count = 0; far_number(get_string(MUSIC_STRINGS + track_count)); track_count++)
        ;
    for (effect_count = 0; far_number(get_string(EFFECT_STRINGS + effect_count)); effect_count++)
        ;
    while ((track_id = far_number(get_string(MUSIC_STRINGS + track_index))) != 0) {
        if (track_id == sound_id) {
            last_track = track_index;
            break;
        }
        track_index++;
    }
    if (!track_id) {
        track_index = 0;
        track_id = far_number(get_string(MUSIC_STRINGS + track_index));
    }
    draw_field(MUSIC_BOX);
    music_done = 0;
    while (!music_done) {
        poll_input();
        dispatch_events(level_number, music_event);
        present_frame();
        finish_frame(1);
        set_delay(3);

        /* The two previews share one countdown. Further changes during
           the delay select the sound to play when the count reaches zero. */
        if (!delay && (track_index != last_track || effect_index != last_effect))
            delay = 5;
        else if (delay)
            delay--;
        if (!delay && track_index != last_track) {
            cd_pause();
            play_sound(track_id, 0, 0, 1);
            last_track = track_index;
        }
        if (music_done || (!delay && effect_index != last_effect)) {
            if (last_effect >= 0) release_sound(last_effect_id);
            if (!music_done) play_sound(effect_id, 0, 0, 1);
            last_effect = effect_index;
            last_effect_id = effect_id;
        }
    }
    close_dialog(MUSIC_BOX, 1, 0);
    unload_interface(0, level_number);
    string_table(MUSIC_STRINGS, 0, 0);
    string_table(EFFECT_STRINGS, 0, 0);
    if ((mode == 1 || mode == 6 || mode == 8) && sound_id != track_id)
        level_state = 1;
    cd_015c(3);
    overlay_shutdown(0);
    sound_id = track_id;
}

void music_event(int id)
{
    int enabled;
    register int step;
    register unsigned button = id;

    /* A single switch makes BCC compare in BX. Keep the ID in AX
       and reuse each equality test's flags for the unsigned branch.
       Only buttons 15002 through 15010 use the jump table. */
    _AX = button;
    if (_AX == 15011) goto effect_step;
    asm ja upper
    switch (_AX -= 15002) {
    default: break;

upper:
        if (_AX == 15019) goto help;
        asm ja high
        switch (_AX) {
        case 15014: goto louder;
        case 15015: goto quieter;
        case 15017: goto done;
        default: break;
        }
        break;
high:
        switch (_AX) {
        case 15020: goto replay_effect;
        case 65124U: goto done;
        default: break;
        }
        break;

    case 1: /* 15003 */
        enabled = !TOGGLE(find_widget(button))->off;
        sound_enabled(1000, enabled);
    case 0: /* 15002 */
        last_track = -1;
        mark_tutorial_step(STEP_SOUND);
        break;
    case 2: case 3: /* 15004, 15005 */
        track_index += button == 15004 ? -1 : 1;
        if (track_index < 0) track_index += track_count;
        if (track_index >= track_count) track_index -= track_count;
        halt_sound(track_id);
        track_id = far_number(get_string(MUSIC_STRINGS + track_index));
        set_widget_dirty(MUSIC_NAME, 0, 2);
        mark_tutorial_step(STEP_SOUND);
        break;
    case 7: /* 15009 */
        enabled = !TOGGLE(find_widget(button))->off;
        sound_enabled(0, enabled);
replay_effect:
        last_effect = -1;
        break;
    case 8: /* 15010 */
effect_step:
        effect_index += button == 15010 ? -1 : 1;
        if (effect_index < 0) effect_index += effect_count;
        if (effect_index >= effect_count) effect_index -= effect_count;
        effect_id = far_number(get_string(EFFECT_STRINGS + effect_index));
        set_widget_dirty(EFFECT_NAME, 0, 2);
        break;
louder:
        for (step = 0; step < 6; step++)
            if (volume_steps[step] > box_volume) break;
        if (volume_steps[step] != box_volume) goto change_volume;
        break;
quieter:
        for (step = 6; step; step--)
            if (volume_steps[step] < box_volume) break;
        if (volume_steps[step] != box_volume) {
change_volume:
            box_volume = volume_steps[step];
            set_widget_dirty(VOLUME_BAR, 0, 2);
            sound_volume(box_volume);
        }
        break;
done:
        music_done = 1;
        break;
help:
        update_mouse_bounds(MUSIC_BOX);
        show_help(MUSIC_BOX);
        draw_field(MUSIC_BOX);
        break;
    }
}

void draw_sound_name(WidgetPtr w)
{
    volatile Text name;

    /* Skip the four-digit sound ID and its separator. The volatile
       pointer preserves the reload before assigning the text box. */
    name = get_string(w->id == MUSIC_NAME ? MUSIC_STRINGS + track_index :
                                           EFFECT_STRINGS + effect_index) + 5;
    sound_label.text = name;
    sound_label.x = w->bounds.x;
    sound_label.y = w->bounds.y + 2;
    sound_label.w = w->bounds.w;
    sound_label.h = w->bounds.h;
    sound_label.font = dialog_fonts[0];
    sound_label.flags = CENTER_X | CENTER_Y | MULTILINE;
    sound_label.color = 15;
    draw_text_box(&sound_label);
    select_font(-1);
}

void init_sound_toggle(int id, int group)
{
    SoundToggle far *toggle;
    WidgetPtr w;
    register int enabled = sound_enabled(group, -1);

    w = find_widget(id);
    if (!w || w->type != 3) return;
    toggle = TOGGLE(w);
    toggle->off = !enabled;
    toggle->anim.frame = enabled ? 0 : toggle->anim.count - 1;
    w->dirty = 2;
}

int update_volume_bar(WidgetPtr w, int event)
{
    WidgetAnim far *anim;
    register int step;

    (void)event;
    for (step = 0; step < 6; step++)
        if (volume_steps[step + 1] > box_volume) break;
    anim = ANIM(w);
    if (anim->frame != step) {
        anim->frame = step;
        w->dirty = 2;
    }
    return 0;
}
