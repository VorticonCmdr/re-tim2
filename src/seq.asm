; 3C60:0008. Resident music sequencer. The timer may enter with an
; arbitrary DS, so the queue, channel maps and driver vector live in CS.
_DATA segment word public 'DATA'
extrn _dac_enabled:word
_DATA ends
DGROUP group _DATA

.286
DRIVER_TEXT segment byte public 'CODE'
assume cs:DRIVER_TEXT,ds:DGROUP
extrn _audio_interrupt:far

public _music_command
public _dispatch_command
public _detect_music
public _init_music
public _shutdown_music
public _suspend_music
public _music_option
public _seek_sequence
public _set_master_volume
public _set_reverb
public _queue_sequence
public _stop_sequence
public _pause_sequence
public _fade_sequence
public _set_loop
public _mute_channels
public _set_sequence_volume
public _set_priority
public _sequence_signal
public _take_signal
public _sequence_cue
public _sequence_time
public _send_note_off
public _send_note_on
public _send_controller
public _send_program
public _send_pitch
public _unlink_sequence
public _assign_channels
public _advance_fade
public _update_volume
public _flush_volumes
public _music_tick
public _check_sample
public _update_sample
public _advance_sequence
public _note_off
public _note_on
public _poly_pressure
public _control_change
public _program_change
public _channel_pressure
public _pitch_bend
public _system_message
public _cue_event
public _skip_message
public _scale_volume
public _sequence_index
public _prepare_tracks
public _music_cue
public _music_priority
public _music_time
public _music_seek
public _music_volume
public _music_pause
public _music_detect
public _music_init
public _music_queue
public _music_fade
public _music_config
public _music_level
public _music_pitch
public _music_stop
public _music_loop
public _music_signal
public _music_reverb
public _music_control
public _music_shutdown
public _music_mute

; ES:BX points to a 378-byte playback record. SI indexes tracks or channels.
seq_streams          equ 8
seq_position         equ 0ch
seq_loop_position    equ 2ch
seq_delay            equ 4ch
seq_loop_delay       equ 6ch
seq_channel          equ 8ch
seq_status           equ 9ch
seq_loop_status      equ 0ach
seq_pitch            equ 0bch
seq_voices           equ 0dah
seq_modulation       equ 0e9h
seq_pan              equ 0f8h
seq_volume           equ 107h
seq_program          equ 116h
seq_last_note        equ 125h
seq_flags            equ 134h
seq_priority         equ 143h
seq_cue              equ 152h
seq_ticks            equ 154h
seq_loop_ticks       equ 156h
seq_signal           equ 158h
seq_kind             equ 159h
seq_loop_flag        equ 15ah
seq_rank             equ 15ch
seq_repeat_flag      equ 15dh
seq_level            equ 15eh
seq_reverb           equ 15fh
seq_fade_end         equ 160h
seq_fade_step        equ 161h
seq_fade_clock       equ 162h
seq_fade_rate        equ 163h
seq_paused           equ 164h
seq_sample           equ 165h

; The sequencer uses the full immediate form of AND r16,000Fh.
; TASM would shorten the mask to a sign-extended byte (83h).
channel_number macro dest
    nosmart
    and dest,0fh
    smart
endm

; TLINK reserves relocation space before relaxing these far calls.
call_local macro target
    db 09ah
    dd target
endm

; Driver function in BP, packed MIDI parameters in AX and CX.
send_music macro request
    push bp
    mov bp,request
    call dword ptr cs:[music_entry]
    pop bp
endm

drv_detect           equ 0
drv_init             equ 1
drv_shutdown         equ 2
drv_tick             equ 3
drv_note_off         equ 4
drv_note_on          equ 5
drv_poly_pressure    equ 6
drv_controller       equ 7
drv_program          equ 8
drv_pressure         equ 9
drv_pitch            equ 10
drv_reverb           equ 11
drv_volume           equ 12
drv_option           equ 13

active_list:
    db 64 dup (0)
sample_list:
    db 64 dup (0)
previous_owner:
    db 128 dup (0)
track_offsets:
    db 32 dup (0)
routing:
    db 16 dup (0ffh)
channel_flags:
    db 16 dup (0)
channel_mode:
    db 16 dup (0)
channel_limit:
    db 16 dup (0)
next_routing:
    db 16 dup (0ffh)
saved_flags:
    db 16 dup (0)
saved_mode:
    db 16 dup (0)
saved_limit:
    db 16 dup (0)
saved_routing:
    db 16 dup (0ffh)
voice_limit:
    db 16 dup (0fh)
pending_volume:
    db 16 dup (0ffh)
saved_mutes:
    db 15 dup (0)
music_entry:
    db 4 dup (0)
cmd_args:
    db 12 dup (0)
track_base:
    db 2 dup (0)
lock_count:
    db 0
first_channel:
    db 0
last_channel:
    db 0fh
device_id:
    db 0
event_channel:
    db 0ffh
event_flags:
    db 0
voice_count:
    db 0
sample_support:
    db 0
running_mask:
    db 0
reverb:
    db 0
free_channels:
    db 0
remap:
    db 0
volume_mode:
    db 0
volume_cursor:
    db 3 dup (0)
seeking:
    db 3 dup (0)
resource_type:
    db 0

; 3C60:020D
_music_command proc far
    push bp
    mov bp,sp
    push es
    push ds
    push di
    push si
    les ax,[bp+8]
    mov cx,[bp+0ch]
    mov word ptr cs:[cmd_args],cx
    mov cx,[bp+0eh]
    mov word ptr cs:[cmd_args+2],cx
    mov cx,[bp+10h]
    mov word ptr cs:[cmd_args+4],cx
    mov cx,[bp+12h]
    mov word ptr cs:[cmd_args+6],cx
    mov cx,[bp+14h]
    mov word ptr cs:[cmd_args+8],cx
    mov cx,[bp+16h]
    mov word ptr cs:[cmd_args+0ah],cx
    mov cx,[bp+6]
    cmp cl,6
    jz L025E
    cmp cl,3
    jz L025E
    cmp cl,4
    jz L025E
    cmp cl,7
    jnz L0266
L025E:
    mov dx,[bp+8]
    mov word ptr cs:[cmd_args],dx
L0266:
    call _dispatch_command
    pop si
    pop di
    pop ds
    pop es
    pop bp
    retf
_music_command endp

; Dispatch CL with ES:AX holding the voice or driver and up to six
; additional words in cmd_args. Some commands return through far pointers.
; 3C60:026F
_dispatch_command proc near
    cmp cl,0
    jnz L02AB
    call_local _detect_music
    xor ah,ah
    cmp al,0ffh
    jnz L0281
    mov ah,al
L0281:
    xor cx,cx
    mov cl,byte ptr cs:[voice_count]
    les bx,dword ptr cs:[cmd_args]
    mov es:[bx],cx
    mov cl,byte ptr cs:[sample_support]
    les bx,dword ptr cs:[cmd_args+4]
    mov es:[bx],cx
    mov cl,byte ptr cs:[device_id]
    les bx,dword ptr cs:[cmd_args+8]
    mov es:[bx],cx
    ret
L02AB:
    cmp cl,1
    jnz L02BB
    mov bx,word ptr cs:[cmd_args]
    call_local _init_music
    ret
L02BB:
    cmp cl,2
    jnz L02C6
    call_local _shutdown_music
    ret
L02C6:
    cmp cl,3
    jnz L02D6
    mov cx,word ptr cs:[cmd_args]
    call_local _suspend_music
    ret
L02D6:
    cmp cl,4
    jnz L02E6
    mov cx,word ptr cs:[cmd_args]
    call_local _music_option
    ret
L02E6:
    cmp cl,5
    jnz L02F1
    call_local _seek_sequence
    ret
L02F1:
    cmp cl,6
    jnz L0301
    mov cx,word ptr cs:[cmd_args]
    call_local _set_master_volume
    ret
L0301:
    cmp cl,7
    jnz L0311
    mov cx,word ptr cs:[cmd_args]
    call_local _set_reverb
    ret
L0311:
    cmp cl,8
    jnz L0321
    mov cx,word ptr cs:[cmd_args]
    call_local _queue_sequence
    ret
L0321:
    cmp cl,9
    jnz L032C
    call_local _stop_sequence
    ret
L032C:
    cmp cl,0ah
    jnz L033C
    mov cl,byte ptr cs:[cmd_args]
    call_local _pause_sequence
    ret
L033C:
    cmp cl,0bh
    jnz L0356
    mov dl,byte ptr cs:[cmd_args]
    mov cl,byte ptr cs:[cmd_args+2]
    mov ch,byte ptr cs:[cmd_args+4]
    call_local _fade_sequence
    ret
L0356:
    cmp cl,0ch
    jnz L0366
    mov cl,byte ptr cs:[cmd_args]
    call_local _set_loop
    ret
L0366:
    cmp cl,0dh
    jnz L0376
    mov cx,word ptr cs:[cmd_args]
    call_local _mute_channels
    ret
L0376:
    cmp cl,0eh
    jnz L0386
    mov cx,word ptr cs:[cmd_args]
    call_local _set_sequence_volume
    ret
L0386:
    cmp cl,0fh
    jnz L0395
    mov cx,word ptr cs:[cmd_args]
    call_local _set_priority
L0395:
    cmp cl,11h
    jnz L03A1
    call_local _sequence_cue
    mov ax,cx
L03A1:
    cmp cl,10h
    jnz L03B0
    call_local _sequence_signal
    mov al,cl
    xor ah,ah
    ret
L03B0:
    cmp cl,19h
    jnz L03BF
    call_local _take_signal
    mov al,cl
    xor ah,ah
    ret
L03BF:
    cmp cl,12h
    jnz L03E9
    call_local _sequence_time
    xor ah,ah
    les bx,dword ptr cs:[cmd_args]
    mov al,dl
    mov es:[bx],ax
    les bx,dword ptr cs:[cmd_args+4]
    mov al,ch
    mov es:[bx],ax
    les bx,dword ptr cs:[cmd_args+8]
    mov al,cl
    mov es:[bx],ax
L03E9:
    cmp cl,13h
    jnz L0403
    mov dl,byte ptr cs:[cmd_args]
    mov ch,byte ptr cs:[cmd_args+2]
    mov cl,byte ptr cs:[cmd_args+4]
    call_local _send_note_off
    ret
L0403:
    cmp cl,14h
    jnz L041D
    mov dl,byte ptr cs:[cmd_args]
    mov ch,byte ptr cs:[cmd_args+2]
    mov cl,byte ptr cs:[cmd_args+4]
    call_local _send_note_on
    ret
L041D:
    cmp cl,15h
    jnz L0437
    mov dl,byte ptr cs:[cmd_args]
    mov ch,byte ptr cs:[cmd_args+2]
    mov cl,byte ptr cs:[cmd_args+4]
    call_local _send_controller
    ret
L0437:
    cmp cl,16h
    jnz L044C
    mov dl,byte ptr cs:[cmd_args]
    mov cl,byte ptr cs:[cmd_args+2]
    call_local _send_program
    ret
L044C:
    cmp cl,17h
    jnz L0461
    mov dl,byte ptr cs:[cmd_args]
    mov cx,word ptr cs:[cmd_args+2]
    call_local _send_pitch
    ret
