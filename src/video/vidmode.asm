; 0ADD:5CD2. Divide exception vector, pixel entry points and display setup.
.286
include video.inc

extrn _alloc_pixels:far
extrn _free_pixels:far
extrn _stop_timer:far
extrn check_video_rom:far
extrn load_video_overlay:far
extrn reset_keyboard:far
extrn reset_mouse:far

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

public _install_divide_handler
public _get_pixel
public _put_pixel
public _restore_box
public _open_video
public _stop_video
public _restore_video

; 5CD2
_install_divide_handler:
    push ax
    push es
    mov byte ptr ds:[v_divide_installed], 1
    sub ax, ax
    mov es, ax
    mov ax, word ptr es:[0]
    mov word ptr ds:[v_divide_vector+2], ax
    mov ax, word ptr es:[2]
    mov word ptr ds:[v_divide_vector], ax
    cli
    mov word ptr es:[0], offset divide_handler
    mov word ptr es:[2], cs
    sti
    pop es
    pop ax
    retf

; 5CFC. Halve the dividend and retry the faulting divide instruction.
divide_handler:
    push bp
    mov bp, sp
    push bx
    push es
    push ax
    mov ax, word ptr [bp+2]
    mov bx, ax
    mov ax, word ptr [bp+4]
    mov es, ax
    mov ax, word ptr es:[bx]
    and ax, 0feh
    cmp ax, 0f6h
    je loc_5d1f
    sub bx, 2
    mov ax, bx
    mov word ptr [bp+2], ax
loc_5d1f:
    mov ax, word ptr es:[bx]
    test ax, 1
    je loc_5d2f
    pop ax
    sar dx, 1
    rcr ax, 1
    jmp short loc_5d32
    nop
loc_5d2f:
    pop ax
    sar ax, 1
loc_5d32:
    pop es
    pop bx
    pop bp
    iret

; 5D36
restore_divide:
    push ax
    push es
    xor ax, ax
    cmp byte ptr ds:[v_divide_installed], al
    je loc_5d57
    mov byte ptr ds:[v_divide_installed], al
    sub ax, ax
    mov es, ax
    cli
    mov ax, word ptr ds:[v_divide_vector+2]
    mov ax, word ptr es:[0]
    mov ax, word ptr ds:[v_divide_vector]
    mov ax, word ptr es:[2]
    sti
loc_5d57:
    pop es
    pop ax
    retf

; 5D5A
_get_pixel:
    push bp
    mov bp, sp
    cmp byte ptr ds:[v_port_enabled], 0
    je loc_5d82
    mov ax, word ptr [bp+6]
    cmp ax, word ptr ds:[v_port_left]
    jl loc_5d87
    cmp ax, word ptr ds:[v_port_right]
    jg loc_5d87
    mov ax, word ptr [bp+8]
    cmp ax, word ptr ds:[v_port_top]
    jl loc_5d87
    cmp ax, word ptr ds:[v_port_bottom]
    jg loc_5d87
loc_5d82:
    pop bp
    jmp dword ptr ds:[v_drv_get_pixel]
loc_5d87:
    pop bp
    mov ax, 0ffffh
    retf

; 5D8C
_put_pixel:
    push bp
    mov bp, sp
    cmp byte ptr ds:[v_port_enabled], 0
    je loc_5db4
    mov ax, word ptr [bp+6]
    cmp ax, word ptr ds:[v_port_left]
    jl loc_5db9
    cmp ax, word ptr ds:[v_port_right]
    jg loc_5db9
    mov ax, word ptr [bp+8]
    cmp ax, word ptr ds:[v_port_top]
    jl loc_5db9
    cmp ax, word ptr ds:[v_port_bottom]
    jg loc_5db9
loc_5db4:
    pop bp
    jmp dword ptr ds:[v_drv_put_pixel]
loc_5db9:
    pop bp
    mov ax, 0ffffh
    retf

; 5DBE
_restore_box:
    jmp dword ptr ds:[v_drv_restore_box]

; 5DC2
_open_video:
    push bp
    mov bp, sp
    push si
    push di
    mov al, byte ptr [bp+6]
    mov byte ptr ds:[v_ds_582f], al
    xor ax, ax
    mov byte ptr ds:[v_ds_4c38], al
    mov byte ptr ds:[v_ds_456f], al
    mov word ptr ds:[v_screen_width], 140h
    mov word ptr ds:[v_screen_height], 0c8h
    mov ax, word ptr ds:[v_ds_46ee]
    mov dx, word ptr ds:[v_ds_46f0]
    mov bx, ax
    or bx, dx
    je loc_5e00
    push dx
    push ax
    call _free_pixels
    add sp, 4
    xor ax, ax
    mov word ptr ds:[v_ds_46ee], ax
    mov word ptr ds:[v_ds_46f0], ax
