; 0ADD:48EA. INT 09h and INT 1Ch installation, scan translation and key queue.
.286
include video.inc

_DATA segment word public 'DATA'
DGROUP group _DATA
_DATA ends

extrn _shutdown:far
extrn check_video_rom:far

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

public _copy_box
public _start_keyboard
public reset_keyboard
public _keyboard_probe
public _read_key
public _key_pressed

; 48EA
_copy_box:
    jmp dword ptr ds:[v_drv_copy_box]
old_keyboard dd 0
old_tick dd 0

; 48F6. Always hook INT 09h. A nonzero argument also enables INT 1Ch.
_start_keyboard:
    push bp
    mov bp, sp
    push di
    push si
    sub ax, ax
    cmp byte ptr ds:[v_keyboard_ready], al
    je loc_4906
    jmp near ptr loc_499c
loc_4906:
    push ds
    mov ax, 3509h
    int 21h
    mov word ptr cs:[old_keyboard], bx
    mov word ptr cs:[old_keyboard+2], es
    mov ax, 351ch
    int 21h
    mov word ptr cs:[old_tick], bx
    mov word ptr cs:[old_tick+2], es
    mov dx, offset keyboard_irq
    mov ax, VIDEO_TEXT
    mov ds, ax
    mov ax, 2509h
    int 21h
    mov ax, word ptr [bp+6]
    neg ax
    jae loc_4946
    mov dx, offset keyboard_tick
    mov ax, VIDEO_TEXT
    mov ds, ax
    mov ax, 251ch
    int 21h
loc_4946:
    pop ds
    mov byte ptr ds:[v_ds_53e3], 0
    call check_video_rom
    neg ax
    jae loc_4996
    int 15h
    jae loc_496f
    mov ax, 40h
    mov es, ax
    mov si, 96h
    cmp byte ptr es:[si], 10h
    jne loc_496f
    mov byte ptr ds:[v_ds_53e3], 1
    jmp short loc_4996
    nop
loc_496f:
    mov byte ptr cs:[scroll_mask+2], 0feh
    mov byte ptr cs:[num_mask+2], 0feh
    mov bx, v_key_states
    mov al, byte ptr [bx+48h]
    mov byte ptr [bx+29h], al
    mov al, byte ptr [bx+4bh]
    mov byte ptr [bx+2bh], al
    mov al, byte ptr [bx+4dh]
    mov byte ptr [bx+4eh], al
    mov al, byte ptr [bx+50h]
    mov byte ptr [bx+4ah], al
loc_4996:
    mov ax, 1
    mov byte ptr ds:[v_keyboard_ready], al
loc_499c:
    mov ax, 40h
    mov es, ax
    and byte ptr es:[17h], 0dfh
    test byte ptr ds:[v_ds_5253], 0ffh
    je loc_49b4
    or byte ptr es:[17h], 40h
loc_49b4:
    mov al, byte ptr ds:[v_keyboard_ready]
    pop si
    pop di
    pop bp
    retf

; 49BB
reset_keyboard:
    sub ax, ax
    cmp byte ptr ds:[v_keyboard_ready], al
    je loc_49f8
    mov byte ptr ds:[v_keyboard_ready], al
    mov ax, 40h
    mov es, ax
    mov ax, word ptr es:[1ch]
    mov word ptr es:[1ah], ax
    push ds
    mov dx, word ptr cs:[old_keyboard]
    mov ax, word ptr cs:[old_keyboard+2]
    mov ds, ax
    mov ax, 2509h
    int 21h
    mov dx, word ptr cs:[old_tick]
    mov ax, word ptr cs:[old_tick+2]
    mov ds, ax
    mov ax, 251ch
    int 21h
    pop ds
    mov ax, 1
loc_49f8:
    retf

; 49F9. INT 09h. Read the scan code and update modifier and key state.
keyboard_irq:
    push ax
    push bx
    push cx
    push dx
    push ds
    push es
    push di
    mov ax, 40h
    mov es, ax
    mov ax, DGROUP
    mov ds, ax
    xor ax, ax
    in al, 60h
    mov dx, 61h
    mov bx, ax
    in al, dx
    mov ah, al
    or al, 80h
    out dx, al
    mov al, ah
    out dx, al
    mov ax, bx
    and al, 7fh
    and bl, 80h
    cmp byte ptr ds:[v_rom_detected], 1
    jne loc_4a53
    cmp byte ptr ds:[v_ds_53e3], 1
    je loc_4a47
    mov di, 53cdh
    dec di
    mov cx, 0bh
loc_4a38:
    inc di
    cmp al, byte ptr [di]
    loopne loc_4a38
    jne loc_4a53
    add di, 0bh
    mov al, byte ptr [di]
    jmp short loc_4a53
    nop
