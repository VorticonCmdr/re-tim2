#include "driver.h"

/* 3C60:3216. Allow shutdown events to reach the music driver before
   freeing it. Without a periodic callback the caller advances it twice. */
void release_drivers(void)
{
    if (music_driver) {
        music_shutdown();
        if (!music_timer) {
            music_tick();
            music_tick();
        } else {
            wait_driver();
        }
    }
    if (audio_driver) stop_dac();
    if (music_driver) {
        free_sound(music_driver, DRIVER_MEM);
        music_driver = 0;
    }
    if (audio_driver) {
        free_sound(audio_driver, DRIVER_MEM);
        audio_driver = 0;
    }
}

/* 3C60:32A1 */
void wait_driver(void)
{
    int timer;

    driver_ticks = 5;
    timer = install_tick(driver_tick, 4);
wait_for_tick:
    asm cmp driver_ticks,0
    asm jg wait_for_tick
    remove_tick(timer);
}

/* 3C60:32DA */
void driver_tick(void)
{
    driver_ticks--;
}
