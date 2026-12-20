/* An SSM score can carry several device arrangements. Collect the chosen
   six-byte track descriptors, sort by source offset, then write a compact
   header and contiguous track data. Leave at least 38 bytes for prepare_tracks. */
#include "driver.h"
#pragma warn -rvl

/* The switch table immediately precedes the track-list destructor.
   Address the code eight bytes past the table in the same code record. */
void score_cases(void);
#define FREE_TRACKS score_cases+8

/* 3C60:290E */
Block read_score(int file, long length, long *size, int kind)
{
    Track far *track;
    Byte device;
    long bytes;
    Track far *head;
    Block buffer;

    (void)kind;  /* Filtered tracks always use MUSIC_MEM. */
    head = 0;
    buffer = 0;
    /* The installed driver uses SHL here. Borland 4 normally doubles
       the index with ADD BX,BX when lowering the equivalent switch. */
    asm mov bx,music_device
    asm cmp bx,5
    asm je tandy
    asm jg extended
    asm cmp bx,3
    asm ja unsupported
    asm shl bx,1
    asm jmp word ptr cs:score_cases[bx]
extended:
    asm cmp bx,6
    asm je adlib
    asm cmp bx,7
    asm je general_midi
    asm cmp bx,126
    asm je custom
    asm jmp short unsupported
standard:
    device = 18;
    asm jmp short open_score
tandy:
    device = 19;
    asm jmp short open_score
adlib:
    device = 0;
    asm jmp short open_score
mt32:
    device = 12;
    asm jmp short open_score
custom:
    device = track_device;
    asm jmp short open_score
general_midi:
    device = 7;
    asm jmp short open_score
unsupported:
    RETURN_NULL;
    LEAVE_DI;
open_score:
    asm push word ptr length+2
    asm push word ptr length
    asm mov ax,offset score_mode
    asm push ax
    asm push word ptr file
    _AX ^= _AX;
    asm push ax
    asm call far ptr open_sound_stream
    asm add sp,0ah
    _DI = _AX;
    _AX |= _AX;
    asm jnl select_device
    asm jmp discard_list
select_device:
    asm mov al,byte ptr device
    asm push ax
    asm push di
    asm call far ptr find_score_device
    asm add sp,4
    _AX |= _AX;
    asm jnz get_tracks
    asm jmp invalid_score
get_tracks:
    head = read_track_list(_DI);
    _AX |= _DX;
    asm jnz measure_score
    asm jmp invalid_score
measure_score:
    LOAD_PAIR(head);
    STORE_PAIR(track);
    bytes = 0;
    asm mov si,5
    asm jmp short more_tracks
measure_track:
    asm les bx,dword ptr track
    asm mov ax,es:[bx+2]
    asm add word ptr bytes,ax
    asm adc word ptr bytes+2,0
    asm add si,6
    asm mov ax,es:[bx+6]
    asm mov dx,es:[bx+4]
    STORE_PAIR(track);
more_tracks:
    TEST_PAIR(track);
    asm jnz measure_track
    asm test si,1
    asm jz check_header
    asm inc si
check_header:
    asm cmp si,26h
    asm jc min_header
    _AX = _SI;
    asm jmp short allocate_score
min_header:
    asm mov ax,26h
allocate_score:
    _SI = _AX;
    asm add word ptr bytes,si
    asm adc word ptr bytes+2,0
    asm mov ax,4
    asm push ax
    LOAD_PAIR(bytes);
    asm add dx,1
    asm adc ax,0
    asm push ax
    asm push dx
    asm call far ptr alloc_sound
    asm add sp,6
    STORE_RESULT(buffer);
    _AX |= _DX;
    asm jz close_failed
    asm mov al,byte ptr device
    asm mov ah,0
    asm push ax
    asm push si
    asm push word ptr buffer+2
    asm push word ptr buffer
    asm push word ptr head+2
    asm push word ptr head
    asm push di
    asm call far ptr copy_tracks
    asm add sp,0eh
    _AX |= _AX;
    asm jz close_failed
    asm push word ptr head+2
    asm push word ptr head
    asm call far ptr FREE_TRACKS
    asm add sp,4
    asm cmp word ptr size,0
    asm jz close_score
    asm mov bx,word ptr size
    LOAD_PAIR(bytes);
    asm mov [bx+2],ax
    asm mov [bx],dx
close_score:
    close_sound_stream(_DI);
    RETURN_PAIR(buffer);
    LEAVE_DI;
    asm jmp short close_failed
invalid_score:
    driver_error = 2;
close_failed:
    close_sound_stream(_DI);
discard_list:
    asm push word ptr head+2
    asm push word ptr head
    asm call far ptr FREE_TRACKS
    asm add sp,4
    RETURN_NULL;
}