loc_4a47:
    cmp al, 29h
    jne loc_4a4d
    mov al, 48h
loc_4a4d:
    cmp al, 2bh
    jne loc_4a53
    mov al, 4bh
loc_4a53:
    or al, bl
    mov dh, 0ffh
    mov dl, al
    shl dx, 1
    shr dl, 1
    cmp dl, 59h
    jl loc_4a68
    mov byte ptr ds:[v_ds_52a0], al
    jmp near ptr loc_4bf7
loc_4a68:
    xor bh, bh
    mov bl, dl
    mov dl, byte ptr [bx+v_key_states]
    and dh, dl
    xor dh, 1
    mov byte ptr [bx+v_key_states], dh
    mov cl, byte ptr ds:[v_ds_52a0]
    cmp cl, 0e0h
    jne loc_4a86
    mov byte ptr ds:[v_ds_52a1], dh
loc_4a86:
    mov byte ptr ds:[v_ds_52a0], al
    cmp byte ptr ds:[v_ds_53e3], 1
    jne loc_4aa7
    cmp bl, 3ah
    jne loc_4a9d
    mov al, bl
scroll_mask:
    and dl, 0ffh
    jmp short loc_4aa7
    nop
loc_4a9d:
    cmp bl, 45h
    jne loc_4aa7
    mov al, bl
num_mask:
    and dl, 0ffh
loc_4aa7:
    mov bx, v_scan_normal
    test al, 80h
    je loc_4aec
    test dl, 0f8h
    je loc_4ad1
    mov cx, dx
    mov ch, 0
    shr cx, 1
    shr cx, 1
    shr cx, 1
    mov di, cx
    shr cx, 1
    and di, 1
    mov ch, byte ptr [di+v_ds_5256]
    cmp ch, cl
    jne loc_4ad1
    mov byte ptr [di+v_ds_5256], 0
loc_4ad1:
    mov word ptr ds:[v_ds_5254], 0
    and al, 7fh
    xlat
    test al, 80h
    je loc_4ae9
    test al, 70h
    jne loc_4ae9
    xor al, 7fh
    and byte ptr es:[17h], al
loc_4ae9:
    jmp near ptr loc_4bf7
loc_4aec:
    test dl, 0f8h
    je loc_4b06
    mov cx, dx
    mov ch, 0
    shr cx, 1
    shr cx, 1
    shr cx, 1
    mov di, cx
    shr cx, 1
    and di, 1
    mov byte ptr [di+v_ds_5256], cl
loc_4b06:
    mov cl, al
    xor ah, ah
    mov di, ax
    xlat
    test al, 80h
    je loc_4b36
    and al, 7fh
    test al, 70h
    jne loc_4b1f
    or byte ptr es:[17h], al
    jmp near ptr loc_4bf7
loc_4b1f:
    test al, 40h
    je loc_4b2a
    test byte ptr ds:[v_ds_5253], 0ffh
    jne loc_4b33
loc_4b2a:
    shr dl, 1
    jb loc_4b33
    xor byte ptr es:[17h], al
loc_4b33:
    jmp near ptr loc_4bf7
loc_4b36:
    test byte ptr es:[17h], 4
    je loc_4b4a
    or al, 80h
    test dl, 4
    je loc_4b68
    sub al, 20h
    jmp short loc_4b68
    nop
loc_4b4a:
    test byte ptr es:[17h], 40h
    je loc_4b5c
    test dl, 4
    je loc_4b5c
    sub al, 20h
    jmp short loc_4b68
    nop
loc_4b5c:
    test byte ptr es:[17h], 3
    je loc_4b68
    mov al, byte ptr [di+v_scan_shift]
loc_4b68:
    mov ah, cl
    mov word ptr ds:[v_ds_5254], ax
    mov cx, word ptr es:[1ah]
    mov di, word ptr es:[1ch]
    cmp cx, 3ch
    je loc_4b85
    inc cx
    inc cx
    cmp cx, di
    je loc_4b9d
    jmp short loc_4b8a
    nop
loc_4b85:
    cmp di, 1eh
    je loc_4b9d
loc_4b8a:
    mov word ptr es:[di], ax
    cmp di, 3ch
    jne loc_4b95
    mov di, 1ch
loc_4b95:
    add di, 2
    mov word ptr es:[1ch], di
loc_4b9d:
    cmp ah, 20h
    jne loc_4bb1
    test byte ptr es:[17h], 4
    je loc_4bb1
    mov al, 20h
    out 20h, al
_keyboard_probe label byte
    jmp short loc_4bfb
    nop
