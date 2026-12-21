; 0ADD:5809. INT 33h mouse driver and callback.
.286
include video.inc

_DATA segment word public 'DATA'
DGROUP group _DATA
_DATA ends

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

public _start_mouse
public _install_mouse
public reset_mouse
public _poll_mouse
public _move_mouse
public _mouse_button

; 5809
_start_mouse:
    sub ax, ax
    cmp byte ptr ds:[v_mouse_ready], al
    jne loc_5890
    int 33h
    neg ax
    mov byte ptr ds:[v_mouse_ready], al
    jae loc_5890
    mov ax, 4
    mov cx, 7fffh
    mov dx, cx
    int 33h
    mov ax, 1
    int 33h
    mov ax, 2
    int 33h
    mov ax, 0fh
    mov cx, 8
    mov dx, 8
    int 33h
    mov ax, 4
    xor cx, cx
    mov dx, cx
    int 33h
    push word ptr ds:[v_screen_height]
    push word ptr ds:[v_screen_width]
    xor ax, ax
    push ax
    push ax
    push cs
    call mouse_range
    nop
    add sp, 8
    mov ax, 0ch
    mov cx, 1fh
    push cs
    pop es
    mov dx, offset mouse_callback
    int 33h
    mov al, byte ptr ds:[v_video_mode]
    cmp al, 8
    je loc_5872
    cmp al, 0fh
    je loc_5872
    cmp al, 10h
    jne loc_5881
loc_5872:
    mov al, byte ptr ds:[v_ds_581f]
    mov byte ptr ds:[v_ds_581e], al
    mov al, byte ptr ds:[v_ds_5822]
    mov byte ptr ds:[v_ds_5821], al
    jmp short loc_588d
    nop
loc_5881:
    mov al, byte ptr ds:[v_ds_5820]
    mov byte ptr ds:[v_ds_581e], al
    mov al, byte ptr ds:[v_ds_5823]
    mov byte ptr ds:[v_ds_5821], al
loc_588d:
    mov ax, 1
loc_5890:
    retf

; 5891
mouse_range:
    push bp
    mov bp, sp
    mov ax, 7
    mov cx, word ptr [bp+6]
    mov dx, cx
    add dx, word ptr [bp+0ah]
    shl cx, 1
    shl cx, 1
    dec dx
    shl dx, 1
    shl dx, 1
    int 33h
    mov ax, 8
    mov cx, word ptr [bp+8]
    mov dx, cx
    add dx, word ptr [bp+0ch]
    shl cx, 1
    shl cx, 1
    dec dx
    shl dx, 1
    shl dx, 1
    int 33h
    pop bp
    retf

; 58C2
_install_mouse:
    push bp
    mov bp, sp
    mov ax, word ptr [bp+6]
    mov word ptr ds:[v_mouse_handler], ax
    mov ax, word ptr [bp+8]
    mov word ptr ds:[v_mouse_handler+2], ax
    pop bp
    retf

; 58D3
mouse_callback:
    pushf
    push ds
    push es
    push bp
    push si
    mov bp, sp
    mov si, ss
    mov ax, DGROUP
    mov ds, ax
    mov al, byte ptr ds:[v_ds_5826]
    or al, al
    jne loc_592c
    mov ax, ds
    cli
    mov sp, 5810h
    mov ss, ax
    sti
    cld
    mov ds, ax
    mov byte ptr ds:[v_ds_5825], bl
    mov word ptr ds:[v_ds_5408], cx
    mov word ptr ds:[v_ds_540a], dx
    mov al, byte ptr ds:[v_ds_5826]
    or al, al
    jne loc_5926
    mov ax, word ptr ds:[v_mouse_handler]
    or ax, word ptr ds:[v_mouse_handler+2]
    je loc_5926
    inc byte ptr ds:[v_ds_5826]
    push cs
    call mouse_coords
    nop
    call dword ptr ds:[v_mouse_handler]
    push cs
    call mouse_status
    nop
    dec byte ptr ds:[v_ds_5826]
loc_5926:
    cli
    mov ss, si
    mov sp, bp
    sti
loc_592c:
    pop si
    pop bp
    pop es
    pop ds
    popf
    retf