#pragma option -k-
void score_cases(void)
{
    /* Locations of the four six-byte cases starting at standard. */
    asm dw offset read_score+44h  /* standard */
    asm dw offset read_score+4ah  /* Tandy */
    asm dw offset read_score+50h  /* AdLib */
    asm dw offset read_score+56h  /* MT-32 */

    /* 3C60:2AD7. free_track_list(Track far *head) */
    asm push bp
    _BP = _SP;
    asm sub sp,4
    asm jmp short check_track
free_next:
    asm mov ax,word ptr [bp+8]
    asm mov dx,word ptr [bp+6]
    asm mov word ptr [bp-2],ax
    asm mov word ptr [bp-4],dx
    asm les bx,dword ptr [bp+6]
    asm mov ax,es:[bx+6]
    asm mov dx,es:[bx+4]
    asm mov word ptr [bp+8],ax
    asm mov word ptr [bp+6],dx
    asm mov ax,9
    asm push ax
    asm push word ptr [bp-2]
    asm push word ptr [bp-4]
    asm call far ptr free_sound
    asm add sp,6
check_track:
    asm mov ax,word ptr [bp+6]
    asm or ax,word ptr [bp+8]
    asm jnz free_next
    _SP = _BP;
    asm pop bp
}
#pragma option -k

/* 3C60:2B1A */
int find_score_device(int file, Byte device)
{
    Byte id, channel, tag;

    _SI = file;
    read_sound_stream(_SI, &tag, 1);
    asm cmp ax,1
    asm jz check_magic
    _AX ^= _AX;
    LEAVE_SI;
check_magic:
    asm cmp byte ptr tag,84h
    asm jz read_header
    _AX ^= _AX;
    LEAVE_SI;
read_header:
    read_sound_stream(_SI, &tag, 1);
    asm cmp ax,1
    asm jz read_device
    _AX ^= _AX;
    LEAVE_SI;
read_device:
    read_sound_stream(_SI, &id, 1);
    asm cmp ax,1
    asm jnz bad_device
    asm jmp check_device
bad_device:
    _AX ^= _AX;
    LEAVE_SI;
    asm jmp short check_device
skip_device:
    asm cmp byte ptr id,0ffh
    asm jz missing_device
    read_sound_stream(_SI, &channel, 1);
    asm cmp ax,1
    asm jz more_rows
missing_device:
    _AX ^= _AX;
    LEAVE_SI;
    asm jmp short more_rows
skip_row:
    asm mov ax,1
    asm push ax
    _AX ^= _AX;
    asm mov dx,5
    asm push ax
    asm push dx
    asm push si
    asm call far ptr seek_sound_stream
    asm add sp,8
    read_sound_stream(_SI, &channel, 1);
    asm cmp ax,1
    asm jz more_rows
    _AX ^= _AX;
    LEAVE_SI;
more_rows:
    asm cmp byte ptr channel,0ffh
    asm jnz skip_row
    read_sound_stream(_SI, &id, 1);
    asm cmp ax,1
    asm jz check_device
    _AX ^= _AX;
    LEAVE_SI;
check_device:
    asm mov al,byte ptr id
    asm cmp al,byte ptr device
    asm jz found_device
    asm jmp skip_device
found_device:
    _AX = 1;
}

/* 3C60:2C1F */
Track far *read_track_list(int file)
{
    Byte channel;
    Track far *head, far *track;

    _SI = file;
    head = 0;
    read_sound_stream(_SI, &channel, 1);
    asm jmp short next_row
read_row:
    asm les bx,dword ptr track
    asm mov word ptr es:[bx+6],0
    asm mov word ptr es:[bx+4],0
    asm mov ax,1
    asm push ax
    _AX ^= _AX;
    asm mov dx,1
    asm push ax
    asm push dx
    asm push si
    asm call far ptr seek_sound_stream
    asm add sp,8
    asm mov ax,4
    asm push ax
    asm push word ptr track+2
    asm push word ptr track
    asm push si
    asm call far ptr read_sound_stream
    asm add sp,8
    read_sound_stream(_SI, &channel, 1);
    TEST_PAIR(head);
    asm jnz sort_track
    LOAD_PAIR(track);
    STORE_PAIR(head);
    asm jmp short next_row
sort_track:
    asm push word ptr track+2
    asm push word ptr track
    asm push word ptr head+2
    asm push word ptr head
    asm call far ptr insert_track
    asm add sp,8
    STORE_RESULT(head);
next_row:
    asm cmp byte ptr channel,0ffh
    asm jz end_list
    ALLOCATE(8, 9);
    STORE_RESULT(track);
    _AX |= _DX;
    asm jz end_list
    asm jmp read_row
end_list:
    asm cmp byte ptr channel,0ffh
    asm jz return_list
    asm push word ptr head+2
    asm push word ptr head
    asm push cs
    asm call near ptr FREE_TRACKS
    asm add sp,4
return_list:
    RETURN_PAIR(head);
}

