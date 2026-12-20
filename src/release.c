/* Splice matching entries out of the list. A stack sentinel handles the
   first link while sound_entries tracks the live head. */
#include "driver.h"
#pragma warn -rvl

/* 3C60:32E3 */
int driver_release(int id)
{
    SoundEntry far *prev, far *entry;
    SoundEntry dummy;

    _SI = id;
    _DI ^= _DI;
    asm lea ax,dummy
    asm mov word ptr prev+2,ss
    asm mov word ptr prev,ax
    LOAD_PAIR(sound_entries);
    STORE_PAIR(entry);
    _SI |= _SI;
    asm jz clear_effects
    asm cmp si,-2
    asm jz clear_effects
    asm jmp more_entries
clear_effects:
    stop_effects();
    asm jmp more_entries
    asm jmp more_entries
check_entry:
    _SI |= _SI;
    asm jz unlink_entry
    asm les bx,dword ptr entry
    asm cmp es:[bx+E_ID],si
    asm jz unlink_entry
    asm cmp si,-1
    asm jnz check_effects
    asm test word ptr es:[bx+E_FLAGS],1
    asm jnz unlink_entry
check_effects:
    asm cmp si,-2
    asm jz match_effect
    asm jmp keep_entry
match_effect:
    asm les bx,dword ptr entry
    asm test word ptr es:[bx+E_FLAGS],1
    asm jz unlink_entry
    asm jmp keep_entry
unlink_entry:
    _DI = 1;
    asm les bx,dword ptr entry
    asm push word ptr es:[bx+E_ID]
    asm call far ptr driver_stop
    asm add sp,2
    LOAD_PAIR(entry);
    asm cmp ax,word ptr sound_entries+2
    asm jnz update_link
    asm cmp dx,word ptr sound_entries
    asm jnz update_link
    asm les bx,dword ptr entry
    asm mov ax,es:[bx+E_NEXT+2]
    asm mov dx,es:[bx+E_NEXT]
    STORE_PAIR(sound_entries);
update_link:
    asm les bx,dword ptr entry
    asm mov ax,es:[bx+E_NEXT+2]
    asm mov dx,es:[bx+E_NEXT]
    asm les bx,dword ptr prev
    asm mov es:[bx+E_NEXT+2],ax
    asm mov es:[bx+E_NEXT],dx
    asm les bx,dword ptr entry
    asm test word ptr es:[bx+E_FLAGS],1
    asm jz free_effect
    asm mov ax,4
    asm push ax
    asm push word ptr es:[bx+E_DATA+2]
    asm push word ptr es:[bx+E_DATA]
    asm call far ptr free_sound
    asm add sp,6
    asm jmp short free_entry
free_effect:
    asm mov ax,7
    asm push ax
    asm les bx,dword ptr entry
    asm push word ptr es:[bx+E_DATA+2]
    asm push word ptr es:[bx+E_DATA]
    asm call far ptr free_sound
    asm add sp,6
free_entry:
    free_sound(entry, ENTRY_MEM);
    _DI |= _DI;
    asm jz advance_entry
    _SI |= _SI;
    asm jng advance_entry
    _AX = _DI;
    LEAVE_DI;
    asm jmp short advance_entry
keep_entry:
    LOAD_PAIR(entry);
    STORE_PAIR(prev);
advance_entry:
    asm les bx,dword ptr prev
    asm mov ax,es:[bx+E_NEXT+2]
    asm mov dx,es:[bx+E_NEXT]
    STORE_PAIR(entry);
more_entries:
    TEST_PAIR(entry);
    asm jz done
    asm jmp check_entry
done:
    _AX = _DI;
}
