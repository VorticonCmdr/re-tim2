#include "driver.h"
#pragma warn -rvl

/* 3C60:35C3 */
int driver_volume(int level)
{
    if (music_driver) music_volume(level);
    _AX = 1;
}

/* 3C60:35DF. FF is the idle signal. Keep the signed byte extension. */
int driver_position(int id)
{
    Voice far *voice;

    if ((voice = find_playing(id)) != 0) {
        _AX = voice->signal;
        LEAVE;
    }
    _AX = -1;
}

/* 3C60:360E. Apply the clamped level to each matching voice. */
int driver_level(int id, int level)
{
    Voice far *voice;

    _SI = level;
    _SI = (int)_SI > 63 ? 63 : _SI;
    _SI = (int)_SI < 0 ? 0 : _SI;
    if ((voice = find_playing(id)) != 0) {
        while (voice) {
            music_level(voice, level_curve[_SI]);
            voice = find_playing(NEXT_SOUND);
        }
        _AX = 1;
        LEAVE_SI;
    }
    _AX ^= _AX;
}