L0461:
    ret
_dispatch_command endp

; 3C60:0462
_detect_music proc far
    mov word ptr cs:[music_entry],ax
    mov word ptr cs:[music_entry+2],es
    send_music drv_detect
    mov byte ptr cs:[voice_count],cl
    mov byte ptr cs:[device_id],ch
    mov dl,ah
    shr dl,1
    shr dl,1
    shr dl,1
    shr dl,1
    cmp word ptr [_dac_enabled],0
    jz L0493
    or dl,1
L0493:
    mov byte ptr cs:[sample_support],dl
    retf
_detect_music endp

; 3C60:0499
_init_music proc far
    push cx
    send_music drv_init
    mov byte ptr cs:[first_channel],cl
    mov byte ptr cs:[last_channel],ch
    push ax
    xor cl,cl
    send_music drv_reverb
    pop ax
    pop cx
    retf
_init_music endp

; 3C60:04BE
_shutdown_music proc far
    push bx
    push cx
    push es
    push si
    mov cl,0fh
    send_music drv_volume
    send_music drv_shutdown
    pop si
    pop es
    pop cx
    pop bx
    retf
_shutdown_music endp

; 3C60:04DD
_suspend_music proc far
    cmp cx,0
    jnz L04E8
    inc byte ptr cs:[lock_count]
    retf
L04E8:
    cmp byte ptr cs:[lock_count],0
    jz L04F5
    dec byte ptr cs:[lock_count]
L04F5:
    retf
_suspend_music endp

; 3C60:04F6
_music_option proc far
    send_music drv_option
    retf
_music_option endp

; Requeue and advance silently to the saved tick, then restore mutes.
; 3C60:0501
_seek_sequence proc far
    pushf
    cli
    push si
    push ax
    push bx
    push cx
    push dx
    mov bx,ax
    xor ch,ch
    mov cl,es:[bx+seq_kind]
    dec cl
    mov si,0eh
save_mutes:
    mov dl,es:[bx+si+seq_priority]
    and dl,0f0h
    mov byte ptr cs:[si+saved_mutes],dl
    dec si
    jns save_mutes
    mov byte ptr cs:[seeking],1
    call_local _queue_sequence
    mov cx,es:[bx+seq_ticks]
    mov word ptr es:[bx+seq_ticks],0
    mov al,es:[bx+seq_repeat_flag]
    mov byte ptr es:[bx+seq_repeat_flag],1
    cmp cx,0
    jz seek_complete
seek_tick:
    mov dx,es:[bx+seq_ticks]
    call _advance_sequence
    cmp dx,es:[bx+seq_ticks]
    jc L0565
    jz seek_complete
    sub dx,es:[bx+seq_ticks]
    sub cx,dx
L0565:
    cmp cx,es:[bx+seq_ticks]
    jnz seek_tick
seek_complete:
    mov es:[bx+seq_repeat_flag],al
    mov byte ptr cs:[seeking],0
    mov si,0eh
L057A:
    mov dl,byte ptr cs:[si+saved_mutes]
    or es:[bx+si+seq_priority],dl
    dec si
    jns L057A
    call _assign_channels
    pop dx
    pop cx
    pop bx
    pop ax
    pop si
    popf
    retf
_seek_sequence endp

; 3C60:0591
_set_master_volume proc far
    cmp cl,0ffh
    jz L059D
    cmp cl,0fh
    jna L059D
    mov cl,0fh
L059D:
    send_music drv_volume
    retf
_set_master_volume endp

; 3C60:05A8
_set_reverb proc far
    cmp cl,0ffh
    jnz L05B8
    send_music drv_reverb
    retf
L05B8:
    cmp cl,0ah
    jna L05C4
    mov al,byte ptr cs:[reverb]
    xor ah,ah
    retf
L05C4:
    mov al,byte ptr cs:[reverb]
    push es
    push ax
    push bx
    push dx
    mov byte ptr cs:[reverb],cl
    les bx,dword ptr cs:[active_list]
    mov dx,es
    or dx,bx
    jz L05EE
    cmp byte ptr es:[bx+seq_reverb],7fh
    jnz L05EE
    send_music drv_reverb
L05EE:
    pop dx
    pop bx
    pop ax
    pop es
    retf
_set_reverb endp

; Prepare stream pointers, initialize the track state and insert by priority.
; 3C60:05F3
_queue_sequence proc far
    pushf
    cli
    push cx
    push cx
    mov cx,es
    xor di,di
L05FB:
    cmp word ptr cs:[di+active_list],ax
    jnz L0611
    cmp word ptr cs:[di+active_list+2],cx
    jnz L0611
    call _unlink_sequence
    call _assign_channels
    jmp short L0619
L0611:
    add di,4
    cmp di,40h
    jnz L05FB
L0619:
    pop cx
    mov bx,ax
    mov byte ptr es:[bx+seq_kind],1
    cmp cx,0
    jz L062C
    inc byte ptr es:[bx+seq_kind]
L062C:
    call _prepare_tracks
    mov bx,ax
    xor si,si
    xor cx,cx
    dec ch
L0637:
    shl si,1
    mov word ptr es:[bx+si+seq_position],0dh
    mov word ptr es:[bx+si+seq_loop_position],3
    mov word ptr es:[bx+si+seq_delay],0
    mov word ptr es:[bx+si+seq_loop_delay],0
    mov word ptr es:[bx+si+seq_pitch],2000h
    shr si,1
    mov es:[bx+si+seq_channel],ch
    mov es:[bx+si+seq_status],cl
    mov es:[bx+si+seq_loop_status],cl
    mov es:[bx+si+seq_voices],ch
    mov es:[bx+si+seq_modulation],cl
    mov es:[bx+si+seq_program],ch
    mov es:[bx+si+seq_volume],ch
    mov es:[bx+si+seq_pan],ch
    mov es:[bx+si+seq_last_note],ch
    mov es:[bx+si+seq_flags],cl
    mov es:[bx+si+seq_priority],cl
    inc si
    cmp si,0fh
    jnz L0637
    mov es:[bx+si+seq_channel],ch
    mov es:[bx+si+seq_status],cl
    mov es:[bx+si+seq_loop_status],cl
    mov es:[bx+seq_sample],cl
    mov es:[bx+seq_loop_flag],cl
    mov byte ptr es:[bx+seq_reverb],7fh
    shl si,1
    mov word ptr es:[bx+si+seq_position],0dh
    mov word ptr es:[bx+si+seq_loop_position],3
    mov word ptr es:[bx+si+seq_delay],0
    mov word ptr es:[bx+seq_loop_ticks],0
    push ax
    push bp
    push ds
    xor si,si
    lds bp,es:[bx+seq_streams]
    lds bp,ds:[bp]
    cmp byte ptr ds:[bp+20h],0ffh
    jz L06F6
    cmp byte ptr es:[bx+seq_loop_flag+1],0
    jnz L06F6
    mov cl,ds:[bp+20h]
    mov es:[bx+seq_rank],cl
L06F6:
    mov cx,bp
L06F8:
    mov dx,ds:[bp]
    cmp dx,0
    jz L0737
    mov bp,cx
    add bp,dx
    mov dl,ds:[bp]
    cmp dl,0feh
    jnz L073A
    cmp byte ptr cs:[sample_support],0
    jnz L072F
    shl si,1
    mov word ptr es:[bx+si+seq_position],0
    mov word ptr es:[bx+si+seq_loop_position],0
    shr si,1
    mov byte ptr es:[bx+si+seq_channel],0feh
    jmp near ptr L080A
L072F:
    mov dx,si
    inc dx
    mov es:[bx+seq_sample],dl
L0737:
    jmp near ptr L081B
L073A:
    mov es:[bx+si+seq_channel],dl
    mov dh,dl
    or dh,0b0h
    mov es:[bx+si+seq_status],dh
    mov dl,ds:[bp+0ch]
    xor dh,dh
    cmp dl,0f8h
    jnz L0758
    mov dl,0f0h
    mov dh,80h
L0758:
    shl si,1
    mov es:[bx+si+seq_delay],dx
    shr si,1
    push si
    mov dl,es:[bx+si+seq_channel]
    and byte ptr es:[bx+si+seq_channel],0fh
    test dl,10h
    jz L078F
    shl si,1
    mov word ptr es:[bx+si+seq_position],3
    mov word ptr es:[bx+si+seq_delay],0
    xor dh,dh
    mov si,dx
    channel_number si
    or byte ptr es:[bx+si+seq_flags],2
    jmp short L0809
L078F:
    xor dh,dh
    mov si,dx
    channel_number si
    test dl,20h
    jz L07A2
    or byte ptr es:[bx+si+seq_flags],1
L07A2:
    test dl,40h
    jz L07AD
    mov byte ptr es:[bx+si+seq_priority],1
L07AD:
    cmp si,0fh
    jnz L07C5
    cmp byte ptr es:[bx+seq_reverb],7fh
    jnz L07F8
    mov al,ds:[bp+8]
    mov es:[bx+seq_reverb],al
    jmp short L0809
L07C5:
    cmp byte ptr es:[bx+si+seq_voices],0ffh
    jnz L07D6
    mov al,ds:[bp+1]
    mov es:[bx+si+seq_voices],al
L07D6:
    cmp byte ptr es:[bx+si+seq_program],0ffh
    jnz L07E7
    mov al,ds:[bp+4]
    mov es:[bx+si+seq_program],al
L07E7:
    cmp byte ptr es:[bx+si+seq_volume],0ffh
    jnz L07F8
    mov al,ds:[bp+8]
    mov es:[bx+si+seq_volume],al
L07F8:
    cmp byte ptr es:[bx+si+seq_pan],0ffh
    jnz L0809
    mov al,ds:[bp+0bh]
    mov es:[bx+si+seq_pan],al
L0809:
    pop si
L080A:
    inc si
    shl si,1
    mov bp,cx
    add bp,si
    shr si,1
    cmp si,10h
    jz L081B
    jmp near ptr L06F8
L081B:
    pop ds
    pop bp
    pop ax
    cmp byte ptr es:[bx+seq_kind],2
    jnz L0832
    mov di,0eh
L0829:
    or byte ptr es:[bx+di+seq_flags],1
    dec di
    jns L0829
L0832:
    mov ax,bx
    mov dl,es:[bx+seq_rank]
    push es
    xor di,di
L083C:
    cmp word ptr cs:[di+active_list+2],0
    jz L0880
    les bx,dword ptr cs:[di+active_list]
    cmp es:[bx+seq_rank],dl
    jna L085B
    add di,4
    cmp di,40h
    jnz L083C
    pop es
    jmp short L08C4
L085B:
    mov si,38h
L085E:
    mov bx,si
    add bx,4
    cmp bx,di
    jz L0880
    mov bx,word ptr cs:[si+active_list]
    mov word ptr cs:[si+active_list+4],bx
    mov bx,word ptr cs:[si+active_list+2]
    mov word ptr cs:[si+active_list+6],bx
    sub si,4
    jmp short L085E
