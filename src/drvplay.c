/* NEXT_SOUND continues the previous search. The mask and XOR select all
   entries, music only, or effects only. A positive ID returns at most one. */
#include "driver.h"
#pragma warn -rvl

/* 3C60:394B */
SoundEntry far *find_sound_entry(int id)
{
    asm mov cx,word ptr id
    _SI ^= _SI;
    _DI = 1;
    asm cmp cx,-3
    asm jz resume_search
    asm mov word ptr entry_filter,cx
    LOAD_PAIR(sound_entries);
    STORE_PAIR(current_sound_entry);
    asm jmp short select_filter
resume_search:
    TEST_PAIR(current_sound_entry);
    asm jz select_filter
    asm les bx,dword ptr current_sound_entry
    asm mov ax,es:[bx+E_NEXT+2]
    asm mov dx,es:[bx+E_NEXT]
    STORE_PAIR(current_sound_entry);
select_filter:
    asm mov ax,word ptr entry_filter
    asm cmp ax,0fffeh
    asm jz select_effects
    asm cmp ax,0ffffh
    asm jz more_entries
    _AX |= _AX;
    asm jz select_all
    asm jmp short single_id
select_all:
    _DI ^= _DI;
select_effects:
    _SI = 1;
    asm jmp short more_entries
    asm jmp short more_entries
check_flags:
    asm les bx,dword ptr current_sound_entry
    asm mov ax,es:[bx+E_FLAGS]
    _AX &= _DI;
    _AX ^= _SI;
    _AX |= _AX;
    asm jz skip_entry
    RETURN_PAIR(current_sound_entry);
    LEAVE_REGS;
skip_entry:
    asm les bx,dword ptr current_sound_entry
    asm mov ax,es:[bx+E_NEXT+2]
    asm mov dx,es:[bx+E_NEXT]
    STORE_PAIR(current_sound_entry);
more_entries:
    TEST_PAIR(current_sound_entry);
    asm jnz check_flags
    asm jmp short found_entry
single_id:
    TEST_PAIR(current_sound_entry);
    asm jz clear_search
    asm cmp cx,-3
    asm jz clear_search
    asm jmp short check_id
advance_id:
    asm les bx,dword ptr current_sound_entry
    asm mov ax,es:[bx+E_NEXT+2]
    asm mov dx,es:[bx+E_NEXT]
    STORE_PAIR(current_sound_entry);
check_id:
    TEST_PAIR(current_sound_entry);
    asm jz found_entry
    asm les bx,dword ptr current_sound_entry
    asm cmp es:[bx+E_ID],cx
    asm jnz advance_id
    asm jmp short found_entry
clear_search:
    current_sound_entry = 0;
found_entry:
    RETURN_PAIR(current_sound_entry);
}

