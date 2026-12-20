/* A linked voice is addressed by its zero-based index. Standalone effects
   instead scan the shared pool for a slot whose signal is FF. */
#include "driver.h"
#pragma warn -rvl

/* 3C60:2F56 */
Voice far *start_linked_voice(Voice far *voice, int index, int level)
{
    voice = linked_voice(voice, index);
    _AX |= _DX;
    asm jz not_found
    asm les bx,dword ptr voice
    asm mov al,byte ptr level
    asm mov es:[bx+V_LEVEL],al
    asm mov ax,1
    asm push ax
    asm push word ptr voice+2
    asm push bx
    asm call far ptr music_queue
    asm add sp,6
    RETURN_PAIR(voice);
    asm pop bp
    asm retf
not_found:
    RETURN_NULL;
}

/* 3C60:2F9D */
Voice far *linked_voice(Voice far *voice, int index)
{
    asm mov cx,word ptr index
    asm jmp short check_index
advance_voice:
    asm les bx,dword ptr voice
    asm mov ax,es:[bx+V_NEXT+2]
    asm mov dx,es:[bx+V_NEXT]
    STORE_PAIR(voice);
    asm dec cx
check_index:
    TEST_PAIR(voice);
    asm jz found_voice
    _CX |= _CX;
    asm jnz advance_voice
found_voice:
    RETURN_PAIR(voice);
}

/* 3C60:2FCD */
void stop_effect(Block data)
{
    Voice far *voice;

    _SI ^= _SI;
    asm jmp short more_slots
compare_sound:
    EFFECT_INDEX(_SI);
    LOAD_EFFECT;
    STORE_PAIR(voice);
    asm les bx,dword ptr voice
    asm mov ax,es:[bx+V_RESOURCE+2]
    asm mov dx,es:[bx+V_RESOURCE]
    asm cmp ax,word ptr data+2
    asm jnz advance_slot
    asm cmp dx,word ptr data
    asm jnz advance_slot
    asm push word ptr voice+2
    asm push bx
    asm call far ptr music_stop
    asm add sp,4
    asm les bx,dword ptr voice
    asm mov byte ptr es:[bx+V_SIGNAL],0ffh
    LEAVE_SI;
advance_slot:
    asm inc si
more_slots:
    asm cmp si,7
    asm jl compare_sound
}

/* 3C60:3028 */
int free_voices(void)
{
    TEST_PAIR(effect_voices);
    asm jz none_allocated
    _SI ^= _SI;
    asm jmp short more_to_free
free_slot:
    EFFECT_INDEX(_SI);
    asm mov ax,word ptr effect_voices[bx]
    asm or ax,word ptr effect_voices+2[bx]
    asm jz next_slot
    asm mov ax,2
    asm push ax
    EFFECT_INDEX(_SI);
    asm push word ptr effect_voices+2[bx]
    asm push word ptr effect_voices[bx]
    asm call far ptr free_sound
    asm add sp,6
next_slot:
    asm inc si
more_to_free:
    asm cmp si,7
    asm jl free_slot
    _AX = 1;
    asm pop si
    asm pop bp
    asm retf
none_allocated:
    _AX ^= _AX;
}

/* 3C60:3074 */
Voice far *start_effect(Block data, int level, int repeat)
{
    Voice far *voice;

    voice = 0;
    TEST_PAIR(data);
    asm jnz search_slots
    asm jmp no_slot
search_slots:
    _SI ^= _SI;
    asm jmp more_effects
check_slot:
    EFFECT_INDEX(_SI);
    LOAD_EFFECT;
    STORE_PAIR(voice);
    asm les bx,dword ptr voice
    asm cmp byte ptr es:[bx+V_SIGNAL],0ffh
    asm jz setup_effect
    asm jmp next_effect_slot
setup_effect:
    LOAD_PAIR(data);
    asm mov es:[bx+V_RESOURCE+2],ax
    asm mov es:[bx+V_RESOURCE],dx
    asm push ax
    asm push dx
    asm call far ptr skip_sound_header
    asm add sp,4
    asm les bx,dword ptr voice
    asm mov es:[bx+V_DATA+2],dx
    asm mov es:[bx+V_DATA],ax
    asm cmp word ptr effect_options,0
    asm jz direct_level
    asm mov ax,word ptr level
    asm shl ax,1
    asm mov bx,word ptr effect_options
    _BX += _AX;
    asm mov al,[bx]
    asm mov bx,word ptr voice
    asm mov es:[bx+V_REPEAT],al
    asm mov ax,word ptr level
    asm shl ax,1
    asm mov bx,word ptr effect_options
    _BX += _AX;
    asm mov al,[bx+1]
    asm mov bx,word ptr voice
    asm mov es:[bx+V_RANK],al
    asm mov byte ptr es:[bx+V_LEVEL],7fh
    asm jmp short queue_effect
direct_level:
    asm les bx,dword ptr voice
    asm mov al,byte ptr repeat
    asm mov es:[bx+V_REPEAT],al
    asm mov byte ptr es:[bx+V_RANK],1
    asm mov al,byte ptr level
    asm mov es:[bx+V_LEVEL],al
queue_effect:
    _AX ^= _AX;
    asm push ax
    asm push word ptr voice+2
    asm push word ptr voice
    asm call far ptr music_queue
    asm add sp,6
    RETURN_PAIR(voice);
    LEAVE_SI;
next_effect_slot:
    asm inc si
more_effects:
    asm cmp si,7
    asm jnl no_slot
    asm jmp check_slot
no_slot:
    RETURN_NULL;
}

/* 3C60:315F */
void stop_effects(void)
{
    _SI ^= _SI;
    asm jmp short more_to_stop
stop_slot:
    EFFECT_INDEX(_SI);
    asm les bx,dword ptr effect_voices[bx]
    asm cmp byte ptr es:[bx+V_SIGNAL],0ffh
    asm jz advance_stop
    EFFECT_INDEX(_SI);
    asm push word ptr effect_voices+2[bx]
    asm push word ptr effect_voices[bx]
    asm call far ptr music_stop
    asm add sp,4
    EFFECT_INDEX(_SI);
    asm les bx,dword ptr effect_voices[bx]
    asm mov byte ptr es:[bx+V_SIGNAL],0ffh
advance_stop:
    asm inc si
more_to_stop:
    asm cmp si,7
    asm jl stop_slot
}