L0880:
    pop es
    mov bx,ax
    mov ax,es
    mov word ptr cs:[di+active_list],bx
    mov word ptr cs:[di+active_list+2],ax
    cmp byte ptr cs:[seeking],0
    jnz L08C4
    xor cx,cx
    mov es:[bx+seq_cue],cx
    mov es:[bx+seq_ticks],cx
    mov es:[bx+seq_signal],cl
    mov es:[bx+seq_fade_end],cl
    mov es:[bx+seq_fade_step],cl
    mov es:[bx+seq_fade_clock],cl
    mov es:[bx+seq_fade_rate],cl
    mov es:[bx+seq_paused],cl
    call _assign_channels
L08C4:
    pop cx
    popf
    retf
_queue_sequence endp

; 3C60:08C7
_stop_sequence proc far
    pushf
    cli
    call _unlink_sequence
    call _assign_channels
    popf
    retf
_stop_sequence endp

; 3C60:08D1
_pause_sequence proc far
    pushf
    cli
    push ax
    push bx
    push si
    mov bx,es
    or bx,ax
    jnz L0916
    xor si,si
L08DE:
    les bx,dword ptr cs:[si+active_list]
    mov ax,es
    or ax,bx
    jnz L08F3
    cmp si,0
    jnz L0931
    mov si,4
    jmp short L08DE
L08F3:
    mov al,es:[bx+seq_paused]
    cmp cl,0
    jz L0901
    inc al
    jmp short L0907
L0901:
    cmp al,0
    jz L0907
    dec al
L0907:
    mov es:[bx+seq_paused],al
    add si,4
    cmp si,40h
    jnz L08DE
    jmp short L0931
L0916:
    mov bx,ax
    mov al,es:[bx+seq_paused]
    cmp cl,0
    jz L0926
    inc al
    jmp short L092C
L0926:
    cmp al,0
    jz L092C
    dec al
L092C:
    mov es:[bx+seq_paused],al
L0931:
    call _assign_channels
    pop si
    pop bx
    pop ax
    popf
    retf
_pause_sequence endp

; 3C60:0939
_fade_sequence proc far
    pushf
    cli
    push bx
    mov bx,ax
    cmp es:[bx+seq_level],dl
    jz L095A
    mov es:[bx+seq_fade_end],dl
    mov es:[bx+seq_fade_step],cl
    mov es:[bx+seq_fade_rate],ch
    mov byte ptr es:[bx+seq_fade_clock],0
L095A:
    pop bx
    popf
    retf
_fade_sequence endp

; 3C60:095D
_set_loop proc far
    push bx
    mov bx,ax
    mov es:[bx+seq_loop_flag],cl
    pop bx
    retf
_set_loop endp

; 3C60:0967
_mute_channels proc far
    push bx
    push dx
    push si
    inc byte ptr cs:[lock_count]
    mov bx,ax
    mov si,0eh
L0974:
    mov dl,es:[bx+si+seq_priority]
    cmp cx,0
    jnz L0988
    cmp dl,0fh
    jna L0990
    sub dl,10h
    jmp short L0990
L0988:
    cmp dl,0f0h
    jnc L0990
    add dl,10h
L0990:
    mov es:[bx+si+seq_priority],dl
    dec si
    jns L0974
    call _assign_channels
    dec byte ptr cs:[lock_count]
    pop si
    pop dx
    pop bx
    retf
_mute_channels endp

; 3C60:09A4
_set_sequence_volume proc far
    pushf
    cli
    push bx
    mov bx,ax
    call _sequence_index
    xor ch,ch
    call _update_volume
    pop bx
    popf
    retf
_set_sequence_volume endp

; 3C60:09B4
_set_priority proc far
    pushf
    cli
    push bx
    push cx
    push dx
    push si
    push di
    mov bx,ax
    cmp es:[bx+seq_rank],cl
    jnz L09C7
    jmp near ptr L0A6B
L09C7:
    mov es:[bx+seq_rank],cl
    call _sequence_index
    cmp si,0ffh
    jnz L09D8
    jmp near ptr L0A6B
L09D8:
    mov word ptr cs:[si+active_list],0
    mov word ptr cs:[si+active_list+2],0
    cmp si,3ch
    jz L0A15
L09EB:
    mov cx,word ptr cs:[si+active_list+4]
    mov word ptr cs:[si+active_list],cx
    mov cx,word ptr cs:[si+active_list+6]
    mov word ptr cs:[si+active_list+2],cx
    add si,4
    cmp si,3ch
    jnz L09EB
    mov word ptr cs:[si+active_list],0
    mov word ptr cs:[si+active_list+2],0
L0A15:
    mov dl,es:[bx+seq_rank]
    push es
    xor di,di
L0A1D:
    cmp word ptr cs:[di+active_list+2],0
    jz L0A5B
    les bx,dword ptr cs:[di+active_list]
    mov es:[bx+seq_rank],dl
    jna L0A36
    add di,4
    jmp short L0A1D
L0A36:
    mov si,38h
L0A39:
    mov bx,si
    add bx,4
    cmp bx,di
    jz L0A5B
    mov bx,word ptr cs:[si+active_list]
    mov word ptr cs:[si+active_list+4],bx
    mov bx,word ptr cs:[si+active_list+2]
    mov word ptr cs:[si+active_list+6],bx
    sub si,4
    jmp short L0A39
L0A5B:
    pop es
    mov word ptr cs:[di+active_list],ax
    mov cx,es
    mov word ptr cs:[di+active_list+2],cx
    call _assign_channels
L0A6B:
    pop di
    pop si
    pop dx
    pop cx
    pop bx
    popf
    retf
_set_priority endp

; 3C60:0A72
_sequence_signal proc far
    push bx
    mov bx,ax
    mov cl,es:[bx+seq_signal]
    pop bx
    retf
_sequence_signal endp

; 3C60:0A7C
_take_signal proc far
    push bx
    mov bx,ax
    xor cl,cl
    xchg es:[bx+seq_signal],cl
    pop bx
    retf
_take_signal endp

; 3C60:0A88
_sequence_cue proc far
    push bx
    mov bx,ax
    mov cx,es:[bx+seq_cue]
    pop bx
    retf
_sequence_cue endp

; 3C60:0A92
_sequence_time proc far
    push ax
    push bx
    mov bx,ax
    mov ax,es:[bx+seq_ticks]
    xor dx,dx
    mov cx,0e10h
    div cx
    push ax
    mov ax,dx
    mov cl,3ch
    div cl
    mov cl,ah
    shr cl,1
    mov ch,al
    pop dx
    pop bx
    pop ax
    retf
_sequence_time endp

; 3C60:0AB3
_send_note_off proc far
    push ax
    push bx
    push dx
    push si
    inc byte ptr cs:[lock_count]
    mov bx,ax
    call _sequence_index
    cmp si,0ffh
    jz L0AFB
    push si
    xor dh,dh
    mov si,dx
    mov byte ptr es:[bx+si+seq_last_note],0ffh
    mov ax,si
    pop si
    mov dx,si
    shl dl,1
    shl dl,1
    or dl,al
    xor si,si
    jmp short L0AE8
    nop
L0AE2:
    inc si
    cmp si,10h
    jz L0AFB
L0AE8:
    cmp byte ptr cs:[si+routing],dl
    jnz L0AE2
    mov ax,si
    send_music drv_note_off
L0AFB:
    dec byte ptr cs:[lock_count]
    pop dx
    pop bx
    pop ax
    pop si
    retf
_send_note_off endp

; 3C60:0B05
_send_note_on proc far
    push ax
    push bx
    push dx
    push si
    inc byte ptr cs:[lock_count]
    mov bx,ax
    call _sequence_index
    cmp si,0ffh
    jz L0B4C
    push si
    xor dh,dh
    mov si,dx
    mov es:[bx+si+seq_last_note],ch
    mov ax,si
    pop si
    mov dx,si
    shl dl,1
    shl dl,1
    or dl,al
    xor si,si
    jmp short L0B39
    nop
L0B33:
    inc si
    cmp si,10h
    jz L0B4C
L0B39:
    cmp byte ptr cs:[si+routing],dl
    jnz L0B33
    mov ax,si
    send_music drv_note_on
L0B4C:
    dec byte ptr cs:[lock_count]
    pop dx
    pop bx
    pop ax
    pop si
    retf
_send_note_on endp

; 3C60:0B56
_send_controller proc far
    pushf
    cli
    push ax
    push bx
    push cx
    push dx
    push si
    mov bx,ax
    call _sequence_index
    cmp si,0ffh
    jnz L0B6B
    jmp near ptr L0C2D
L0B6B:
    push si
    xor dh,dh
    mov si,dx
    cmp ch,7
    jnz L0B84
    mov es:[bx+si+seq_volume],cl
    mov dl,es:[bx+seq_level]
    call _scale_volume
    jmp short L0BF4
L0B84:
    cmp ch,0ah
    jnz L0B90
    mov es:[bx+si+seq_pan],cl
    jmp short L0BF4
L0B90:
    cmp ch,1
    jnz L0B9C
    mov es:[bx+si+seq_modulation],cl
    jmp short L0BF4
L0B9C:
    cmp ch,40h
    jnz L0BBC
    shl si,1
    mov ax,es:[bx+si+seq_pitch]
    and ah,7fh
    cmp cl,0
    jz L0BB3
    or ah,80h
L0BB3:
    mov es:[bx+si+seq_pitch],ax
    shr si,1
    jmp short L0BF4
L0BBC:
    cmp ch,4eh
    jnz L0BEA
    push dx
    mov dl,es:[bx+si+seq_priority]
    cmp cl,0
    jnz L0BD6
    cmp dl,0fh
    jna L0BE6
    sub dl,10h
    jmp short L0BDE
L0BD6:
    cmp dl,0f0h
    jnc L0BE6
    add dl,10h
L0BDE:
    mov es:[bx+si+seq_priority],dl
    call _assign_channels
L0BE6:
    pop dx
    pop si
    jmp short L0C2D
L0BEA:
    cmp ch,7fh
    jnz L0BF4
    mov es:[bx+si+seq_program],cl
L0BF4:
    mov ax,si
    pop si
    mov dx,si
    shl dl,1
    shl dl,1
    or dl,al
    xor si,si
L0C01:
    cmp byte ptr cs:[si+routing],dl
    jz L0C10
    inc si
    cmp si,10h
    jnz L0C01
    jmp short L0C2D
L0C10:
    mov ax,si
    cmp ch,7fh
    jnz L0C23
    send_music drv_program
    jmp short L0C2D
L0C23:
    send_music drv_controller
L0C2D:
    pop si
    pop dx
    pop cx
    pop bx
    pop ax
    popf
    retf
_send_controller endp

; 3C60:0C34
_send_program proc far
    push ax
    push bx
    push dx
    push si
    inc byte ptr cs:[lock_count]
    mov bx,ax
    call _sequence_index
    cmp si,0ffh
    jz L0C7B
    push si
    xor dh,dh
    mov si,dx
    mov es:[bx+si+seq_program],cl
    mov ax,si
    pop si
    mov dx,si
    shl dl,1
    shl dl,1
    or dl,al
    xor si,si
    jmp short L0C68
    nop
L0C62:
    inc si
    cmp si,10h
    jz L0C7B
L0C68:
    cmp byte ptr cs:[si+routing],dl
    jnz L0C62
    mov ax,si
    send_music drv_program
L0C7B:
    dec byte ptr cs:[lock_count]
    pop dx
    pop bx
    pop ax
    pop si
    retf
