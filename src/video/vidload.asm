; 0ADD:731F. Select the display format and load the video overlay.
.286
include video.inc

extrn _alloc_pixels:far
extrn _bank_size:far
extrn _close_bank:far
extrn _close_sound_stream:far
extrn _copy_tag:far
extrn _find_chunk:far
extrn _free_pixels:far
extrn _is_bank:far
extrn _open_bank:far
extrn _open_sound_stream:far
extrn _read_sound_stream:far
extrn _sound_stream_size:far
extrn pcmp@:far

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

public load_video_overlay

; 731F. Map video modes 4 through 16 to driver formats and screen dimensions.
load_video_overlay:
    push bp
    mov bp, sp
    sub sp, 8
    push si
    push di
    mov si, word ptr [bp+6]
    mov word ptr [bp-8], 0
    mov bx, si
    sub bx, 4
    cmp bx, 0ch
    ja loc_737c
    shl bx, 1
    jmp word ptr cs:[bx+mode_table]
loc_7340:
    mov si, 0bh
    mov word ptr ds:[v_screen_height], 15eh
    jmp short loc_737c
loc_734b:
    mov si, 0bh
    mov word ptr ds:[v_screen_height], 1e0h
    jmp short loc_737c
loc_7356:
    mov si, 0bh
    mov word ptr ds:[v_screen_height], 190h
    jmp short loc_737c
loc_7361:
    mov si, 1
    mov word ptr ds:[v_screen_width], 280h
loc_736a:
    mov si, 8
    mov word ptr ds:[v_screen_height], 190h
loc_7373:
    mov si, 8
    mov word ptr ds:[v_screen_height], 0f0h
loc_737c:
    push word ptr [bp+8]
    call _is_bank
    add sp, 2
    or ax, ax
    jne loc_739f
    mov word ptr [bp-8], 1
    push word ptr [bp+8]
    call _open_bank
    add sp, 2
    mov di, ax
    jmp short loc_73a2
loc_739f:
    mov di, word ptr [bp+8]
loc_73a2:
    or di, di
    jne loc_73a9
    jmp near ptr loc_7492
loc_73a9:
    mov bx, si
    shl bx, 1
    push word ptr [bx+v_ds_5849]
    mov ax, 5867h
    push ax
    call _copy_tag
    add sp, 4
    xor ax, ax
    push ax
    mov ax, 5863h
    push ax
    push di
    call _find_chunk
    add sp, 6
    cmp dx, -1
    jne loc_73da
    cmp ax, 0ffffh
    jne loc_73da
    jmp near ptr loc_7492
loc_73da:
    push di
    call _bank_size
    add sp, 2
    push dx
    push ax
    mov ax, 58a4h
    push ax
    push di
    mov ax, 0ffffh
    push ax
    call _open_sound_stream
    add sp, 0ah
    mov word ptr [bp-6], ax
    or ax, ax
    jge loc_7400
    jmp near ptr loc_7492
loc_7400:
    push ax
    call _sound_stream_size
    add sp, 2
    mov word ptr [bp-2], dx
    mov word ptr [bp-4], ax
    xor cx, cx
    xor bx, bx
    mov dx, word ptr ds:[v_video_overlay_seg]
    mov ax, word ptr ds:[v_video_overlay]
    call pcmp@
    je loc_7431
    push word ptr ds:[v_video_overlay_seg]
    push word ptr ds:[v_video_overlay]
    call _free_pixels
    add sp, 4
loc_7431:
    xor ax, ax
    push ax
    push ax
    push word ptr [bp-2]
    push word ptr [bp-4]
    call _alloc_pixels
    add sp, 8
    mov word ptr ds:[v_video_overlay_seg], dx
    mov word ptr ds:[v_video_overlay], ax
    xor cx, cx
    xor bx, bx
    call pcmp@
    je loc_7492
    push word ptr [bp-4]
    push word ptr ds:[v_video_overlay_seg]
    push word ptr ds:[v_video_overlay]
    push word ptr [bp-6]
    call _read_sound_stream
    add sp, 8
    push word ptr [bp-6]
    call _close_sound_stream
    add sp, 2
    cmp word ptr [bp-8], 0
    je loc_7485
    push di
    call _close_bank
    add sp, 2
loc_7485:
    mov dx, word ptr ds:[v_video_overlay_seg]
    mov ax, word ptr ds:[v_video_overlay]
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
loc_7492:
    xor dx, dx
    xor ax, ax
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

; Mode 4 falls through the two high-resolution cases in the original.
mode_table label word
    dw offset loc_7361
    dw offset loc_737c
    dw offset loc_737c
    dw offset loc_737c
    dw offset loc_737c
    dw offset loc_737c
    dw offset loc_737c
    dw offset loc_737c
    dw offset loc_7340
    dw offset loc_734b
    dw offset loc_7356
    dw offset loc_736a
    dw offset loc_7373

VIDEO_TEXT ends
end
