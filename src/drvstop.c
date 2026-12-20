/* Clear deferred playback before stopping. Wait for the sequencer to set
   signal to FF before freeing the current music voice. */
#include "driver.h"
#pragma warn -rvl

/* 3C60:3421 */
int driver_stop(int id)
{
    SoundEntry far *entry;

    _SI = id;
    _AX = _SI;
    asm cmp ax,0fffeh
    asm jnz check_music
    asm jmp stop_all_effects
check_music:
    asm cmp ax,0ffffh
    asm jz stop_music
    _AX |= _AX;
    asm jz stop_music
    asm jmp stop_one
stop_music:
    entry = find_sound_entry(MUSIC);
    asm jmp short more_songs
check_song:
    entry->flags &= ~DEFERRED;
    asm mov ax,es:[bx+E_VOICE]
    asm or ax,es:[bx+E_VOICE+2]
    asm jz next_song
    _AX ^= _AX;
    asm push ax
    asm push word ptr es:[bx+E_VOICE+2]
    asm push word ptr es:[bx+E_VOICE]
    asm call far ptr stop_linked_voice
    asm add sp,6
wait_song:
    asm les bx,dword ptr entry
    asm les bx,es:[bx+E_VOICE]
    asm cmp byte ptr es:[bx+V_SIGNAL],0ffh
    asm jnz wait_song
    asm mov ax,2
    asm push ax
    asm les bx,dword ptr entry
    asm push word ptr es:[bx+E_VOICE+2]
    asm push word ptr es:[bx+E_VOICE]
    asm call far ptr free_sound
    asm add sp,6
    asm les bx,dword ptr entry
    asm mov word ptr es:[bx+E_VOICE+2],0
    asm mov word ptr es:[bx+E_VOICE],0
    entry = 0;
    asm jmp short more_songs
next_song:
    entry = find_sound_entry(NEXT_SOUND);
more_songs:
    TEST_PAIR(entry);
    asm jnz check_song
    asm cmp si,-1
    asm jnz stop_all_effects
    _AX = 1;
    LEAVE_SI;
stop_all_effects:
    entry = find_sound_entry(EFFECTS);
    asm jmp short more_effects
clear_flag:
    entry->flags &= ~DEFERRED;
    entry = find_sound_entry(NEXT_SOUND);
more_effects:
    TEST_PAIR(entry);
    asm jnz clear_flag
    stop_effects();
    _AX = 1;
    LEAVE_SI;
stop_one:
    entry = find_sound_entry(_SI);
    _AX |= _DX;
    asm jnz found_entry
    asm jmp missing
found_entry:
    entry->flags &= ~DEFERRED;
    asm test word ptr es:[bx+E_FLAGS],1
    asm jz stop_sample
    asm mov ax,es:[bx+E_VOICE]
    asm or ax,es:[bx+E_VOICE+2]
    asm jz stopped
    _AX ^= _AX;
    asm push ax
    asm push word ptr es:[bx+E_VOICE+2]
    asm push word ptr es:[bx+E_VOICE]
    asm call far ptr stop_linked_voice
    asm add sp,6
wait_one:
    asm les bx,dword ptr entry
    asm les bx,es:[bx+E_VOICE]
    asm cmp byte ptr es:[bx+V_SIGNAL],0ffh
    asm jnz wait_one
    asm mov ax,2
    asm push ax
    asm les bx,dword ptr entry
    asm push word ptr es:[bx+E_VOICE+2]
    asm push word ptr es:[bx+E_VOICE]
    asm call far ptr free_sound
    asm add sp,6
    asm les bx,dword ptr entry
    asm mov word ptr es:[bx+E_VOICE+2],0
    asm mov word ptr es:[bx+E_VOICE],0
    asm jmp short stopped
    asm jmp short stopped
stop_sample:
    asm les bx,dword ptr entry
    asm push word ptr es:[bx+E_DATA+2]
    asm push word ptr es:[bx+E_DATA]
    asm call far ptr stop_effect
    asm add sp,4
stopped:
    _AX = 1;
    LEAVE_SI;
missing:
    _AX ^= _AX;
}