_send_program endp

; 3C60:0C85
_send_pitch proc far
    push ax
    push bx
    push cx
    push dx
    push si
    mov bx,ax
    call _sequence_index
    cmp si,0ffh
    jz L0CE5
    push si
    xor dh,dh
    mov si,dx
    shl si,1
    mov ax,cx
    cmp byte ptr es:[bx+si+seq_pitch+1],80h
    jc L0CA9
    or ah,80h
L0CA9:
    mov es:[bx+si+seq_pitch],ax
    shr si,1
    mov dx,si
    pop si
    shl si,1
    shl si,1
    or dx,si
    xor si,si
L0CBB:
    cmp byte ptr cs:[si+routing],dl
    jz L0CCA
    inc si
    cmp si,10h
    jnz L0CBB
    jmp short L0CE5
L0CCA:
    shl ch,1
    cmp cl,80h
    jc L0CD4
    or ch,1
L0CD4:
    and cl,7fh
    xchg ch,cl
    mov ax,si
    send_music drv_pitch
L0CE5:
    pop si
    pop dx
    pop cx
    pop bx
    pop ax
    retf
_send_pitch endp

; 3C60:0CEB
_unlink_sequence proc near
    push si
    push es
    push ax
    push bx
    push ds
    push bp
    xor si,si
    mov cx,es
L0CF5:
    cmp ax,word ptr cs:[si+active_list]
    jnz L0D03
    cmp cx,word ptr cs:[si+active_list+2]
    jz L0D0E
L0D03:
    add si,4
    cmp si,40h
    jnz L0CF5
    jmp near ptr L0D93
L0D0E:
    mov word ptr cs:[si+active_list],0
    mov word ptr cs:[si+active_list+2],0
    cmp si,3ch
    jz L0D4B
L0D21:
    mov cx,word ptr cs:[si+active_list+4]
    mov word ptr cs:[si+active_list],cx
    mov cx,word ptr cs:[si+active_list+6]
    mov word ptr cs:[si+active_list+2],cx
    add si,4
    cmp si,3ch
    jnz L0D21
    mov word ptr cs:[si+active_list],0
    mov word ptr cs:[si+active_list+2],0
L0D4B:
    mov bx,ax
    mov byte ptr es:[bx+seq_signal],0ffh
    mov byte ptr es:[bx+seq_kind],0
    cmp byte ptr es:[bx+seq_sample],0
    jz L0D93
    lds bp,es:[bx+seq_streams]
    lds bp,ds:[bp]
    mov al,es:[bx+seq_sample]
    cmp al,80h
    jc L0D93
    and ax,0fh
    dec ax
    shl ax,1
    push bp
    add bp,ax
    mov ax,ds:[bp]
    pop bp
    add bp,ax
    mov ax,bp
    xor ax,ax
    push ax
    mov ax,5
    push ax
    call_local _audio_interrupt
    add sp,4
L0D93:
    pop bp
    pop ds
    pop bx
    pop ax
    pop es
    pop si
    ret
_unlink_sequence endp

; Each 16-channel map is copied or initialized as eight unrolled words.
fill_map macro target,reg
    local pos
    pos = 0
    rept 8
        mov word ptr cs:[target+pos],reg
        pos = pos + 2
    endm
endm

copy_map macro target,source
    local pos
    pos = 0
    rept 8
        mov ax,word ptr cs:[source+pos]
        mov word ptr cs:[target+pos],ax
        pos = pos + 2
    endm
endm

; Reserve hardware channels in priority order. A routing byte packs the
; queue slot in its high nibble and the logical channel in its low nibble.
; 3C60:0D9A
_assign_channels proc near
    push ax
    push bx
    push cx
    push dx
    push di
    push si
    push bp
    push es
    inc byte ptr cs:[lock_count]
    mov byte ptr cs:[remap],0
    xor ax,ax
    mov bx,0ffffh
    fill_map routing,bx
    fill_map channel_limit,ax
    fill_map channel_flags,ax
    fill_map channel_mode,ax
    fill_map next_routing,bx
    mov word ptr cs:[sample_list],ax
    mov word ptr cs:[sample_list+2],ax
    les bx,dword ptr cs:[active_list]
    mov dx,es
    or dx,bx
    jnz L0EA3
    mov dx,0ffffh
    fill_map routing,dx
    jmp near ptr L1671
L0EA3:
    mov cl,es:[bx+seq_reverb]
    cmp cl,7fh
    jnz L0EB2
    mov cl,byte ptr cs:[reverb]
L0EB2:
    send_music drv_reverb
    xor bp,bp
    xor si,si
    mov al,byte ptr cs:[voice_count]
L0EC4:
    les bx,dword ptr cs:[si+active_list]
    mov dx,es
    or dx,bx
    jnz L0ED2
    jmp near ptr L13BC
L0ED2:
    les bx,dword ptr cs:[si+active_list]
    cmp byte ptr es:[bx+seq_paused],0
    jz L0EE2
    jmp near ptr L13AE
L0EE2:
    cmp byte ptr es:[bx+seq_sample],0
    jz L0F0F
    cmp word ptr cs:[sample_list],0
    jz L0EF5
    jmp near ptr L13AE
L0EF5:
    cmp word ptr cs:[sample_list+2],0
    jz L0F00
    jmp near ptr L13AE
L0F00:
    mov word ptr cs:[sample_list],bx
    mov bx,es
    mov word ptr cs:[sample_list+2],bx
    jmp near ptr L13AE
L0F0F:
    push ax
    copy_map saved_routing,next_routing
    copy_map saved_mode,channel_mode
    copy_map saved_limit,channel_limit
    copy_map saved_flags,channel_flags
    pop ax
    mov byte ptr cs:[free_channels],al
    xor di,di
L1017:
    mov cl,es:[bx+di+seq_channel]
    cmp cl,0ffh
    jnz L1024
    jmp near ptr L129C
L1024:
    cmp cl,0feh
    jnz L102C
    jmp near ptr L129C
L102C:
    cmp cl,0fh
    jnz L1034
    jmp near ptr L129C
L1034:
    push di
    mov di,cx
    and di,0ffh
    test byte ptr es:[bx+di+seq_flags],2
    jz L1047
    pop di
    jmp near ptr L129C
L1047:
    test byte ptr es:[bx+di+seq_priority],0ffh
    pop di
    jz L1053
    jmp near ptr L129C
L1053:
    mov dx,si
    shl dl,1
    shl dl,1
    or dl,cl
    push di
    mov di,cx
    and di,0ffh
    mov ah,es:[bx+di+seq_voices]
    and ah,0fh
    mov ch,es:[bx+di+seq_voices]
    pop di
    shr ch,1
    shr ch,1
    shr ch,1
    shr ch,1
    jz L1085
    push dx
    mov dx,10h
    sub dl,ch
    add dx,bp
    mov ch,dl
    pop dx
L1085:
    push di
    mov di,cx
    and di,0ffh
    test byte ptr es:[bx+di+seq_flags],1
    jz L10A2
    cmp byte ptr cs:[di+next_routing],0ffh
    jnz L10A2
    pop di
    mov dh,cl
    jmp near ptr L1132
L10A2:
    pop di
    mov dh,0ffh
    push bx
    xor bx,bx
L10A8:
    cmp byte ptr cs:[bx+next_routing],0ffh
    jz L10BB
    cmp byte ptr cs:[bx+next_routing],dl
    jnz L10CB
    pop bx
    jmp near ptr L129C
L10BB:
    cmp bl,byte ptr cs:[first_channel]
    jc L10CB
    cmp bl,byte ptr cs:[last_channel]
    ja L10CB
    mov dh,bl
L10CB:
    inc bl
    cmp bl,10h
    jnz L10A8
    pop bx
    cmp dh,0ffh
    jnz L1132
    cmp ch,0
    jz L10E0
    jmp near ptr L13AE
L10E0:
    push di
    push cx
    push ax
    mov dh,0ffh
    xor ax,ax
    xor di,di
L10E9:
    cmp al,byte ptr cs:[di+channel_mode]
    jnc L10F9
    mov al,byte ptr cs:[di+channel_mode]
    mov cx,di
    mov dh,cl
L10F9:
    inc di
    cmp di,10h
    jnz L10E9
    pop ax
    cmp dh,0ffh
    jz L1128
    xor cx,cx
    mov cl,dh
    mov di,cx
    add al,byte ptr cs:[di+channel_limit]
    mov byte ptr cs:[di+next_routing],0ffh
    mov byte ptr cs:[di+channel_limit],0
    mov byte ptr cs:[di+channel_mode],0
    mov byte ptr cs:[di+channel_flags],0
L1128:
    pop cx
    pop di
    cmp dh,0ffh
    jnz L1132
    jmp near ptr L12A8
L1132:
    cmp ah,al
    jna L1194
    cmp ch,0
    jz L113E
    jmp near ptr L129C
L113E:
    push di
    push cx
    push ax
    mov dh,0ffh
    xor ax,ax
    xor di,di
L1147:
    cmp al,byte ptr cs:[di+channel_mode]
    jnc L1157
    mov al,byte ptr cs:[di+channel_mode]
    mov cx,di
    mov dh,cl
L1157:
    inc di
    cmp di,10h
    jnz L1147
    pop ax
    cmp dh,0ffh
    jz L1186
    xor cx,cx
    mov cl,dh
    mov di,cx
    add al,byte ptr cs:[di+channel_limit]
    mov byte ptr cs:[di+next_routing],0ffh
    mov byte ptr cs:[di+channel_limit],0
    mov byte ptr cs:[di+channel_mode],0
    mov byte ptr cs:[di+channel_flags],0
L1186:
    pop cx
    pop di
    cmp dh,0ffh
    jnz L1190
    jmp near ptr L12A8
L1190:
    cmp ah,al
    ja L113E
L1194:
    push di
    xchg dl,dh
    mov di,dx
    xchg dl,dh
    and di,0ffh
    mov byte ptr cs:[di+next_routing],dl
    mov byte ptr cs:[di+channel_limit],ah
    sub al,ah
    mov byte ptr cs:[di+channel_mode],ch
    push di
    mov di,cx
    and di,0ffh
    test byte ptr es:[bx+di+seq_flags],1
    pop di
    jnz L11CA
    mov byte ptr cs:[di+channel_flags],0
    pop di
    jmp near ptr L129C
L11CA:
    mov byte ptr cs:[di+channel_flags],1
    cmp dh,cl
    jnz L11D8
    pop di
    jmp near ptr L129C
L11D8:
    push si
    mov si,cx
    and si,0ffh
    cmp byte ptr cs:[si+channel_flags],0
    jnz L123D
    push ax
    mov al,byte ptr cs:[di+next_routing]
    mov ah,byte ptr cs:[si+next_routing]
    mov byte ptr cs:[di+next_routing],ah
    mov byte ptr cs:[si+next_routing],al
    mov al,byte ptr cs:[di+channel_mode]
    mov ah,byte ptr cs:[si+channel_mode]
    mov byte ptr cs:[di+channel_mode],ah
    mov byte ptr cs:[si+channel_mode],al
    mov al,byte ptr cs:[di+channel_limit]
    mov ah,byte ptr cs:[si+channel_limit]
    mov byte ptr cs:[di+channel_limit],ah
    mov byte ptr cs:[si+channel_limit],al
    mov al,byte ptr cs:[di+channel_flags]
    mov ah,byte ptr cs:[si+channel_flags]
    mov byte ptr cs:[di+channel_flags],ah
    mov byte ptr cs:[si+channel_flags],al
    pop ax
    pop si
    pop di
    jmp short L129C