loc_5e00:
    call get_bios_display
    mov byte ptr ds:[v_ds_582e], al
    call detect_display
    mov byte ptr ds:[v_video_mode], al
    or ax, ax
    je loc_5e5c
    push word ptr [bp+0ah]
    push ax
    call load_video_overlay
    add sp, 4
    or dx, dx
    je loc_5e5c
    mov word ptr ds:[v_ds_5830], ax
    mov word ptr ds:[v_ds_5832], dx
    push ds
    mov ax, 50d2h
    push ax
    mov ax, v_text_color
    push ax
    call dword ptr ds:[v_ds_5830]
    add sp, 6
    mov di, v_driver_table
    push ds
    mov ax, ds
    mov ds, dx
    mov es, ax
    mov ax, 32h
    mov cx, ax
    shl cx, 1
    rep movsw
    pop ds
    mov di, v_driver_table
    mov ax, dx
    mov cx, 32h
loc_5e53:
    add di, 2
    stosw
    loop loc_5e53
    jmp short loc_5e61
    nop
loc_5e5c:
    mov byte ptr ds:[v_video_mode], 0
loc_5e61:
    xor ax, ax
    mov es, ax
    mov ax, ds
    mov word ptr es:[4f0h], ax
    mov ax, word ptr ds:[v_page_base]
    mov word ptr ds:[v_work_page], ax
    mov ax, word ptr ds:[v_game_page]
    mov word ptr ds:[v_draw_page], ax
    mov ax, word ptr ds:[v_screen_height]
    sub ax, 1
    mov word ptr ds:[v_port_bottom], ax
    mov ax, word ptr ds:[v_screen_width]
    sub ax, 1
    mov word ptr ds:[v_port_right], ax
    mov al, byte ptr ds:[v_video_mode]
    xor ah, ah
    push ax
    or ax, ax
    je loc_5ef2
    mov ax, word ptr ds:[v_ds_5004]
    or ax, ax
    je loc_5ea7
    xor bx, bx
    dec ax
    push ax
    push bx
    call _free_pixels
    add sp, 4
loc_5ea7:
    mov ax, word ptr ds:[v_screen_height]
    shl ax, 1
    shl ax, 1
    add ax, 20h
    xor bx, bx
    push bx
    push bx
    push bx
    push ax
    call _alloc_pixels
    add sp, 8
    or dx, dx
    je loc_5ef2
    inc dx
    mov word ptr ds:[v_ds_5004], dx
    mov ax, 1130h
    mov bh, 3
    int 10h
    mov bx, v_font_data
    mov word ptr [bx], bp
    mov word ptr [bx+2], es
    mov word ptr [bx+4], bp
    mov word ptr [bx+6], es
    mov ax, 808h
    mov word ptr ds:[v_font_height], ax
    mov word ptr ds:[v_font_width], ax
    mov ax, 0
    mov word ptr ds:[v_ds_45ac], ax
    mov ax, 0ffffh
    mov word ptr ds:[v_ds_45c0], ax
loc_5ef2:
    pop ax
    pop di
    pop si
    pop bp
    retf

_stop_video:
    call reset_keyboard
    call reset_mouse
    call _stop_timer
    nop
    push cs
    call restore_divide
    retf

; 5F0C
_restore_video:
    push bp
    mov bp, sp
    xor ax, ax
    mov al, byte ptr ds:[v_ds_582e]
    cmp al, 0ffh
    je loc_5f22
    push ax
    call set_bios_display
    pop ax
    mov byte ptr ds:[v_ds_582e], 0ffh
loc_5f22:
    pop bp
    retf

; 5F24
detect_display:
    mov al, byte ptr ds:[v_ds_582f]
    cmp word ptr ds:[v_ds_5002], 0
    jne loc_5f31
    xor ah, ah
    ret
loc_5f31:
    or al, al
    je loc_5f70
    cmp al, 9
    je loc_5f68
    cmp al, 0ah
    je loc_5f70
    cmp al, 8
    je loc_5f70
    cmp al, 0dh
    je loc_5f70
    cmp al, 0ch
    je loc_5f70
    cmp al, 0eh
    je loc_5f70
    cmp al, 0fh
    je loc_5f70
    cmp al, 10h
    je loc_5f70
    cmp al, 5
    je loc_5fa1
    cmp al, 2
    je loc_5fd8
    cmp al, 7
    je loc_5fd8
    cmp al, 0bh
    je loc_5fd8
    jmp near ptr loc_6002
loc_5f68:
    call set_color_display
    mov al, 9
    jmp near ptr loc_607e
