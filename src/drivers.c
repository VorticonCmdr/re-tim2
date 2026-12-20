/* Select the sample and music tags independently. A failed initialization
   releases its module before the other device is tried. */
#include "driver.h"
#pragma warn -rvl

/* 3C60:24D8 */
int load_drivers(int music, int sample, int rate, int bank)
{
    _SI = music;
    _DI ^= _DI;
    asm cmp word ptr sample,-2
    asm jnz load_sample
    asm jmp try_music
load_sample:
    asm mov bx,word ptr sample
    asm shl bx,1
    asm push word ptr driver_tags+12h[bx]
    asm mov ax,offset driver_tag+4
    asm push ax
    asm call far ptr copy_tag
    asm add sp,4
    _AX ^= _AX;
    asm push ax
    asm mov ax,offset driver_tag
    asm push ax
    asm push word ptr bank
    asm call far ptr load_driver_chunk
    asm add sp,6
    STORE_RESULT(audio_driver);
    _AX |= _DX;
    asm jz sample_failed
    dac_enabled = 1;
    bind_audio(audio_driver);
    init_dac(rate, 1);
    _AX |= _AX;
    asm jnz try_music
    dac_enabled = 0;
    stop_dac();
    free_sound(audio_driver, DRIVER_MEM);
    audio_driver = 0;
    asm mov word ptr sample,0fffeh
    _DI = 1;
    asm jmp short try_music
    asm jmp short try_music
sample_failed:
    asm mov word ptr sample,0fffeh
    _DI = 1;
try_music:
    asm cmp si,-2
    asm jnz load_music
    asm jmp finish
load_music:
    _BX = _SI;
    asm shl bx,1
    asm push word ptr driver_tags[bx]
    asm mov ax,offset driver_tag+4
    asm push ax
    asm call far ptr copy_tag
    asm add sp,4
    _AX ^= _AX;
    asm push ax
    asm mov ax,offset driver_tag
    asm push ax
    asm push word ptr bank
    asm call far ptr load_driver_chunk
    asm add sp,6
    STORE_RESULT(music_driver);
    _AX |= _DX;
    asm jz music_failed
    music_detect(music_driver);
    asm mov ah,0
    asm mov word ptr patch_number,ax
    _AX ^= _AX;
    asm push ax
    asm mov ax,offset patch_number
    asm push ax
    asm push word ptr bank
    asm call far ptr load_patch
    asm add sp,6
    _AX |= _AX;
    asm jnz normalize_device
    free_sound(music_driver, DRIVER_MEM);
    music_driver = 0;
    _DI = 1;
    asm jmp short normalize_device
    asm jmp short normalize_device
music_failed:
    _DI = 1;
normalize_device:
    asm cmp si,8
    asm jnz use_device
    asm mov ax,3
    asm jmp short set_device
use_device:
    _AX = _SI;
set_device:
    _SI = _AX;
finish:
    asm mov word ptr music_device,si
    _AX = !_DI;
}
