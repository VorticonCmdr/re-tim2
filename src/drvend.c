/* 3C60:3CDC. Remove only the timer and bank acquired by this driver. */
#include "driver.h"

void stop_drivers(void)
{
    if (!music_driver && !audio_driver) goto done;
    driver_release(ALL_SOUNDS);
    if (sound_index) free_sound(sound_index, INDEX_MEM);
    if (sound_bank && bank_owned) close_bank(sound_bank);
    if (music_timer) {
        remove_tick(music_timer);
        music_timer = 0;
    }
    if (audio_timer) {
        remove_tick(audio_timer);
        audio_timer = 0;
    }
    if (timer_owned) {
        stop_timer();
        timer_owned = 0;
    }
    free_voices();
    release_drivers();
done:
    /* Keep the shared exit instead of inlining a second return. */
    _AX = _AX;
}
