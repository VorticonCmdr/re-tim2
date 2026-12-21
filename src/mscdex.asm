; 0AB2:0005. CD audio requests through MSCDEX, INT 2Fh.
MSCDEX_TEXT segment byte public 'CODE'
assume cs:MSCDEX_TEXT
public _mscdex_drive, _mscdex_play, _mscdex_stop, _mscdex_playing
public _track_start, _track_length, _audio_position, _head_position, _restart_track

drive_number dw -1
playing_track dw -1
last_track dw -1
scratch dd 0
last_sector dd 0

; The IOCTL transfer buffer and count overlap the play request's
; starting sector and length. All the request storage lives in CS.
request db 0,0
command db 0
status_word dw 0
    db 8 dup (0)
    db 0
buffer_offset dw 0
buffer_segment dw 0
transfer_size dw 0
    dw 0
    dd 0
track_info db 11
track_id db 0
frames db 0
seconds db 0
minutes db 0
hours db 0
    db 0
head_info db 1,0
head_sector dd 0

_mscdex_drive label far
    mov ax,1500h
    mov bx,0
    int 2fh
    xor ax,ax
    or bx,bx
    jz drive_done
    mov ax,150bh
    int 2fh
    or ax,ax
    jz drive_done
    xor ax,ax
    cmp bx,0adadh
    jne drive_done
    mov ax,cx
    mov cs:drive_number,ax
    add ax,'A'
drive_done:
    retf

ioctl_input macro record_name, count
    mov cs:command,3
    mov byte ptr cs:request,1ah
    mov cs:transfer_size,count
    mov cs:buffer_segment,cs
    mov cs:buffer_offset,offset record_name
    call send_request
endm

; Convert the track's absolute time to 75 Hz frames in DX:AX.
_track_start label far
    push bp
    mov bp,sp
    mov cx,cs:drive_number
    cmp cx,-1
    jne read_track
    push cs
    call near ptr _mscdex_drive
    or ax,ax
    jz track_error
read_track:
    mov ax,[bp+6]
    mov cs:track_id,al
    ioctl_input track_info,7
    jnz track_error
    mov al,cs:hours
    mov bx,60
    mul bl
    add al,cs:minutes
    mul bx
    mov cl,cs:seconds
    mov ch,0
    add ax,cx
    mov bx,75
    mul bx
    mov cl,cs:frames
    add ax,cx
    adc dx,0
    jmp short track_done
    nop
track_error:
    mov ax,-1
    mov dx,-1
track_done:
    pop bp
    retf

get_start macro
    push ax
    push cs
    call near ptr _track_start
    add sp,2
    cmp dx,-1
endm

_track_length label far
    push bp
    mov bp,sp
    mov ax,[bp+6]
    get_start
    je length_done
    mov word ptr cs:scratch,ax
    mov word ptr cs:scratch+2,dx
    mov ax,[bp+6]
    inc ax
    get_start
    je length_done
    sub ax,word ptr cs:scratch
    sbb dx,word ptr cs:scratch+2
length_done:
    pop bp
    retf

_mscdex_play label far
    push bp
    mov bp,sp
    mov ax,[bp+6]
    push ax
    push cs
    call near ptr _track_length
    add sp,2
    cmp dx,-1
    je play_error
    mov word ptr cs:scratch,ax
    mov word ptr cs:scratch+2,dx
    mov ax,[bp+6]
    get_start
    je play_error
    ; Convert the absolute frame address to a logical sector.
    sub ax,150
    sbb dx,0
    mov cs:buffer_offset,ax
    mov cs:buffer_segment,dx
    mov ax,word ptr cs:scratch
    mov dx,word ptr cs:scratch+2
    mov cs:transfer_size,ax
    mov word ptr cs:transfer_size+2,dx
    mov cs:command,84h
    mov byte ptr cs:request,16h
    call send_request
    jnz play_error
    mov ax,[bp+6]
    mov cs:playing_track,ax
    mov cs:last_track,ax
    mov word ptr cs:last_sector,0
    mov word ptr cs:last_sector+2,0
    mov ax,1
    jmp short play_done
    nop
play_error:
    xor ax,ax
play_done:
    pop bp
    retf

_mscdex_stop label far
    mov cs:command,85h
    mov byte ptr cs:request,0dh
    call send_request
    mov ax,-1
    mov cs:playing_track,ax
    mov cs:last_track,ax
    retf

; Playback ends when the head passes the next track or moves backwards.
_mscdex_playing label far
    mov cx,cs:drive_number
    cmp cx,-1
    jne check_track
    push cs
    call near ptr _mscdex_drive
    or ax,ax
    jz check_track
    jmp short inactive
    nop
check_track:
    mov ax,cs:playing_track
    cmp ax,-1
    je inactive
    push cs
    call near ptr _head_position
    nop
    cmp dx,-1
    je inactive
    mov word ptr cs:scratch,ax
    mov word ptr cs:scratch+2,dx
    mov ax,cs:playing_track
    inc ax
    get_start
    je inactive
    cmp dx,word ptr cs:scratch+2
    jl inactive
    jne check_progress
    cmp ax,word ptr cs:scratch
    jb inactive
check_progress:
    mov ax,word ptr cs:scratch
    mov dx,word ptr cs:scratch+2
    cmp dx,word ptr cs:last_sector+2
    jl rewound
    jne active
    cmp ax,word ptr cs:last_sector
    jb rewound
active:
    mov word ptr cs:last_sector,ax
    mov word ptr cs:last_sector+2,dx
    mov ax,1
    jmp short playing_done
    nop
rewound:
    mov cs:playing_track,-1
inactive:
    xor ax,ax
playing_done:
    or ax,ax
    retf

_audio_position label far
    push cs
    call near ptr _mscdex_playing
    or ax,ax
    jz no_position
_head_position label far
    mov cx,cs:drive_number
    mov cs:track_id,cl
    ioctl_input head_info,6
    jnz no_position
    mov ax,word ptr cs:head_sector
    mov dx,word ptr cs:head_sector+2
    jmp short position_done
    nop
no_position:
    xor ax,ax
    xor dx,dx
position_done:
    retf

_restart_track label far
    mov ax,cs:last_track
    cmp ax,-1
    je restart_failed
    push ax
    push cs
    call near ptr _mscdex_play
    or ax,ax
    pop ax
    jnz restart_done
restart_failed:
    xor ax,ax
restart_done:
    retf

send_request:
    mov ax,cs
    mov es,ax
    mov bx,offset request
    mov cx,cs:drive_number
    mov ax,1510h
    int 2fh
    mov ah,byte ptr cs:status_word+1
    and ah,80h
    jnz request_error
    mov ax,0
    jmp short request_done
    nop
request_error:
    mov ax,-1
request_done:
    or ax,ax
    ret

MSCDEX_TEXT ends
end