/* 3C60:2D03 */
Track far *insert_track(Track far *head, Track far *track)
{
    Track far *p, far *prev;

    TEST_PAIR(head);
    asm jnz compare_head
    asm jmp return_head
compare_head:
    asm les bx,dword ptr head
    asm mov ax,es:[bx]
    asm les bx,dword ptr track
    asm cmp ax,es:[bx]
    asm jc find_slot
    LOAD_PAIR(head);
    asm mov es:[bx+6],ax
    asm mov es:[bx+4],dx
    LOAD_PAIR(track);
    STORE_PAIR(head);
    asm jmp short return_head
find_slot:
    LOAD_PAIR(head);
    STORE_PAIR(p);
    STORE_PAIR(prev);
advance_track:
    LOAD_PAIR(p);
    STORE_PAIR(prev);
    asm les bx,dword ptr p
    asm mov ax,es:[bx+6]
    asm mov dx,es:[bx+4]
    STORE_PAIR(p);
    TEST_PAIR(p);
    asm jz link_track
    asm les bx,dword ptr p
    asm mov ax,es:[bx]
    asm les bx,dword ptr track
    asm cmp ax,es:[bx]
    asm jc advance_track
link_track:
    asm les bx,dword ptr track
    LOAD_PAIR(p);
    asm mov es:[bx+6],ax
    asm mov es:[bx+4],dx
    asm les bx,dword ptr prev
    LOAD_PAIR(track);
    asm mov es:[bx+6],ax
    asm mov es:[bx+4],dx
return_head:
    RETURN_PAIR(head);
}

/* 3C60:2DAF */
int copy_tracks(int file, Track far *track, Block buffer, unsigned header, Byte device)
{
    Block data, row;

    _SI = file;
    LOAD_PAIR(buffer);
    STORE_PAIR(row);
    STORE_PAIR(data);
    asm mov ax,word ptr header
    asm add word ptr data,ax
    asm les bx,dword ptr row
    asm mov byte ptr es:[bx],84h
    asm inc word ptr row
    asm les bx,dword ptr row
    asm mov byte ptr es:[bx],0
    asm inc word ptr row
    asm les bx,dword ptr row
    asm mov al,byte ptr device
    asm mov es:[bx],al
    asm inc word ptr row
    asm jmp more_data
copy_track:
    asm les bx,dword ptr row
    asm mov byte ptr es:[bx],0
    asm mov byte ptr es:[bx+1],0
    asm mov ax,word ptr data
    _DX ^= _DX;
    asm sub ax,word ptr buffer
    asm sbb dx,0
    asm add ax,0fffeh
    asm mov es:[bx+2],ax
    asm les bx,dword ptr track
    asm mov ax,es:[bx+2]
    asm les bx,dword ptr row
    asm mov es:[bx+4],ax
    _AX ^= _AX;
    asm push ax
    asm les bx,dword ptr track
    asm mov ax,es:[bx]
    asm add ax,2
    _DX ^= _DX;
    asm push dx
    asm push ax
    asm push si
    asm call far ptr seek_sound_stream
    asm add sp,8
    asm les bx,dword ptr track
    asm push word ptr es:[bx+2]
    asm push word ptr data+2
    asm push word ptr data
    asm push si
    asm call far ptr read_sound_stream
    asm add sp,8
    asm les bx,dword ptr track
    asm cmp ax,es:[bx+2]
    asm jz next_track
    _AX ^= _AX;
    LEAVE_SI;
next_track:
    asm les bx,dword ptr track
    asm mov ax,es:[bx+2]
    asm add word ptr data,ax
    asm mov ax,es:[bx+6]
    asm mov dx,es:[bx+4]
    STORE_PAIR(track);
    asm add word ptr row,6
more_data:
    TEST_PAIR(track);
    asm jz terminate
    asm jmp copy_track
terminate:
    asm les bx,dword ptr row
    asm mov word ptr es:[bx],0ffffh
    _AX = 1;
}