L123D:
    cmp ch,0
    jz L1260
    mov byte ptr cs:[di+next_routing],0ffh
    mov byte ptr cs:[di+channel_mode],0
    mov byte ptr cs:[di+channel_limit],0
    mov byte ptr cs:[di+channel_flags],0
    add al,ah
    pop si
    pop di
    jmp short L129C
L1260:
    cmp byte ptr cs:[si+channel_mode],0
    jnz L126C
    pop si
    pop di
    jmp short L12A8
L126C:
    add al,byte ptr cs:[si+channel_limit]
    mov byte ptr cs:[di+next_routing],0ffh
    mov byte ptr cs:[di+channel_limit],0
    mov byte ptr cs:[di+channel_mode],0
    mov byte ptr cs:[di+channel_flags],0
    mov byte ptr cs:[si+next_routing],dl
    mov byte ptr cs:[si+channel_mode],ch
    mov byte ptr cs:[si+channel_limit],ah
    sub al,ah
    pop si
    pop di
L129C:
    inc di
    cmp di,10h
    jnz L12A5
    jmp near ptr L13AE
L12A5:
    jmp near ptr L1017
L12A8:
    push ax
    copy_map next_routing,saved_routing
    copy_map channel_mode,saved_mode
    copy_map channel_limit,saved_limit
    copy_map channel_flags,saved_flags
    pop ax
    mov al,byte ptr cs:[free_channels]
L13AE:
    add bp,10h
    add si,4
    cmp si,40h
    jz L13BC
    jmp near ptr L0EC4
L13BC:
    xor si,si
L13BE:
    cmp byte ptr cs:[si+next_routing],0ffh
    jnz L13C9
    jmp near ptr L1551
L13C9:
    cmp byte ptr cs:[si+channel_flags],0
    jnz L13D4
    jmp near ptr L14E2
L13D4:
    xor ax,ax
    mov al,byte ptr cs:[si+next_routing]
    mov byte ptr cs:[si+next_routing],0ffh
    mov byte ptr cs:[si+routing],al
    mov di,ax
    and di,0f0h
    shr di,1
    shr di,1
    les bx,dword ptr cs:[di+active_list]
    and al,0fh
    cmp byte ptr cs:[si+voice_limit],al
    jnz L1417
    mov di,si
    shl di,1
    shl di,1
    cmp word ptr cs:[di+previous_owner],bx
    jnz L1417
    mov cx,es
    cmp word ptr cs:[di+previous_owner+2],cx
    jnz L1417
    jmp near ptr L1551
L1417:
    push ax
    push dx
    push si
    xor ah,ah
    xchg ax,si
    mov cx,7b00h
    send_music drv_controller
    mov cl,es:[bx+si+seq_voices]
    and cl,0fh
    mov ch,4bh
    send_music drv_controller
    mov cl,es:[bx+si+seq_program]
    send_music drv_program
    push si
    mov si,ax
    mov byte ptr cs:[si+pending_volume],0ffh
    pop si
    mov cl,es:[bx+si+seq_volume]
    mov dl,es:[bx+seq_level]
    call _scale_volume
    mov ch,7
    send_music drv_controller
    mov ch,0ah
    mov cl,es:[bx+si+seq_pan]
    send_music drv_controller
    mov ch,1
    mov cl,es:[bx+si+seq_modulation]
    send_music drv_controller
    shl si,1
    mov cx,4000h
    cmp byte ptr es:[bx+si+seq_pitch+1],80h
    jc L14A1
    mov cl,7fh
L14A1:
    send_music drv_controller
    mov cx,es:[bx+si+seq_pitch]
    shr si,1
    xchg cl,ch
    shl cl,1
    cmp ch,80h
    jc L14BE
    or cl,1
L14BE:
    and cx,7f7fh
    send_music drv_pitch
    mov cl,es:[bx+si+seq_last_note]
    mov ch,4eh
    send_music drv_controller
    pop si
    pop dx
    pop ax
    jmp short L1551
L14E2:
    mov al,byte ptr cs:[si+next_routing]
    mov bl,al
    and ax,0fh
    and bx,0f0h
    shr bl,1
    shr bl,1
    les bx,dword ptr cs:[bx+active_list]
    mov cl,byte ptr cs:[first_channel]
    xor ch,ch
    mov di,cx
    shl di,1
    shl di,1
L1506:
    cmp word ptr cs:[di+previous_owner],bx
    jnz L1525
    mov cx,es
    cmp word ptr cs:[di+previous_owner+2],cx
    jnz L1525
    shr di,1
    shr di,1
    cmp byte ptr cs:[di+voice_limit],al
    jz L1539
    shl di,1
    shl di,1
L1525:
    add di,4
    mov cx,di
    shr cl,1
    shr cl,1
    dec cl
    cmp byte ptr cs:[last_channel],cl
    jnz L1506
    jmp short L1551
L1539:
    cmp byte ptr cs:[di+channel_flags],0
    jnz L1551
    mov cl,byte ptr cs:[si+next_routing]
    mov byte ptr cs:[di+routing],cl
    mov byte ptr cs:[si+next_routing],0ffh
L1551:
    inc si
    cmp si,10h
    jz L155A
    jmp near ptr L13BE
L155A:
    mov al,byte ptr cs:[last_channel]
    inc al
    xor ah,ah
    mov di,ax
    xor al,al
    xor si,si
L1568:
    cmp byte ptr cs:[si+next_routing],0ffh
    jnz L1573
    jmp near ptr L1668
L1573:
    dec di
    cmp di,9
    jz L1573
    cmp byte ptr cs:[di+routing],0ffh
    jnz L1573
    mov al,byte ptr cs:[si+next_routing]
    mov byte ptr cs:[di+routing],al
    mov bl,al
    and al,0fh
    and bx,0f0h
    shr bx,byte ptr 2
    les bx,dword ptr cs:[bx+active_list]
    push si
    mov si,di
    push ax
    push dx
    push si
    xor ah,ah
    xchg ax,si
    mov cx,7b00h
    send_music drv_controller
    mov cl,es:[bx+si+seq_voices]
    and cl,0fh
    mov ch,4bh
    send_music drv_controller
    mov cl,es:[bx+si+seq_program]
    send_music drv_program
    push si
    mov si,ax
    mov byte ptr cs:[si+pending_volume],0ffh
    pop si
    mov cl,es:[bx+si+seq_volume]
    mov dl,es:[bx+seq_level]
    call _scale_volume
    mov ch,7
    send_music drv_controller
    mov ch,0ah
    mov cl,es:[bx+si+seq_pan]
    send_music drv_controller
    mov ch,1
    mov cl,es:[bx+si+seq_modulation]
    send_music drv_controller
    shl si,1
    mov cx,4000h
    cmp byte ptr es:[bx+si+seq_pitch+1],80h
    jc L1628
    mov cl,7fh
L1628:
    send_music drv_controller
    mov cx,es:[bx+si+seq_pitch]
    shr si,1
    xchg cl,ch
    shl cl,1
    cmp ch,80h
    jc L1645
    or cl,1
L1645:
    and cx,7f7fh
    send_music drv_pitch
    mov cl,es:[bx+si+seq_last_note]
    mov ch,4eh
    send_music drv_controller
    pop si
    pop dx
    pop ax
    pop si
L1668:
    inc si
    cmp si,10h
    jz L1671
    jmp near ptr L1568
L1671:
    mov si,0fh
L1674:
    cmp byte ptr cs:[si+voice_limit],0fh
    jz L16AD
    cmp byte ptr cs:[si+routing],0ffh
    jnz L16AD
    mov ax,si
    mov cx,4000h
    send_music drv_controller
    mov cx,7b00h
    send_music drv_controller
    mov cx,4b00h
    send_music drv_controller
L16AD:
    dec si
    jns L1674
    mov ax,word ptr cs:[routing]
    and ax,0f0fh
    mov word ptr cs:[voice_limit],ax
    mov ax,word ptr cs:[routing+2]
    and ax,0f0fh
    mov word ptr cs:[voice_limit+2],ax
    mov ax,word ptr cs:[routing+4]
    and ax,0f0fh
    mov word ptr cs:[voice_limit+4],ax
    mov ax,word ptr cs:[routing+6]
    and ax,0f0fh
    mov word ptr cs:[voice_limit+6],ax
    mov ax,word ptr cs:[routing+8]
    and ax,0f0fh
    mov word ptr cs:[voice_limit+8],ax
    mov ax,word ptr cs:[routing+0ah]
    and ax,0f0fh
    mov word ptr cs:[voice_limit+0ah],ax
    mov ax,word ptr cs:[routing+0ch]
    and ax,0f0fh
    mov word ptr cs:[voice_limit+0ch],ax
    mov ax,word ptr cs:[routing+0eh]
    and ax,0f0fh
    mov word ptr cs:[voice_limit+0eh],ax
    xor si,si
    xor di,di
L170C:
    mov bl,byte ptr cs:[si+routing]
    cmp bl,0ffh
    jnz L1726
    mov word ptr cs:[di+previous_owner],0
    mov word ptr cs:[di+previous_owner+2],0
    jmp short L1742
L1726:
    and bx,0f0h
    shr bx,1
    shr bx,1
    mov ax,word ptr cs:[bx+active_list]
    mov word ptr cs:[di+previous_owner],ax
    mov ax,word ptr cs:[bx+active_list+2]
    mov word ptr cs:[di+previous_owner+2],ax
L1742:
    add di,4
    inc si
    cmp si,10h
    jnz L170C
    dec byte ptr cs:[lock_count]
    pop es
    pop bp
    pop si
    pop di
    pop dx
    pop cx
    pop bx
    pop ax
    ret
_assign_channels endp

; 3C60:1759
_advance_fade proc near
    push bx
    push cx
    cmp byte ptr es:[bx+seq_fade_clock],0
    jz L176B
    dec byte ptr es:[bx+seq_fade_clock]
    jmp near ptr L1816
L176B:
    mov cl,es:[bx+seq_fade_step]
    mov es:[bx+seq_fade_clock],cl
    mov cl,es:[bx+seq_fade_end]
    and cl,7fh
    cmp cl,es:[bx+seq_level]
    jz L17F2
    ja L17BC
    mov cl,es:[bx+seq_level]
    mov ch,es:[bx+seq_fade_end]
    and ch,7fh
    sub cl,ch
    cmp cl,es:[bx+seq_fade_rate]
    ja L17AB
    mov cl,es:[bx+seq_fade_end]
    and cl,7fh
    mov ch,1
    call _update_volume
    jmp short L17F2
L17AB:
    mov cl,es:[bx+seq_level]
    sub cl,es:[bx+seq_fade_rate]
    mov ch,1
    call _update_volume
    jmp short L1816
