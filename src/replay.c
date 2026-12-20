/* 36A0:1AEB. The two hooks in read_input record and replay changes
   to eight words. Bit 8 of the mask carries the mouse restriction. */
#include "replay.h"

int set_replay(register char *name, int enable)
{
    if (name) set_replay(0, 0);
    if (!enable) {
        if (replay_file) close_output(replay_file);
        replay_file = 0;
        modal_a = 0;
        return 0;
    }
    if (name) far_copy(replay_name, name);
    replay_file = open_output(replay_name, "rb");
    if (!replay_file) return 0;
    modal_a = replay_input;
    input_active = 0;
    return 1;
}

void replay_input(void)
{
    int offset;
    register unsigned mask;
    if (replay_file) {
        if (resource_eof(replay_file)) {
            set_replay(0, 0);
            return;
        }
        mask = read_u16(replay_file);
#define READ_FIELD(bit, field) if (mask & bit) replay_state.field = read_u16(replay_file);
        INPUT_FIELDS(READ_FIELD)
#undef READ_FIELD
        buttons = replay_state.buttons;
        other_buttons = replay_state.other_buttons;
        mouse_x = replay_state.mouse_x;
        mouse_y = replay_state.mouse_y;
        key_down = replay_state.key_down;
        modifiers = replay_state.modifiers;
        key_code = key_down & 255;
        scan_code = (unsigned)key_down >> 8;
        pointer_x = replay_state.pointer_x;
        pointer_y = replay_state.pointer_y;
        restrict_mouse = (mask & 256) ? 1 : 0;
        offset = restrict_mouse ? screen_height : 0;
        mouse_position(replay_state.pointer_x, replay_state.pointer_y + offset);
    }
}