; 5932
mouse_coords:
    mov dx, 3ceh
    in al, dx
    mov ah, al
    xor al, al
    out dx, al
    inc dx
    in al, dx
    mov word ptr ds:[v_ds_5812], ax
    dec dx
    mov al, 1
    out dx, al
    inc dx
    in al, dx
    mov ah, al
    xor al, al
    out dx, al
    dec dx
    mov al, 4
    out dx, al
    inc dx
    in al, dx
    mov word ptr ds:[v_ds_5814], ax
    dec dx
    mov al, 5
    out dx, al
    inc dx
    in al, dx
    mov ah, al
    mov al, byte ptr ds:[v_ds_5821]
    out dx, al
    mov di, 0ffffh
    mov bx, 0a000h
    mov es, bx
    stosb
    mov al, byte ptr ds:[v_ds_581e]
    out dx, al
    dec dx
    mov al, 8
    out dx, al
    inc dx
    in al, dx
    mov word ptr ds:[v_ds_5816], ax
    mov al, 0ffh
    out dx, al
    dec dx
    mov al, 3
    out dx, al
    inc dx
    in al, dx
    mov byte ptr ds:[v_ds_581a], al
    xor al, al
    out dx, al
    mov dx, 3c4h
    in al, dx
    mov ah, al
    mov al, 2
    out dx, al
    inc dx
    in al, dx
    mov word ptr ds:[v_ds_5818], ax
    mov al, 0fh
    out dx, al
    retf

; 5997
mouse_status:
    push di
    push es
    mov dx, 3c4h
    mov al, 2
    out dx, al
    mov ax, word ptr ds:[v_ds_5818]
    inc dx
    out dx, al
    dec dx
    mov al, ah
    out dx, al
    mov dx, 3ceh
    mov al, 3
    out dx, al
    mov al, byte ptr ds:[v_ds_581a]
    inc dx
    out dx, al
    dec dx
    mov al, 8
    out dx, al
    mov ax, word ptr ds:[v_ds_5816]
    inc dx
    out dx, al
    dec dx
    mov al, 5
    out dx, al
    inc dx
    mov al, byte ptr ds:[v_ds_5821]
    out dx, al
    mov di, 0ffffh
    mov bx, 0a000h
    mov es, bx
    mov al, byte ptr es:[di]
    mov al, ah
    out dx, al
    dec dx
    mov al, 4
    out dx, al
    mov ax, word ptr ds:[v_ds_5814]
    inc dx
    out dx, al
    dec dx
    mov al, 1
    out dx, al
    mov al, ah
    inc dx
    out dx, al
    dec dx
    xor al, al
    out dx, al
    mov ax, word ptr ds:[v_ds_5812]
    inc dx
    out dx, al
    dec dx
    mov al, ah
    out dx, al
    pop es
    pop di
    retf

; 59F4
reset_mouse:
    xor ax, ax
    cmp byte ptr ds:[v_mouse_ready], al
    je loc_5a0f
    mov byte ptr ds:[v_mouse_ready], al
    int 33h
    mov ax, 0ch
    xor cx, cx
    mov dx, cx
    mov es, cx
    int 33h
    mov ax, 1
loc_5a0f:
    retf

; 5A10
_poll_mouse:
    push bp
    mov bp, sp
    sub cx, cx
    mov dx, cx
    mov ax, cx
    mov al, byte ptr ds:[v_mouse_ready]
    neg ax
    jae loc_5a38
    mov bx, word ptr [bp+6]
    mov ax, word ptr ds:[v_ds_5408]
    shr ax, 1
    shr ax, 1
    mov word ptr [bx], ax
    mov bx, word ptr [bp+8]
    mov ax, word ptr ds:[v_ds_540a]
    shr ax, 1
    shr ax, 1
    mov word ptr [bx], ax
loc_5a38:
    pop bp
    retf

; 5A3A
_move_mouse:
    push bp
    mov bp, sp
    mov al, byte ptr ds:[v_mouse_ready]
    neg al
    jae loc_5a78
    mov ax, 4
    mov cx, word ptr [bp+6]
    shl cx, 1
    shl cx, 1
    mov word ptr ds:[v_ds_5408], cx
    mov dx, word ptr [bp+8]
    shl dx, 1
    shl dx, 1
    mov word ptr ds:[v_ds_540a], dx
    int 33h
    mov al, byte ptr ds:[v_ds_5826]
    or al, al
    jne loc_5a76
    mov bl, byte ptr ds:[v_ds_5825]
    mov cx, word ptr ds:[v_ds_5408]
    mov dx, word ptr ds:[v_ds_540a]
    push cs
    call mouse_callback
loc_5a76:
    mov al, 1
loc_5a78:
    mov ah, 0
    pop bp
    retf

; 5A7C
_mouse_button:
    push bp
    mov bp, sp
    sub bx, bx
    mov bl, byte ptr ds:[v_mouse_ready]
    neg bx
    jae loc_5a98
    mov bl, byte ptr ds:[v_ds_5825]
    xor bh, bh
    mov ax, word ptr [bp+6]
    neg ax
    jae loc_5a98
    shr bx, 1
loc_5a98:
    mov ax, bx
    and ax, 1
    pop bp
    retf

VIDEO_TEXT ends
end