L17BC:
    mov cl,es:[bx+seq_fade_end]
    and cl,7fh
    mov ch,es:[bx+seq_level]
    sub cl,ch
    cmp cl,es:[bx+seq_fade_rate]
    ja L17E1
    mov cl,es:[bx+seq_fade_end]
    and cl,7fh
    mov ch,1
    call _update_volume
    jmp short L17F2
L17E1:
    mov cl,es:[bx+seq_level]
    add cl,es:[bx+seq_fade_rate]
    mov ch,1
    call _update_volume
    jmp short L1816
L17F2:
    mov byte ptr es:[bx+seq_signal],0feh
    mov byte ptr es:[bx+seq_fade_rate],0
    mov cl,es:[bx+seq_fade_end]
    and cl,80h
    cmp cl,0
    jz L1816
    mov ax,bx
    call _unlink_sequence
    mov byte ptr cs:[remap],1
L1816:
    pop cx
    pop bx
    ret
_advance_fade endp

; 3C60:1819
_update_volume proc near
    push ax
    push bx
    push cx
    push dx
    push si
    push di
    mov byte ptr cs:[volume_mode],ch
    cmp cl,es:[bx+seq_level]
    jnz L182E
    jmp near ptr L18EF
L182E:
    mov es:[bx+seq_level],cl
    cmp si,0ffh
    jnz L183C
    jmp near ptr L18EF
L183C:
    mov dx,si
    shl dl,1
    shl dl,1
    xor si,si
L1844:
    mov cl,byte ptr cs:[si+routing]
    cmp cl,0ffh
    jz L1891
    mov ch,cl
    and cl,0f0h
    cmp cl,dl
    jnz L1891
    mov cl,ch
    channel_number cx
    mov di,cx
    mov cl,es:[bx+di+seq_volume]
    push dx
    mov dl,es:[bx+seq_level]
    call _scale_volume
    cmp byte ptr cs:[volume_mode],0
    jz L187C
    mov byte ptr cs:[si+pending_volume],cl
    jmp short L1890
L187C:
    mov ch,7
    mov ax,si
    mov byte ptr cs:[si+pending_volume],0ffh
    send_music drv_controller
L1890:
    pop dx
L1891:
    inc si
    cmp si,10h
    jnz L1844
    xor ch,ch
    xor si,si
L189B:
    mov cl,es:[bx+si+seq_channel]
    cmp cl,0ffh
    jz L18EF
    mov di,cx
    test byte ptr es:[bx+di+seq_flags],2
    jz L18E9
    cmp byte ptr cs:[di+routing],0ffh
    jnz L18E9
    mov al,cl
    mov cl,es:[bx+di+seq_volume]
    mov dl,es:[bx+seq_level]
    call _scale_volume
    cmp byte ptr cs:[volume_mode],0
    jz L18D5
    mov byte ptr cs:[di+pending_volume],cl
    jmp short L18E9
L18D5:
    mov ch,7
    mov ax,di
    mov byte ptr cs:[di+pending_volume],0ffh
    send_music drv_controller
L18E9:
    inc si
    cmp si,10h
    jnz L189B
L18EF:
    pop di
    pop si
    pop dx
    pop cx
    pop bx
    pop ax
    ret
_update_volume endp

; 3C60:18F6
_flush_volumes proc near
    xor bl,bl
    mov al,byte ptr cs:[volume_cursor]
    xor ah,ah
    mov si,ax
L1900:
    mov cl,byte ptr cs:[si+pending_volume]
    cmp cl,0ffh
    jz L1925
    mov byte ptr cs:[si+pending_volume],0ffh
    mov ch,7
    mov ax,si
    send_music drv_controller
    inc bl
    cmp bl,2
    jz L1937
L1925:
    inc si
    cmp si,10h
    jnz L192D
    xor si,si
L192D:
    mov al,byte ptr cs:[volume_cursor]
    xor ah,ah
    cmp si,ax
    jnz L1900
L1937:
    mov ax,si
    mov byte ptr cs:[volume_cursor],al
    ret
_flush_volumes endp

; Timer callback. Retiring a voice compacts the active list, so process
; its replacement at the same slot before advancing.
; 3C60:193E
_music_tick proc far
    cmp byte ptr cs:[lock_count],0
    jz tick_unlocked
    retf
tick_unlocked:
    pushf
    cli
    push si
    push di
    push es
    push ds
    push bp
    cmp byte ptr cs:[remap],0
    jz tick_begin
    call _assign_channels
tick_begin:
    xor si,si
    xor di,di
tick_slot:
    les bx,dword ptr cs:[si+active_list]
    mov ax,es
    or ax,bx
    jz tick_flush
    cmp byte ptr es:[bx+seq_paused],0
    jnz tick_next
    cmp byte ptr es:[bx+seq_fade_rate],0
    jz tick_voice
    call _advance_fade
    cmp byte ptr es:[bx+seq_signal],0ffh
    jnz tick_voice
    sub si,4
    jmp short tick_next
tick_voice:
    cmp byte ptr es:[bx+seq_sample],0
    jz tick_tracks
    call _check_sample
    jmp short tick_signal
tick_tracks:
    call _advance_sequence
tick_signal:
    cmp byte ptr es:[bx+seq_signal],0ffh
    jz tick_count
tick_next:
    add si,4
tick_count:
    add di,4
    cmp si,40h
    jnz tick_slot
tick_flush:
    call _update_sample
    call _flush_volumes
    send_music drv_tick
    pop bp
    pop ds
    pop es
    pop di
    pop si
    popf
    retf
_music_tick endp

; 3C60:19C2
_check_sample proc near
    push cx
    push si
    push ax
    mov cx,es
    xor si,si
L19C9:
    cmp word ptr cs:[si+sample_list],bx
    jnz L19D7
    cmp word ptr cs:[si+sample_list+2],cx
    jz L19EA
L19D7:
    add si,4
    cmp si,40h
    jnz L19C9
    mov ax,bx
    call _unlink_sequence
    mov byte ptr cs:[remap],1
L19EA:
    pop ax
    pop si
    pop cx
    ret
_check_sample endp

; 3C60:19EE
_update_sample proc near
    push ds
    xor si,si
L19F1:
    les bx,dword ptr cs:[si+sample_list]
    mov cx,es
    cmp cx,0
    jnz L1A05
    cmp bx,0
    jnz L1A05
    jmp near ptr L1ABC
L1A05:
    inc word ptr es:[bx+seq_ticks]
    lds bp,es:[bx+seq_streams]
    lds bp,ds:[bp]
    mov cl,es:[bx+seq_sample]
    and cl,0fh
    dec cl
    shl cl,1
    xor ch,ch
    push bp
    add bp,cx
    mov cx,ds:[bp]
    pop bp
    add bp,cx
    mov ax,bp
    cmp byte ptr es:[bx+seq_sample],10h
    ja L1A76
    or byte ptr es:[bx+seq_sample],80h
    mov cx,bx
    push bx
    mov bx,ax
    inc bx
    cmp byte ptr [bx],0feh
    jnz L1A46
    inc bx
L1A46:
    inc bx
    mov ax,[bx+2]
    push ax
    push ds
    mov ax,bx
    add ax,8
    push ax
    mov ax,[bx]
    push ax
    push bx
    mov bx,cx
    mov cl,es:[bx+seq_level]
    mov ch,es:[bx+seq_repeat_flag]
    pop bx
    push cx
    mov ax,sp
    push ax
    mov ax,3
    push ax
    call_local _audio_interrupt
    add sp,0eh
    pop bx
    jmp short L1AB1
L1A76:
    mov ch,es:[bx+seq_repeat_flag]
    mov cl,es:[bx+seq_level]
    push cx
    mov ax,sp
    push ax
    mov ax,4
    push ax
    call_local _audio_interrupt
    add sp,6
    cmp ah,0
    jz L1A9C
    mov word ptr es:[bx+seq_ticks],0
L1A9C:
    cmp al,0
    jz L1AB1
    mov byte ptr es:[bx+seq_sample],0
    mov ax,bx
    call _unlink_sequence
    mov byte ptr cs:[remap],1
L1AB1:
    add si,4
    cmp si,40h
    jz L1ABC
    jmp near ptr L19F1
L1ABC:
    pop ds
    ret
_update_sample endp

; Consume due events and running status. Channel 15 carries cues. FC
; ends a track and F8 extends the delay by 240 ticks.
; 3C60:1ABE
_advance_sequence proc near
    push si
    push di
    push bp
    push ax
    push bx
    push cx
    push dx
    push ds
    shl di,1
    shl di,1
    mov cx,di
    mov byte ptr cs:[running_mask],cl
    inc word ptr es:[bx+seq_ticks]
    lds bp,es:[bx+seq_streams]
    lds bp,ds:[bp]
    mov word ptr cs:[track_base],bp
    xor si,si
L1AE5:
    mov al,es:[bx+si+seq_channel]
    cmp al,0ffh
    jnz L1AF1
    jmp near ptr L1C8F
L1AF1:
    cmp al,0feh
    jnz L1AF8
    jmp near ptr track_done
L1AF8:
    mov byte ptr cs:[event_channel],0ffh
    mov byte ptr cs:[event_flags],0
    push si
    mov si,ax
    and si,0ffh
    test byte ptr es:[bx+si+seq_flags],2
    pop si
    jz L1B20
    mov byte ptr cs:[event_channel],al
    mov byte ptr cs:[event_flags],1
    jmp short L1B41
L1B20:
    and al,0fh
    mov cl,al
    or cl,byte ptr cs:[running_mask]
    xor di,di
L1B2B:
    cmp byte ptr cs:[di+routing],cl
    jz L1B3A
    inc di
    cmp di,10h
    jnz L1B2B
    jmp short L1B41
L1B3A:
    mov dx,di
    mov byte ptr cs:[event_channel],dl
L1B41:
    mov bp,word ptr cs:[track_base]
    shl si,1
    mov dx,ds:[bp+si]
    add bp,dx
    add bp,es:[bx+si+seq_position]
    cmp word ptr es:[bx+si+seq_position],0
    jnz L1B5D
    shr si,1
    jmp near ptr track_done
L1B5D:
    shr si,1
    shl si,1
    cmp word ptr es:[bx+si+seq_delay],0
    jz L1B99
    dec word ptr es:[bx+si+seq_delay]
    cmp word ptr es:[bx+si+seq_delay],8000h
    jnz L1B94
    xor dh,dh
    shr si,1
    mov dl,ds:[bp]
    inc bp
    shl si,1
    inc word ptr es:[bx+si+seq_position]
    shr si,1
    shl si,1
    cmp dl,0f8h
    jnz L1B90
    mov dl,0f0h
    mov dh,80h
L1B90:
    mov es:[bx+si+seq_delay],dx
L1B94:
    shr si,1
    jmp near ptr track_done
L1B99:
    shr si,1
L1B9B:
    mov dl,ds:[bp]
    inc bp
    shl si,1
    inc word ptr es:[bx+si+seq_position]
    shr si,1
    cmp dl,80h
    jc L1BB4
    mov es:[bx+si+seq_status],dl
    jmp short L1BC2
L1BB4:
    mov dl,es:[bx+si+seq_status]
    dec bp
    shl si,1
    dec word ptr es:[bx+si+seq_position]
    shr si,1