loc_5f70:
    cmp byte ptr ds:[v_ds_5002], 0
    mov ax, 1a00h
    int 10h
    cmp bl, 7
    je loc_5f93
    cmp bl, 8
    je loc_5f93
    cmp bh, 7
    je loc_5f90
    cmp bh, 8
    je loc_5f90
    jne loc_5fa1
loc_5f90:
    call set_color_display
loc_5f93:
    mov al, byte ptr ds:[v_ds_582f]
    xor ah, ah
    or ax, ax
    jne loc_5f9e
    mov al, 8
loc_5f9e:
    jmp near ptr loc_607e
loc_5fa1:
    mov ax, 1a00h
    int 10h
    cmp bl, 7
    je loc_5fd3
    cmp bl, 8
    je loc_5fd3
    cmp bh, 7
    je loc_5fd0
    cmp bh, 8
    je loc_5fd0
    cmp bl, 0bh
    je loc_5fd3
    cmp bl, 0ch
    je loc_5fd3
    cmp bh, 0bh
    je loc_5fd0
    cmp bh, 0ch
    je loc_5fd0
    jne loc_5fd8
loc_5fd0:
    call set_color_display
loc_5fd3:
    mov al, 5
    jmp near ptr loc_607e
loc_5fd8:
    mov ax, 40h
    mov es, ax
    mov ah, 12h
    mov bx, 10h
    int 10h
    cmp bx, 10h
    je loc_6002
    mov bx, 87h
    mov al, byte ptr es:[bx]
    and al, 8
    jne loc_5ff9
    mov al, byte ptr ds:[v_ds_582f]
    jmp near ptr loc_607e
loc_5ff9:
    call set_color_display
    mov al, byte ptr ds:[v_ds_582f]
    jmp short loc_607e
    nop
loc_6002:
    mov al, byte ptr ds:[v_ds_582f]
    or al, al
    je loc_6011
    cmp al, 1
    je loc_6011
    cmp al, 3
    jne loc_6050
loc_6011:
    mov dx, 3d4h
    mov al, 0fh
    out dx, al
    inc dx
    mov ah, al
    mov al, 66h
    out dx, al
    mov cx, 64h
loc_6020:
    nop
    loop loc_6020
    in al, dx
    xchg ah, al
    out dx, al
    cmp ah, 66h
    jne loc_6050
    call set_color_display
    call check_video_rom
    cmp byte ptr ds:[v_ds_582f], 1
    je loc_6044
    or al, al
    je loc_6044
    mov al, 3
    jmp short loc_607e
    nop
loc_6044:
    cmp byte ptr ds:[v_ds_582f], 3
    je loc_607c
    mov al, 1
    jmp short loc_607e
    nop
loc_6050:
    mov al, byte ptr ds:[v_ds_582f]
    or al, al
    je loc_605b
    cmp al, 4
    jne loc_607c
loc_605b:
    mov dx, 3b4h
    call test_register
    jb loc_607c
    mov dl, 0bah
    in al, dx
    and al, 80h
    mov ah, al
    mov cx, 8000h
loc_606d:
    in al, dx
    and al, 80h
    cmp ah, al
    loope loc_606d
    je loc_607c
    mov ax, 4
    jmp short loc_607e
    nop
loc_607c:
    xor al, al
loc_607e:
    xor ah, ah
    ret

; 6081
test_register:
    mov al, 0fh
    out dx, al
    inc dx
    in al, dx
    mov ah, al
    mov al, 66h
    out dx, al
    mov cx, 100h
loc_608e:
    loop loc_608e
    in al, dx
    xchg ah, al
    out dx, al
    cmp ah, 66h
    je loc_609a
    stc
loc_609a:
    ret

; 609B
set_bios_display:
    push bp
    mov bp, sp
    mov ax, 40h
    mov es, ax
    mov ax, word ptr [bp+4]
    mov cl, 4
    shl ax, cl
    mov bx, 10h
    and byte ptr es:[bx], 0cfh
    or byte ptr es:[bx], al
    mov ax, 3
    mov bx, 3
    int 10h
    pop bp
    ret

; 60BE
get_bios_display:
    push bp
    mov bp, sp
    mov ax, 40h
    mov es, ax
    mov bx, 10h
    mov al, byte ptr es:[bx]
    and al, 30h
    mov cl, 4
    shr al, cl
    xor ah, ah
    pop bp
    ret

; 60D6
set_color_display:
    mov bx, 10h
    and byte ptr es:[bx], 0cfh
    or byte ptr es:[bx], 20h
    mov ax, 3
    mov bx, 3
    int 10h
    ret

VIDEO_TEXT ends
end