/* 3C60:3A2E */
int driver_play(unsigned id)
{
    SoundEntry far *entry, far *other;
    int repeat;

    _SI = id;
    LOAD_PAIR(sound_entries);
    STORE_PAIR(entry);
    asm jmp short check_sound
next_sound:
    asm les bx,dword ptr entry
    asm mov ax,es:[bx+E_NEXT+2]
    asm mov dx,es:[bx+E_NEXT]
    STORE_PAIR(entry);
check_sound:
    TEST_PAIR(entry);
    asm jz sound_found
    asm les bx,dword ptr entry
    asm cmp es:[bx+E_ID],si
    asm jnz next_sound
sound_found:
    TEST_PAIR(entry);
    asm jnz check_state
    _AX ^= _AX;
    LEAVE_SI;
check_state:
    asm les bx,dword ptr entry
    asm test word ptr es:[bx+E_FLAGS],10h
    asm jnz already_playing
    asm mov ax,es:[bx+E_DATA]
    asm or ax,es:[bx+E_DATA+2]
    asm jz already_playing
    asm mov ax,es:[bx+E_VOICE]
    asm or ax,es:[bx+E_VOICE+2]
    asm jz select_kind
already_playing:
    _AX = 1;
    LEAVE_SI;
select_kind:
    asm les bx,dword ptr entry
    asm test word ptr es:[bx+E_FLAGS],1
    asm jnz play_music
    asm jmp play_effect
play_music:
    LOAD_PAIR(sound_entries);
    STORE_PAIR(other);
    asm jmp short more_music
check_other:
    asm les bx,dword ptr other
    asm test word ptr es:[bx+E_FLAGS],1
    asm jz advance_other
    asm mov ax,es:[bx+E_VOICE]
    asm or ax,es:[bx+E_VOICE+2]
    asm jz advance_other
    asm cmp es:[bx+E_ID],si
    asm jz advance_other
    asm push word ptr es:[bx+E_ID]
    asm call far ptr driver_stop
    asm add sp,2
advance_other:
    asm les bx,dword ptr other
    asm mov ax,es:[bx+E_NEXT+2]
    asm mov dx,es:[bx+E_NEXT]
    STORE_PAIR(other);
more_music:
    TEST_PAIR(other);
    asm jnz check_other
    asm cmp word ptr play_mode,0
    asm jz defer_music
    asm cmp word ptr play_mode,-1
    asm jnz create_voice
defer_music:
    entry->flags |= DEFERRED;
    _AX = 1;
    LEAVE_SI;
create_voice:
    asm les bx,dword ptr entry
    asm push word ptr es:[bx+E_DATA+2]
    asm push word ptr es:[bx+E_DATA]
    asm call far ptr make_voice
    asm add sp,4
    asm les bx,dword ptr entry
    asm mov es:[bx+E_VOICE+2],dx
    asm mov es:[bx+E_VOICE],ax
    _AX |= _DX;
    asm jnz repeat_song
    asm jmp failed
repeat_song:
    asm test word ptr es:[bx+E_FLAGS],2
    asm jz once_song
    _AX = 1;
    asm jmp short set_repeat
once_song:
    _AX ^= _AX;
set_repeat:
    asm les bx,dword ptr entry
    asm les bx,es:[bx+E_VOICE]
    asm mov es:[bx+V_REPEAT],al
    asm les bx,dword ptr entry
    asm mov al,es:[bx+E_PRIORITY]
    asm les bx,es:[bx+E_VOICE]
    asm mov es:[bx+V_RANK],al
    asm mov ax,7fh
    asm push ax
    _AX ^= _AX;
    asm push ax
    asm les bx,dword ptr entry
    asm push word ptr es:[bx+E_VOICE+2]
    asm push word ptr es:[bx+E_VOICE]
    asm call far ptr start_linked_voice
    asm add sp,8
    _AX |= _DX;
    asm jnz started
    asm jmp failed
started:
    _AX = 1;
    LEAVE_SI;
    asm jmp failed
play_effect:
    asm les bx,dword ptr entry
    asm push word ptr es:[bx+E_DATA+2]
    asm push word ptr es:[bx+E_DATA]
    asm call far ptr find_voice
    asm add sp,4
    _AX |= _DX;
    asm jnz success
    asm cmp word ptr play_mode,0
    asm jz check_repeat
    asm cmp word ptr play_mode,-2
    asm jnz create_effect
check_repeat:
    asm les bx,dword ptr entry
    asm test word ptr es:[bx+E_FLAGS],2
    asm jz skip_effect
    asm or word ptr es:[bx+E_FLAGS],10h
    _AX = 1;
    LEAVE_SI;
skip_effect:
    _AX = 1;
    LEAVE_SI;
create_effect:
    asm les bx,dword ptr entry
    asm test word ptr es:[bx+E_FLAGS],2
    asm jz once_effect
    _AX = 1;
    asm jmp short set_effect_repeat
once_effect:
    _AX ^= _AX;
set_effect_repeat:
    asm mov word ptr repeat,ax
    asm mov al,byte ptr repeat
    asm push ax
    asm mov ax,7fh
    asm push ax
    asm les bx,dword ptr entry
    asm push word ptr es:[bx+E_DATA+2]
    asm push word ptr es:[bx+E_DATA]
    asm call far ptr start_effect
    asm add sp,8
    _AX = 1;
    LEAVE_SI;
success:
    _AX = 1;
    LEAVE_SI;
failed:
    _AX ^= _AX;
}