loc_4bb1:
    xor bx, bx
    cmp ax, 19bh
    je loc_4bc6
    inc bx
    cmp ax, 5380h
    jne loc_4bf7
    test byte ptr es:[17h], 8
    je loc_4bf7
loc_4bc6:
    test byte ptr es:[17h], 4
    je loc_4bf7
    sub di, 2
    cmp di, 1ch
    jne loc_4bd9
    mov di, 3ch
loc_4bd9:
    mov word ptr es:[di], 0
    mov ax, word ptr es:[1ch]
    mov word ptr es:[1ah], ax
    mov al, 20h
    out 20h, al
    sti
    mov ax, bx
    push ax
    call _shutdown
    pop ax
    jmp short loc_4bfb
    nop
loc_4bf7:
    mov al, 20h
    out 20h, al
loc_4bfb:
    pop di
    pop es
    pop ds
    pop dx
    pop cx
    pop bx
    pop ax
    iret

; 4C03
keyboard_tick:
    push ax
    push bx
    push cx
    push dx
    push di
    push si
    push bp
    push ds
    push es
    mov ax, DGROUP
    mov ds, ax
    mov ax, word ptr ds:[v_ds_53b9]
    mov es, ax
    mov bp, 7fh
    mov si, 2
    mov bh, 0
loc_4c1e:
    sub ax, ax
    shr si, 1
    mov bl, byte ptr [si+v_ds_5256]
    shl si, 1
    dec bl
    jns loc_4c3c
    cmp word ptr [si+v_ds_53b5], ax
    je loc_4c9f
loc_4c32:
    mov word ptr [si+v_ds_53ad], ax
    mov word ptr [si+v_ds_53b1], ax
    jmp short loc_4c9f
loc_4c3c:
    cmp bl, 8
    je loc_4c32
    mov bl, byte ptr [bx+v_ds_53bb]
    shl bl, 1
    jae loc_4c73
    mov ax, word ptr [si+v_ds_53ad]
    cwd
    xor ax, dx
    sub ax, dx
    mov cx, ax
    mov di, dx
    mov ah, bl
    shl bl, 1
    cwd
    xor dx, di
    mov ax, es
    xor ax, dx
    sub ax, dx
    add ax, cx
    cmp ax, bp
    jle loc_4c6b
    mov ax, bp
loc_4c6b:
    xor ax, di
    sub ax, di
    mov word ptr [si+v_ds_53ad], ax
loc_4c73:
    shl bl, 1
    jae loc_4c9f
    mov ax, word ptr [si+v_ds_53b1]
    cwd
    xor ax, dx
    sub ax, dx
    mov cx, ax
    mov di, dx
    mov ah, bl
    cwd
    xor dx, di
    mov ax, es
    xor ax, dx
    sub ax, dx
    add ax, cx
    cmp ax, bp
    jle loc_4c97
    mov ax, bp
loc_4c97:
    xor ax, di
    sub ax, di
    mov word ptr [si+v_ds_53b1], ax
loc_4c9f:
    sub si, 2
    js loc_4ca7
    jmp near ptr loc_4c1e
loc_4ca7:
    pop es
    pop ds
    pop bp
    pop si
    pop di
    pop dx
    pop cx
    pop bx
    pop ax
    iret

; 4CB1
_read_key:
    pushf
    cli
    push es
    mov ax, 40h
    mov es, ax
    xor ax, ax
    mov bx, word ptr es:[1ah]
    cmp bx, word ptr es:[1ch]
    je loc_4cdd
    mov ax, word ptr es:[bx]
    inc bx
    inc bx
    cmp bx, word ptr es:[82h]
    jne loc_4cd8
    mov bx, word ptr es:[80h]
loc_4cd8:
    mov word ptr es:[1ah], bx
loc_4cdd:
    pop es
    popf
    retf

; 4CE0
key_state:
    mov dx, bp
    mov bp, sp
    sub bx, bx
    mov ax, word ptr [bp+4]
    neg ax
    rcl bx, 1
    mov bl, byte ptr [bx+v_ds_5256]
    mov ah, bh
    mov al, byte ptr [bx+v_ds_53c3]
    mov bp, dx
    retf

; 4CFA
_key_pressed:
    cli
    mov dx, bp
    mov bp, sp
    xor ax, ax
    mov bx, word ptr [bp+4]
    cmp bx, 0e0h
    jne loc_4d10
    mov al, byte ptr ds:[v_ds_52a1]
    jmp short loc_4d14
    nop
loc_4d10:
    mov al, byte ptr [bx+v_key_states]
loc_4d14:
    and al, 1
    mov bp, dx
    sti
    retf

; 4D1A
null_key:
    retf

VIDEO_TEXT ends
end