L1BC2:
    mov al,dl
    mov ah,al
    and ah,0f0h
    and al,0fh
    cmp dl,0fch
    jnz check_cue
    shl si,1
    mov word ptr es:[bx+si+seq_position],0
    shr si,1
    jmp near ptr track_done
check_cue:
    cmp al,0fh
    jnz midi_event
    call _cue_event
    shl si,1
    mov dx,es:[bx+si+seq_position]
    shr si,1
    cmp dx,0
    jnz read_delay
    jmp near ptr track_done
midi_event:
    mov al,byte ptr cs:[event_channel]
    cmp ah,80h
    jnz midi_note_on
    call _note_off
    jmp short read_delay
midi_note_on:
    cmp ah,90h
    jnz midi_poly
    call _note_on
    jmp short read_delay
midi_poly:
    cmp ah,0a0h
    jnz midi_control
    call _poly_pressure
    jmp short read_delay
midi_control:
    cmp ah,0b0h
    jnz midi_program
    call _control_change
    jmp short read_delay
midi_program:
    cmp ah,0c0h
    jnz midi_pressure
    call _program_change
    jmp short read_delay
midi_pressure:
    cmp ah,0d0h
    jnz midi_pitch
    call _channel_pressure
    jmp short read_delay
midi_pitch:
    cmp ah,0e0h
    jnz midi_system
    call _pitch_bend
    jmp short read_delay
midi_system:
    cmp ah,0f0h
    jnz unknown_event
    call _system_message
    jmp short read_delay
unknown_event:
    shl si,1
    mov word ptr es:[bx+si+seq_position],0
    shr si,1
    jmp short track_done
read_delay:
    mov dl,ds:[bp]
    inc bp
    shl si,1
    inc word ptr es:[bx+si+seq_position]
    shr si,1
    cmp dl,0
    jnz L1C69
    jmp near ptr L1B9B
L1C69:
    shl si,1
    cmp dl,0f8h
    jnz L1C7C
    mov dl,0efh
    mov dh,80h
    mov es:[bx+si+seq_delay],dx
    shr si,1
    jmp short track_done
L1C7C:
    xor dh,dh
    dec dl
    mov es:[bx+si+seq_delay],dx
    shr si,1
track_done:
    inc si
    cmp si,10h
    jz L1C8F
    jmp near ptr L1AE5
L1C8F:
    xor si,si
L1C91:
    cmp byte ptr es:[bx+si+seq_channel],0ffh
    jz L1CAA
    shl si,1
    cmp word ptr es:[bx+si+seq_position],0
    jnz L1CF9
    shr si,1
    inc si
    cmp si,10h
    jnz L1C91
L1CAA:
    cmp byte ptr es:[bx+seq_loop_flag],0
    jnz L1CC7
    cmp byte ptr es:[bx+seq_repeat_flag],0
    jnz L1CC7
    mov ax,bx
    call _unlink_sequence
    mov byte ptr cs:[remap],1
    jmp short L1CF9
L1CC7:
    mov dx,es:[bx+seq_loop_ticks]
    mov es:[bx+seq_ticks],dx
    xor si,si
L1CD3:
    mov dx,es:[bx+si+seq_loop_position]
    mov es:[bx+si+seq_position],dx
    mov dx,es:[bx+si+seq_loop_delay]
    mov es:[bx+si+seq_delay],dx
    shr si,1
    mov dl,es:[bx+si+seq_loop_status]
    mov es:[bx+si+seq_status],dl
    shl si,1
    add si,2
    cmp si,20h
    jnz L1CD3
L1CF9:
    pop ds
    pop dx
    pop cx
    pop bx
    pop ax
    pop bp
    pop di
    pop si
    ret
_advance_sequence endp

; 3C60:1D02
_note_off proc near
    push si
    mov ch,ds:[bp]
    inc bp
    shl si,1
    inc word ptr es:[bx+si+seq_position]
    shr si,1
    mov cl,ds:[bp]
    inc bp
    shl si,1
    inc word ptr es:[bx+si+seq_position]
    shr si,1
    push ax
    mov al,es:[bx+si+seq_channel]
    mov si,ax
    channel_number si
    pop ax
    cmp es:[bx+si+seq_last_note],ch
    jnz L1D37
    mov byte ptr es:[bx+si+seq_last_note],0ffh
L1D37:
    cmp al,0ffh
    jz L1D4F
    cmp byte ptr cs:[seeking],0
    jnz L1D4F
    and al,0fh
    send_music drv_note_off
L1D4F:
    pop si
    ret
_note_off endp

; 3C60:1D51
_note_on proc near
    push si
    mov ch,ds:[bp]
    inc bp
    shl si,1
    inc word ptr es:[bx+si+seq_position]
    shr si,1
    mov cl,ds:[bp]
    inc bp
    shl si,1
    inc word ptr es:[bx+si+seq_position]
    shr si,1
    push ax
    mov al,es:[bx+si+seq_channel]
    mov si,ax
    channel_number si
    pop ax
    cmp cl,0
    jz L1D9D
    mov es:[bx+si+seq_last_note],ch
    cmp al,0ffh
    jz L1DC2
    cmp byte ptr cs:[seeking],0
    jnz L1DC2
    and al,0fh
    send_music drv_note_on
    jmp short L1DC2
L1D9D:
    cmp es:[bx+si+seq_last_note],ch
    jnz L1DAA
    mov byte ptr es:[bx+si+seq_last_note],0ffh
L1DAA:
    cmp al,0ffh
    jz L1DC2
    cmp byte ptr cs:[seeking],0
    jnz L1DC2
    and al,0fh
    send_music drv_note_off
L1DC2:
    pop si
    ret
_note_on endp

; 3C60:1DC4
_poly_pressure proc near
    mov ch,ds:[bp]
    inc bp
    shl si,1
    inc word ptr es:[bx+si+seq_position]
    shr si,1
    mov cl,ds:[bp]
    inc bp
    shl si,1
    inc word ptr es:[bx+si+seq_position]
    shr si,1
    cmp al,0ffh
    jz L1DF4
    cmp byte ptr cs:[seeking],0
    jnz L1DF4
    send_music drv_poly_pressure
L1DF4:
    ret
_poly_pressure endp

; 3C60:1DF5
_control_change proc near
    push si
    mov ch,ds:[bp]
    inc bp
    shl si,1
    inc word ptr es:[bx+si+seq_position]
    shr si,1
    mov cl,ds:[bp]
    inc bp
    shl si,1
    inc word ptr es:[bx+si+seq_position]
    shr si,1
    test byte ptr cs:[event_flags],0ffh
    jz L1E2B
    push si
    mov si,ax
    channel_number si
    cmp byte ptr cs:[si+routing],0ffh
    pop si
    jz L1E2B
    jmp near ptr L1EF4
L1E2B:
    push ax
    mov al,es:[bx+si+seq_channel]
    mov si,ax
    channel_number si
    pop ax
    cmp ch,7
    jnz L1E61
    mov es:[bx+si+seq_volume],cl
    mov dl,es:[bx+seq_level]
    call _scale_volume
    cmp al,20h
    jc L1E51
    jmp near ptr L1EF4
L1E51:
    push si
    mov si,ax
    and si,0ffh
    mov byte ptr cs:[si+pending_volume],0ffh
    pop si
    jmp short L1EDC
L1E61:
    cmp ch,0ah
    jnz L1E6D
    mov es:[bx+si+seq_pan],cl
    jmp short L1EDC
L1E6D:
    cmp ch,1
    jnz L1E79
    mov es:[bx+si+seq_modulation],cl
    jmp short L1EDC
L1E79:
    cmp ch,40h
    jnz L1E9B
    push dx
    shl si,1
    mov dx,es:[bx+si+seq_pitch]
    or dh,80h
    cmp cl,0
    jnz L1E91
    and dh,7fh
L1E91:
    mov es:[bx+si+seq_pitch],dx
    shr si,1
    pop dx
    jmp short L1EDC
L1E9B:
    cmp ch,4bh
    jnz L1EB9
    push cx
    mov ch,es:[bx+si+seq_voices]
    and ch,0f0h
    or ch,cl
    mov es:[bx+si+seq_voices],ch
    pop cx
    mov byte ptr cs:[remap],1
    jmp short L1EDC
L1EB9:
    cmp ch,4eh
    jnz L1EDC
    push cx
    mov ch,es:[bx+si+seq_priority]
    and ch,0f0h
    test cl,0ffh
    jz L1ECE
    mov cl,1
L1ECE:
    or ch,cl
    mov es:[bx+si+seq_priority],ch
    pop cx
    mov byte ptr cs:[remap],1
L1EDC:
    cmp al,0ffh
    jnc L1EF4
    cmp byte ptr cs:[seeking],0
    jnz L1EF4
    and al,0fh
    send_music drv_controller
L1EF4:
    pop si
    ret
_control_change endp

; 3C60:1EF6
_program_change proc near
    push si
    mov cl,ds:[bp]
    inc bp
    shl si,1
    inc word ptr es:[bx+si+seq_position]
    shr si,1
    test byte ptr cs:[event_flags],0ffh
    jz L1F1E
    push si
    mov si,ax
    channel_number si
    cmp byte ptr cs:[si+routing],0ffh
    pop si
    jz L1F1E
    jmp short L1F48
L1F1E:
    push ax
    mov al,es:[bx+si+seq_channel]
    mov si,ax
    channel_number si
    pop ax
    mov es:[bx+si+seq_program],cl
    cmp al,0ffh
    jnc L1F48
    cmp byte ptr cs:[seeking],0
    jnz L1F48
    and al,0fh
    send_music drv_program
L1F48:
    pop si
    ret
_program_change endp

; 3C60:1F4A
_channel_pressure proc near
    mov cl,ds:[bp]
    inc bp
    shl si,1
    inc word ptr es:[bx+si+seq_position]
    shr si,1
    cmp al,0ffh
    jnc L1F6D
    cmp byte ptr cs:[seeking],0
    jnz L1F6D
    send_music drv_pressure
L1F6D:
    ret
_channel_pressure endp

; 3C60:1F6E
_pitch_bend proc near
    push si
    mov ch,ds:[bp]
    inc bp
    shl si,1
    inc word ptr es:[bx+si+seq_position]
    shr si,1
    mov cl,ds:[bp]
    inc bp
    shl si,1
    inc word ptr es:[bx+si+seq_position]
    shr si,1
    test byte ptr cs:[event_flags],0ffh
    jz L1FA3
    push si
    mov si,ax
    channel_number si
    cmp byte ptr cs:[si+routing],0ffh
    pop si
    jz L1FA3
    jmp short L1FE8
L1FA3:
    push ax
    mov al,es:[bx+si+seq_channel]
    mov si,ax
    channel_number si
    pop ax
    push cx
    xchg ch,cl
    shr ch,1
    jnc L1FBA
    or cl,80h
L1FBA:
    shl si,1
    cmp word ptr es:[bx+si+seq_pitch],8000h
    jc L1FC8
    or ch,80h
L1FC8:
    mov es:[bx+si+seq_pitch],cx
    shr si,1
    pop cx
    cmp al,0ffh
    jnc L1FE8
    cmp byte ptr cs:[seeking],0
    jnz L1FE8
    and al,0fh
    send_music drv_pitch
L1FE8:
    pop si
    ret
