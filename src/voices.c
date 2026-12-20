/* Seven reusable voices handle effects. A music entry owns its own voice.
   The idle signal is FF even if the previous resource pointer still matches. */
#include "driver.h"
#pragma warn -rvl

/* 3C60:2630 */
Voice far *find_voice(Block data)
{
    _CX ^= _CX;
    asm jmp short check_slot
check_voice:
    EFFECT_INDEX(_CX);
    asm les bx,dword ptr effect_voices[bx]
    asm mov ax,es:[bx+V_RESOURCE+2]
    asm mov dx,es:[bx+V_RESOURCE]
    asm cmp ax,word ptr data+2
    asm jnz advance_slot
    asm cmp dx,word ptr data
    asm jnz advance_slot
    EFFECT_INDEX(_CX);
    asm mov bx,word ptr effect_voices[bx]
    asm cmp byte ptr es:[bx+V_SIGNAL],0ffh
    asm jz advance_slot
    EFFECT_INDEX(_CX);
    asm mov dx,word ptr effect_voices+2[bx]
    asm mov ax,word ptr effect_voices[bx]
    asm pop bp
    asm retf
advance_slot:
    asm inc cx
check_slot:
    asm cmp cx,7
    asm jl check_voice
    RETURN_NULL;
}

/* 3C60:2683 */
int allocate_voices(void)
{
    Voice far *voice;

    TEST_PAIR(effect_voices);
    asm jnz unavailable
    _SI ^= _SI;
    asm jmp short more_slots
allocate_slot:
    ALLOCATE(378, 2);
    EFFECT_INDEX(_SI);
    asm mov word ptr effect_voices+2[bx],dx
    asm mov word ptr effect_voices[bx],ax
    _AX |= _DX;
    asm jnz setup_slot
    free_voices();
    _AX ^= _AX;
    LEAVE_SI;
setup_slot:
    EFFECT_INDEX(_SI);
    LOAD_EFFECT;
    STORE_PAIR(voice);
    asm les bx,dword ptr voice
    asm mov byte ptr es:[bx+V_SIGNAL],0ffh
    asm mov ax,word ptr voice+2
    asm add dx,V_DATA
    asm mov es:[bx+V_STREAMS+2],ax
    asm mov es:[bx+V_STREAMS],dx
    asm inc si
more_slots:
    asm cmp si,7
    asm jl allocate_slot
    _AX = 1;
    LEAVE_SI;
unavailable:
    _AX ^= _AX;
}

/* 3C60:2709 */
Voice far *find_playing(int id)
{
    SoundEntry far *entry;
    Voice far *voice;

    _SI = id;
    entry = find_sound_entry(_SI);
    _SI |= _SI;
    asm jng check_list
    asm push word ptr entry+2
    asm push ax
    asm call far ptr playing_voice
    asm add sp,4
    LEAVE_SI;
    asm jmp short check_list
check_entry:
    voice = playing_voice(entry);
    _AX |= _DX;
    asm jz next_entry
    RETURN_PAIR(voice);
    LEAVE_SI;
next_entry:
    entry = find_sound_entry(NEXT_SOUND);
check_list:
    TEST_PAIR(entry);
    asm jnz check_entry
    RETURN_NULL;
}

/* 3C60:277F */
Voice far *playing_voice(SoundEntry far *entry)
{
    asm les bx,dword ptr entry
    asm test word ptr es:[bx+E_FLAGS],1
    asm jz lookup_effect
    asm mov dx,es:[bx+E_VOICE+2]
    asm mov ax,es:[bx+E_VOICE]
    asm pop bp
    asm retf
lookup_effect:
    asm les bx,dword ptr entry
    asm push word ptr es:[bx+E_DATA+2]
    asm push word ptr es:[bx+E_DATA]
    asm call far ptr find_voice
    asm add sp,4
}
