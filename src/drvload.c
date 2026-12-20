/* Keep the SSM index while the bank is unchanged. The in-memory index
   prefixes the disk header with a far pointer to its six-byte rows. */
#include "driver.h"
#pragma warn -rvl

/* 3C60:3687 */
int driver_load(int bank, unsigned id)
{
    long position, bytes;
    IndexRow far *row;

    _DI = id;
    _DI |= _DI;
    asm jz change_bank
    asm mov ax,word ptr bank
    asm cmp ax,word ptr sound_bank
    asm jnz change_bank
    asm cmp word ptr sound_bank,0
    asm jz change_bank
    asm jmp bank_ready
change_bank:
    asm mov ax,word ptr sound_bank
    asm cmp ax,word ptr bank
    asm jz acquire_bank
    asm cmp word ptr bank_owned,0
    asm jz acquire_bank
    close_bank(_AX);
    sound_bank = 0;
    bank_owned = 0;
acquire_bank:
    is_bank(bank);
    _AX |= _AX;
    asm jz open_file
    asm mov ax,word ptr bank
    asm mov word ptr sound_bank,ax
    asm jmp short read_index
open_file:
    asm push word ptr bank
    asm call far ptr open_bank
    asm add sp,2
    asm mov word ptr sound_bank,ax
    _AX |= _AX;
    asm jnz own_bank
    asm jmp failed
own_bank:
    bank_owned = 1;
read_index:
    _AX ^= _AX;
    asm push ax
    asm call far ptr driver_release
    asm add sp,2
    _AX ^= _AX;
    asm push ax
    asm mov dx,0ch
    asm push ax
    asm push dx
    asm push word ptr sound_bank
    asm call far ptr resource_seek
    asm add sp,8
    asm push word ptr sound_bank
    asm mov ax,1
    asm push ax
    asm mov ax,4
    asm push ax
    asm lea ax,bytes
    asm push ax
    asm call far ptr resource_read
    asm add sp,8
    asm cmp ax,1
    asm jz check_old_index
    asm jmp failed
check_old_index:
    TEST_PAIR(sound_index);
    asm jz allocate_index
    free_sound(sound_index, INDEX_MEM);
allocate_index:
    asm mov ax,0ah
    asm push ax
    LOAD_PAIR(bytes);
    asm add dx,4
    asm adc ax,0
    asm push ax
    asm push dx
    asm call far ptr alloc_sound
    asm add sp,6
    STORE_RESULT(sound_index);
    _AX |= _DX;
    asm jnz read_rows
    asm jmp failed
read_rows:
    asm push word ptr sound_bank
    _AX ^= _AX;
    asm mov dx,1
    asm push ax
    asm push dx
    asm push word ptr bytes+2
    asm push word ptr bytes
    asm mov ax,word ptr sound_index
    asm add ax,4
    asm push word ptr sound_index+2
    asm push ax
    asm call far ptr read_far
    asm add sp,0eh
    _DX |= _DX;
    asm jz check_count
    asm jmp failed
check_count:
    asm cmp ax,1
    asm jz check_version
    asm jmp failed
check_version:
    asm les bx,dword ptr sound_index
    asm cmp word ptr es:[bx+4],2
    asm jz set_rows
    asm jmp failed
set_rows:
    LOAD_PAIR(sound_index);
    asm add dx,9
    asm les bx,dword ptr sound_index
    asm mov es:[bx+2],ax
    asm mov es:[bx],dx
bank_ready:
    _DI |= _DI;
    asm jng lookup_row
    find_sound_entry(_DI);
    _AX |= _DX;
    asm jz lookup_row
    asm mov ax,word ptr sound_bank
    LEAVE_DI;
lookup_row:
    asm les bx,dword ptr sound_index
    asm mov ax,es:[bx+2]
    asm mov dx,es:[bx]
    STORE_PAIR(row);
    _DI |= _DI;
    asm jg search_index
    asm jmp load_all
search_index:
    position = 0;
    _SI ^= _SI;
    asm jmp short more_rows
compare_id:
    asm les bx,dword ptr row
    asm cmp es:[bx],di
    asm jnz next_row
    asm mov ax,es:[bx+4]
    asm mov dx,es:[bx+2]
    STORE_PAIR(position);
    asm jmp short check_offset
next_row:
    asm inc si
    asm add word ptr row,6
more_rows:
    asm les bx,dword ptr sound_index
    asm cmp es:[bx+6],si
    asm jg compare_id
check_offset:
    TEST_PAIR(position);
    asm jnz load_one
    _AX ^= _AX;
    LEAVE_DI;
load_one:
    _AX ^= _AX;
    asm push ax
    LOAD_PAIR(position);
    asm add dx,4
    asm adc ax,0
    asm push ax
    asm push dx
    asm push word ptr sound_bank
    asm call far ptr resource_seek
    asm add sp,8
    _AX |= _AX;
    asm jnz failed
    asm les bx,dword ptr sound_index
    asm mov al,es:[bx+8]
    asm push ax
    asm push word ptr sound_bank
    asm call far ptr read_sound_entry
    asm add sp,4
    _AX |= _AX;
    asm jnz success
    _AX ^= _AX;
    LEAVE_DI;
    asm jmp short success
load_all:
    _SI ^= _SI;
    asm jmp short more_entries
load_row:
    _AX ^= _AX;
    asm push ax
    asm les bx,dword ptr row
    asm mov ax,es:[bx+4]
    asm mov dx,es:[bx+2]
    asm add dx,4
    asm adc ax,0
    asm push ax
    asm push dx
    asm push word ptr sound_bank
    asm call far ptr resource_seek
    asm add sp,8
    _AX |= _AX;
    asm jnz failed
    asm les bx,dword ptr sound_index
    asm mov al,es:[bx+8]
    asm push ax
    asm push word ptr sound_bank
    asm call far ptr read_sound_entry
    asm add sp,4
    _AX |= _AX;
    asm jz failed
    asm inc si
    asm add word ptr row,6
more_entries:
    asm les bx,dword ptr sound_index
    asm cmp es:[bx+6],si
    asm jg load_row
success:
    asm mov ax,word ptr sound_bank
    LEAVE_DI;
failed:
    asm cmp word ptr sound_bank,0
    asm jz free_index
    asm cmp word ptr bank_owned,0
    asm jz free_index
    close_bank(sound_bank);
free_index:
    TEST_PAIR(sound_index);
    asm jz clear_bank
    free_sound(sound_index, INDEX_MEM);
clear_bank:
    _AX ^= _AX;
    asm push ax
    asm call far ptr driver_release
    asm add sp,2
    sound_bank = 0;
    sound_index = 0;
    _AX ^= _AX;
}