_pitch_bend endp

; 3C60:1FEA
_system_message proc near
    call _skip_message
    ret
_system_message endp

; Cue 7F snapshots positions, delays and running status for a later loop.
; 3C60:1FEE
_cue_event proc near
    cmp ah,0c0h
    jz L2001
    cmp ah,0b0h
    jnz L1FFB
    jmp near ptr L208F
L1FFB:
    call _skip_message
    jmp near ptr L20FD
L2001:
    mov ch,ds:[bp]
    inc bp
    shl si,1
    inc word ptr es:[bx+si+seq_position]
    shr si,1
    cmp ch,7fh
    jnz L2080
    push dx
    mov dl,ds:[bp]
    inc bp
    shl si,1
    inc word ptr es:[bx+si+seq_position]
    shr si,1
    xor dh,dh
    cmp dl,0f8h
    jnz L202C
    mov dh,80h
    mov dl,0f0h
L202C:
    shl si,1
    mov es:[bx+si+seq_delay],dx
    shr si,1
    pop dx
    mov byte ptr es:[bx+si+seq_status],0cfh
    push si
    push dx
    xor si,si
snapshot_track:
    shl si,1
    mov dx,es:[bx+si+seq_position]
    mov es:[bx+si+seq_loop_position],dx
    mov dx,es:[bx+si+seq_delay]
    mov es:[bx+si+seq_loop_delay],dx
    shr si,1
    mov dl,es:[bx+si+seq_status]
    mov es:[bx+si+seq_loop_status],dl
    inc si
    cmp si,10h
    jnz snapshot_track
    mov dx,es:[bx+seq_ticks]
    mov es:[bx+seq_loop_ticks],dx
    pop dx
    pop si
    shl si,1
    dec word ptr es:[bx+si+seq_position]
    dec bp
    mov word ptr es:[bx+si+seq_delay],0
    shr si,1
    jmp short L20FD
L2080:
    cmp byte ptr cs:[seeking],0
    jnz L20FD
    mov es:[bx+seq_signal],ch
    jmp short L20FD
L208F:
    mov ch,ds:[bp]
    inc bp
    shl si,1
    inc word ptr es:[bx+si+seq_position]
    shr si,1
    mov cl,ds:[bp]
    inc bp
    shl si,1
    inc word ptr es:[bx+si+seq_position]
    shr si,1
    cmp ch,50h
    jnz L20CB
    cmp cl,7fh
    jnz L20B8
    mov cl,byte ptr cs:[reverb]
L20B8:
    mov es:[bx+seq_reverb],cl
    push ax
    send_music drv_reverb
    pop ax
    jmp short L20FD
L20CB:
    cmp ch,60h
    jnz L20DF
    cmp byte ptr cs:[seeking],0
    jnz L20FD
    inc word ptr es:[bx+seq_cue]
    jmp short L20FD
L20DF:
    cmp ch,52h
    jnz L20FD
    cmp es:[bx+seq_loop_flag],cl
    jnz L20FD
    push si
    xor si,si
L20EE:
    mov word ptr es:[bx+si+seq_position],0
    add si,2
    cmp si,20h
    jnz L20EE
    pop si
L20FD:
    ret
_cue_event endp

; 3C60:20FE
_skip_message proc near
    cmp ah,0f0h
    jnz L2116
L2103:
    mov ch,ds:[bp]
    inc bp
    shl si,1
    inc word ptr es:[bx+si+seq_position]
    shr si,1
    cmp ch,0f7h
    jnz L2103
    ret
L2116:
    cmp ah,0c0h
    jz L212D
    cmp ah,0d0h
    jz L212D
    mov ch,ds:[bp]
    inc bp
    shl si,1
    inc word ptr es:[bx+si+seq_position]
    shr si,1
L212D:
    mov ch,ds:[bp]
    inc bp
    shl si,1
    inc word ptr es:[bx+si+seq_position]
    shr si,1
    ret
_skip_message endp

; 3C60:213B
_scale_volume proc near
    push ax
    mov al,cl
    xor ah,ah
    inc al
    inc dl
    mul dl
    shl ah,1
    mov cl,ah
    cmp cl,0
    jz L2151
    dec cl
L2151:
    pop ax
    ret
_scale_volume endp

; 3C60:2153
_sequence_index proc near
    push cx
    mov cx,es
    xor si,si
L2158:
    cmp word ptr cs:[si+active_list],bx
    jnz L2168
    cmp word ptr cs:[si+active_list+2],cx
    jnz L2168
    jmp short L2173
L2168:
    add si,4
    cmp si,40h
    jnz L2158
    mov si,0ffh
L2173:
    pop cx
    ret
_sequence_index endp

; Replace the device directory with 16 offsets and mark it FC FD FE.
; A second playback sees that marker and reuses the prepared header.
; 3C60:2175
_prepare_tracks proc near
    push bx
    push cx
    push dx
    push bp
    push ds
    mov bx,ax
    cmp word ptr es:[bx+seq_streams],-1
    jnz check_marker
    cmp word ptr es:[bx+seq_streams+2],-1
    jnz check_marker
    jmp near ptr tracks_ready
check_marker:
    lds bp,es:[bx+seq_streams]
    lds bp,ds:[bp]
    cmp byte ptr ds:[bp+23h],0feh
    jnz build_offsets
    cmp byte ptr ds:[bp+22h],0fdh
    jnz build_offsets
    cmp byte ptr ds:[bp+21h],0fch
    jnz build_offsets
    jmp near ptr tracks_ready
build_offsets:
    push bp
    mov si,20h
zero_track:
    sub si,2
    mov word ptr cs:[si+track_offsets],0
    cmp si,0
    jnz zero_track
    mov byte ptr cs:[resource_type],0ffh
    cmp byte ptr ds:[bp],0f0h
    jnz device_row
    mov cl,ds:[bp+1]
    mov byte ptr cs:[resource_type],cl
    add bp,8
device_row:
    mov cl,ds:[bp]
    cmp cl,byte ptr cs:[device_id]
    jz selected_device
    cmp cl,0ffh
    jz write_offsets
    inc bp
skip_track:
    mov cl,ds:[bp]
    inc bp
    cmp cl,0ffh
    jnz skip_descriptor
    jmp short device_row
skip_descriptor:
    add bp,5
    jmp short skip_track
selected_device:
    inc bp
read_descriptor:
    mov cl,ds:[bp]
    inc bp
    cmp cl,0ffh
    jz write_offsets
    inc bp
    mov cx,ds:[bp]
    add bp,4
    mov word ptr cs:[si+track_offsets],cx
    add si,2
    jmp short read_descriptor
write_offsets:
    pop bp
    push bp
    xor si,si
store_offset:
    mov cx,word ptr cs:[si+track_offsets]
    mov ds:[bp],cx
    add si,2
    add bp,2
    cmp si,20h
    jnz store_offset
    mov cl,byte ptr cs:[resource_type]
    mov ds:[bp],cl
    pop bp
    mov byte ptr ds:[bp+21h],0fch
    mov byte ptr ds:[bp+22h],0fdh
    mov byte ptr ds:[bp+23h],0feh
tracks_ready:
    pop ds
    pop bp
    pop dx
    pop cx
    pop bx
    ret
_prepare_tracks endp

; Far C entry points marshal stack arguments into the sequencer registers.
music_enter macro
    push bp
    mov bp,sp
    push ds
    push di
    push si
endm

music_leave macro
    pop si
    pop di
    pop ds
    pop bp
    retf
endm

; 3C60:224F
_music_cue proc far
    music_enter
    les ax,[bp+6]
    call_local _sequence_cue
    mov ax,cx
    music_leave
_music_cue endp

; 3C60:2264
_music_priority proc far
    music_enter
    les ax,[bp+6]
    mov cl,[bp+0ah]
    call_local _set_priority
    music_leave
_music_priority endp

; 3C60:227A
_music_time proc far
    music_enter
    les ax,[bp+6]
    call_local _sequence_time
    xor dh,dh
    mov ax,cx
    music_leave
_music_time endp

; 3C60:2291
_music_seek proc far
    music_enter
    les ax,[bp+6]
    call_local _seek_sequence
    music_leave
_music_seek endp

; 3C60:22A4
_music_volume proc far
    music_enter
    mov cx,[bp+6]
    call_local _set_master_volume
    music_leave
_music_volume endp

; 3C60:22B7
_music_pause proc far
    music_enter
    les ax,[bp+6]
    mov cl,[bp+0ah]
    call_local _pause_sequence
    music_leave
_music_pause endp

; 3C60:22CD
_music_detect proc far
    music_enter
    les ax,[bp+6]
    call_local _detect_music
    music_leave
_music_detect endp

; 3C60:22E0
_music_init proc far
    music_enter
    push bx
    xor bx,bx
    les ax,[bp+6]
    call_local _init_music
    pop bx
    music_leave
_music_init endp

; 3C60:22F7
_music_queue proc far
    music_enter
    les ax,[bp+6]
    mov cx,[bp+0ah]
    call_local _queue_sequence
    music_leave
_music_queue endp

; 3C60:230D
_music_fade proc far
    music_enter
    les ax,[bp+6]
    mov dl,[bp+0ah]
    mov cl,[bp+0ch]
    mov ch,[bp+0eh]
    call_local _fade_sequence
    music_leave
_music_fade endp

; 3C60:2329
_music_config proc far
    music_enter
    mov cx,[bp+6]
    call_local _music_option
    music_leave
_music_config endp

; 3C60:233C
_music_level proc far
    music_enter
    les ax,[bp+6]
    mov cl,[bp+0ah]
    call_local _set_sequence_volume
    music_leave
_music_level endp

; 3C60:2352
_music_pitch proc far
    music_enter
    les ax,[bp+6]
    mov cx,[bp+0ah]
    mov dl,[bp+0ch]
    call_local _send_pitch
    music_leave
_music_pitch endp

; 3C60:236B
_music_stop proc far
    music_enter
    les ax,[bp+6]
    call_local _stop_sequence
    music_leave
_music_stop endp

; 3C60:237E
_music_loop proc far
    music_enter
    les ax,[bp+6]
    mov cl,[bp+0ah]
    call_local _set_loop
    music_leave
_music_loop endp

; 3C60:2394
_music_signal proc far
    music_enter
    les ax,[bp+6]
    call_local _sequence_signal
    pop si
    pop di
    pop ds
    pop bp
    xor ah,ah
    mov al,cl
    retf
_music_signal endp

; 3C60:23AB
_music_reverb proc far
    music_enter
    mov cl,[bp+6]
    call_local _set_reverb
    music_leave
_music_reverb endp

; 3C60:23BE
_music_control proc far
    music_enter
    les ax,[bp+6]
    mov ch,[bp+0ah]
    mov cl,[bp+0ch]
    mov dl,[bp+0eh]
    call_local _send_controller
    music_leave
_music_control endp

; 3C60:23DA
_music_shutdown proc far
    music_enter
    les ax,[bp+6]
    call_local _shutdown_music
    music_leave
_music_shutdown endp

; 3C60:23ED
_music_mute proc far
    music_enter
    les ax,[bp+6]
    mov cx,[bp+0ah]
    call_local _mute_channels
    music_leave
_music_mute endp
DRIVER_TEXT ends
end
