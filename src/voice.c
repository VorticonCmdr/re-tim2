/* The second byte counts the extra bytes after the two-byte sound header. */
#include "driver.h"
#pragma warn -rvl

/* 3C60:2840 */
Block skip_sound_header(Block data)
{
    asm les bx,dword ptr data
    asm mov al,es:[bx+1]
    asm mov ah,0
    asm mov dx,word ptr data+2
    asm push ax
    asm mov ax,word ptr data
    asm pop bx
    _AX += _BX;
    asm add ax,2
}

/* 3C60:285B */
Voice far *make_voice(Block data)
{
    Voice far *voice;

    ALLOCATE(378, 2);
    STORE_RESULT(voice);
    _AX |= _DX;
    asm jz no_voice
    asm les bx,dword ptr voice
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
    LOAD_PAIR(voice);
    asm add dx,V_DATA
    asm mov es:[bx+V_STREAMS+2],ax
    asm mov es:[bx+V_STREAMS],dx
    asm mov byte ptr es:[bx+V_LEVEL],7fh
    asm mov word ptr es:[bx+V_NEXT+2],0
    asm mov word ptr es:[bx+V_NEXT],0
    RETURN_PAIR(voice);
    LEAVE;
no_voice:
    RETURN_NULL;
}

/* 3C60:28E0 */
void stop_linked_voice(Voice far *voice, int index)
{
    voice = linked_voice(voice, index);
    _AX |= _DX;
    asm jz done
    asm push word ptr voice+2
    asm push word ptr voice
    asm call far ptr music_stop
    asm add sp,4
done:
    ;
}
