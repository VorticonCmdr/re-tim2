/* 36A0:1CD4. Starting a new file truncates it. Resuming appends a
   complete input snapshot before recording further changes. */
#include "replay.h"

int set_recording(register char *name, int enable)
{
    if (name) set_recording(0, 0);
    if (!enable) {
        if (record_file) close_output(record_file);
        record_file = 0;
        modal_b = 0;
        return 0;
    }
    if (name) {
        far_copy(record_name, name);
        record_file = open_output(record_name, "wb");
    } else if (*record_name) record_file = open_output(record_name, "ab");
    if (!record_file) return 0;
    first_record = 1;
    modal_b = record_input;
    return 1;
}

void record_input(void)
{
    register unsigned mask;
    if (record_file) {
        mask = first_record ? 0xffff : 0;
#define CHANGED(bit, field) if (record_state.field != field) mask |= bit;
        INPUT_FIELDS(CHANGED)
#undef CHANGED
        if (restrict_mouse) mask |= 256;
        else mask &= ~256;
#define SAVE_FIELD(bit, field) record_state.field = field;
        INPUT_FIELDS(SAVE_FIELD)
#undef SAVE_FIELD
        first_record = 0;
        write_u16(record_file, mask);
#define WRITE_FIELD(bit, field) if (mask & bit) write_u16(record_file, record_state.field);
        INPUT_FIELDS(WRITE_FIELD)
#undef WRITE_FIELD
    }
}
