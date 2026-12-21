/* 3C60:3C20. Device -1 selects AdLib without periodic callbacks. */
#include "driver.h"
#pragma warn -rvl

int start_drivers(int music, int sample, int rate, char *bank)
{
    _DI = music;
    _SI = 1;
    if (music_driver || audio_driver) {
        _AX = 1;
        LEAVE_REGS;
    }
    if ((int)_DI == -1) {
        _DI = 2;
        _SI ^= _SI;
    }
    if (load_drivers(_DI, sample, rate, (int)bank)) {
        if (_SI && !(_AX = (int)timer_ready)) {
            start_timer(13);
            timer_owned = 1;
        }
        if (_SI && music_driver)
            music_timer = install_tick(music_tick, 4);
        if (_SI && audio_driver)
            audio_timer = install_tick(pump_stream, 2);
        allocate_voices();
        _AX = 1;
        LEAVE_REGS;
    }
    _AX ^= _AX;
}
