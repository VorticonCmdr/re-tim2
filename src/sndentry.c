/* Each bank entry starts with a length, ID, priority and flags. Format 99
   stores the payload directly. Other formats use the sound stream reader. */
#include "driver.h"
#pragma warn -rvl

/* 3C60:3D86 */
int read_sound_entry(int file, Byte format)
{
    long length, bytes;
    SoundEntry far *entry;
    int value;

    _SI = file;
    resource_read(&length, 4, 1, _SI);
    resource_read(&value, 2, 1, _SI);
    ALLOCATE(20, 3);
    STORE_RESULT(entry);
    _AX |= _DX;
    asm jnz read_attributes
    _AX ^= _AX;
    LEAVE_DI;
read_attributes:
    asm les bx,dword ptr entry
    asm mov ax,word ptr value
    asm mov es:[bx+E_ID],ax
    resource_read(&value, 1, 1, _SI);
    asm mov al,byte ptr value
    asm mov ah,0
    asm les bx,dword ptr entry
    asm mov es:[bx+E_PRIORITY],ax
    resource_read(&value, 1, 1, _SI);
    asm mov al,byte ptr value
    asm mov ah,0
    asm les bx,dword ptr entry
    asm mov es:[bx+E_FLAGS],ax
    asm test word ptr es:[bx+E_FLAGS],1
    asm jz effect_type
    asm mov ax,4
    asm jmp short set_type
effect_type:
    asm mov ax,7
set_type:
    _DI = _AX;
    LOAD_PAIR(length);
    asm add dx,-4
    asm adc ax,0ffffh
    STORE_PAIR(length);
    asm les bx,dword ptr entry
    asm mov word ptr es:[bx+E_DATA+2],0
    asm mov word ptr es:[bx+E_DATA],0
    asm cmp byte ptr format,63h
    asm jnz decode_score
    asm push di
    asm push word ptr length+2
    asm push dx
    asm call far ptr alloc_sound
    asm add sp,6
    asm les bx,dword ptr entry
    asm mov es:[bx+E_DATA+2],dx
    asm mov es:[bx+E_DATA],ax
    _AX |= _DX;
    asm jz failed
    asm push si
    _AX ^= _AX;
    asm mov dx,1
    asm push ax
    asm push dx
    asm push word ptr length+2
    asm push word ptr length
    asm push word ptr es:[bx+E_DATA+2]
    asm push word ptr es:[bx+E_DATA]
    asm call far ptr read_far
    asm add sp,0eh
    _DX |= _DX;
    asm jnz failed
    asm cmp ax,1
    asm jnz failed
    asm jmp link_entry
failed:
    free_sound(entry, ENTRY_MEM);
    _AX ^= _AX;
    LEAVE_DI;
    asm jmp link_entry
decode_score:
    asm cmp word ptr filter_tracks,0
    asm jz whole_block
    asm push di
    asm lea ax,bytes
    asm push ax
    asm push word ptr length+2
    asm push word ptr length
    asm push si
    asm call far ptr read_score
    asm add sp,0ah
    asm les bx,dword ptr entry
    asm mov es:[bx+E_DATA+2],dx
    asm mov es:[bx+E_DATA],ax
    _AX |= _DX;
    asm jnz link_entry
    asm mov ax,3
    asm push ax
    asm push word ptr entry+2
    asm push bx
    asm call far ptr free_sound
    asm add sp,6
    _AX ^= _AX;
    LEAVE_DI;
    asm jmp short link_entry
whole_block:
    asm push di
    asm lea ax,bytes
    asm push ax
    asm push word ptr length+2
    asm push word ptr length
    asm push si
    asm call far ptr read_sound_block
    asm add sp,0ah
    asm les bx,dword ptr entry
    asm mov es:[bx+E_DATA+2],dx
    asm mov es:[bx+E_DATA],ax
    _AX |= _DX;
    asm jnz link_entry
    asm mov ax,3
    asm push ax
    asm push word ptr entry+2
    asm push bx
    asm call far ptr free_sound
    asm add sp,6
    _AX ^= _AX;
    LEAVE_DI;
link_entry:
    asm les bx,dword ptr entry
    LOAD_PAIR(sound_entries);
    asm mov es:[bx+E_NEXT+2],ax
    asm mov es:[bx+E_NEXT],dx
    asm mov ax,word ptr bytes
    asm mov es:[bx+E_SIZE],ax
    LOAD_PAIR(entry);
    STORE_PAIR(sound_entries);
    _AX = 1;
}
