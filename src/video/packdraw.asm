; 0ADD:395A. Packed bitmap commands and clipped runs.
.286
include video.inc

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

public _draw_packed
public _draw_packed_runs

; 395A
_draw_packed:
    jmp dword ptr ds:[v_packed_vector]

; 395E. Skip per-run clipping for frames entirely inside the viewport.
_draw_packed_runs:
    push bp
    mov bp, sp
    sub sp, 15ah
    push si
    push di
    mov ax, word ptr ds:[v_draw_page]
    mov word ptr [bp-16h], ax
    mov al, byte ptr ds:[v_port_enabled]
    mov byte ptr [bp-12h], al
    or al, al
    je loc_39a2
    mov ax, word ptr [bp+8]
    cmp ax, word ptr ds:[v_port_left]
    jl loc_39a2
    mov bx, word ptr [bp+6]
    add ax, word ptr [bx+6]
    cmp ax, word ptr ds:[v_port_right]
    jg loc_39a2
    mov ax, word ptr [bp+0ah]
    cmp ax, word ptr ds:[v_port_top]
    jl loc_39a2
    add ax, word ptr [bx+8]
    cmp ax, word ptr ds:[v_port_bottom]
    jg loc_39a2
    mov byte ptr [bp-12h], 0
loc_39a2:
    test byte ptr [bp+0ch], 1
    je loc_39b9
    mov word ptr [bp-0ah], 0ffffh
    mov bx, word ptr [bp+6]
    mov ax, word ptr [bx+8]
    dec ax
    add word ptr [bp+0ah], ax
    jmp short loc_39be
loc_39b9:
    mov word ptr [bp-0ah], 1
loc_39be:
    test byte ptr [bp+0ch], 2
    je loc_39ce
    mov bx, word ptr [bp+6]
    mov ax, word ptr [bx+6]
    dec ax
    add word ptr [bp+8], ax
loc_39ce:
    mov al, byte ptr [bp-12h]
    cbw
    or ax, ax
    je loc_39f3
    mov ax, word ptr [bp+0ah]
    cmp ax, word ptr ds:[v_port_bottom]
    jg loc_39ea
    cmp ax, word ptr ds:[v_port_top]
    jl loc_39ea
    mov ax, 1
    jmp short loc_39ec
loc_39ea:
    xor ax, ax
loc_39ec:
    mov byte ptr [bp-11h], al
    or al, al
    je loc_39ff
loc_39f3:
    mov bx, word ptr [bp+0ah]
    shl bx, 1
    mov ax, word ptr [bx+v_screen_rows]
    mov word ptr [bp-14h], ax
loc_39ff:
    mov bx, word ptr [bp+6]
    mov ax, word ptr [bx]
    xor dx, dx
    or dx, word ptr [bx+2]
    push dx
    cwd
    mov word ptr [bp-4], ax
    pop ax
    mov word ptr [bp-6], ax
    les bx, dword ptr [bp-6]
    mov al, byte ptr es:[bx]
    mov byte ptr [bp-19h], al
    inc word ptr [bp-6]
loc_3a1e:
    les bx, dword ptr [bp-6]
    mov al, byte ptr es:[bx]
    mov byte ptr [bp-1], al
    inc word ptr [bp-6]
    test byte ptr [bp-1], 80h
    jne loc_3a33
    jmp near ptr loc_3de8
loc_3a33:
    test byte ptr [bp-1], 40h
    jne loc_3a3c
    jmp near ptr loc_3c37
loc_3a3c:
    and byte ptr [bp-1], 3fh
    mov al, byte ptr [bp-1]
    mov byte ptr [bp-2], al
    lea ax, [bp-15ah]
    mov word ptr [bp-10h], ax
    jmp short loc_3a88
loc_3a4f:
    les bx, dword ptr [bp-6]
    mov al, byte ptr es:[bx]
    mov byte ptr [bp-1ah], al
    inc word ptr [bp-6]
    mov ah, 0
    mov cl, 4
    sar ax, cl
    add al, byte ptr [bp-19h]
    mov bx, word ptr [bp-10h]
    mov byte ptr [bx], al
    inc word ptr [bp-10h]
    dec byte ptr [bp-1]
    cmp byte ptr [bp-1], 0
    je loc_3a88
    mov al, byte ptr [bp-1ah]
    and al, 0fh
    add al, byte ptr [bp-19h]
    mov bx, word ptr [bp-10h]
    mov byte ptr [bx], al
    inc word ptr [bp-10h]
    dec byte ptr [bp-1]
loc_3a88:
    cmp byte ptr [bp-1], 0
    jne loc_3a4f
    lea ax, [bp-15ah]
    mov word ptr [bp-10h], ax
    test byte ptr [bp+0ch], 2
    jne loc_3a9e
    jmp near ptr loc_3b6b
loc_3a9e:
    mov al, byte ptr [bp-2]
    cbw
    mov dx, word ptr [bp+8]
    sub dx, ax
    mov word ptr [bp-0ch], dx
    mov al, byte ptr [bp-12h]
    cbw
    or ax, ax
    jne loc_3ab5
    jmp near ptr loc_3b49
loc_3ab5:
    cmp byte ptr [bp-11h], 0
    jne loc_3abe
    jmp near ptr loc_3c2e
loc_3abe:
    mov ax, word ptr [bp-0ch]
    cmp ax, word ptr ds:[v_port_left]
    jl loc_3ad5
    mov ax, word ptr [bp+8]
    cmp ax, word ptr ds:[v_port_right]
    jge loc_3ad5
    mov ax, 1
    jmp short loc_3ad7
loc_3ad5:
    xor ax, ax
loc_3ad7:
    mov word ptr [bp-18h], ax
    mov ax, word ptr [bp-0ch]
    cmp ax, word ptr ds:[v_port_left]
    jge loc_3b08
    mov ax, word ptr ds:[v_port_left]
    sub ax, word ptr [bp-0ch]
    mov word ptr [bp-0eh], ax
    cmp ax, 3fh
    jg loc_3b03
    mov al, byte ptr [bp-2]
    sub al, byte ptr [bp-0eh]
    mov byte ptr [bp-2], al
    or al, al
    jle loc_3b03
    mov ax, 1
    jmp short loc_3b05
loc_3b03:
    xor ax, ax
loc_3b05:
    mov word ptr [bp-18h], ax
loc_3b08:
    mov ax, word ptr [bp+8]
    cmp ax, word ptr ds:[v_port_right]
    jle loc_3b40
    mov word ptr [bp-18h], 0
    sub ax, word ptr ds:[v_port_right]
    mov word ptr [bp-0eh], ax
    cmp ax, 3fh
    jg loc_3b40
    mov al, byte ptr [bp-2]
    sub al, byte ptr [bp-0eh]
    mov byte ptr [bp-2], al
    or al, al
    jle loc_3b40
    mov ax, word ptr [bp-0eh]
    add word ptr [bp-10h], ax
    mov ax, word ptr ds:[v_port_right]
    mov word ptr [bp+8], ax
    mov word ptr [bp-18h], 1
loc_3b40:
    cmp word ptr [bp-18h], 0
    jne loc_3b49
    jmp near ptr loc_3c2e
loc_3b49:
    push si
    push di
    mov cl, byte ptr [bp-2]
    db 30h, 0e4h       ; xor ah, ah
    db 88h, 0e5h       ; mov ch, ah
    mov si, word ptr [bp-10h]
    mov di, word ptr [bp-14h]
    mov bx, word ptr [bp+8]
    mov es, word ptr [bp-16h]
    stc
    mov dx, word ptr [bp+0ah]
    call dword ptr ds:[v_ds_509e]
    pop di
    pop si
    jmp near ptr loc_3c2e
loc_3b6b:
    mov al, byte ptr [bp-2]
    cbw
    mov dx, word ptr [bp+8]
    add dx, ax
    mov word ptr [bp-0ch], dx
    mov al, byte ptr [bp-12h]
    cbw
    or ax, ax
    jne loc_3b82
    jmp near ptr loc_3c0f
loc_3b82:
    cmp byte ptr [bp-11h], 0
    jne loc_3b8b
    jmp near ptr loc_3c2e
loc_3b8b:
    mov ax, word ptr [bp+8]
    cmp ax, word ptr ds:[v_port_left]
    jl loc_3ba2
    mov ax, word ptr [bp-0ch]
    cmp ax, word ptr ds:[v_port_right]
    jg loc_3ba2
    mov ax, 1
    jmp short loc_3ba4
loc_3ba2:
    xor ax, ax
loc_3ba4:
    mov word ptr [bp-18h], ax
    mov ax, word ptr [bp+8]
    cmp ax, word ptr ds:[v_port_left]
    jge loc_3bdc
    mov ax, word ptr ds:[v_port_left]
    sub ax, word ptr [bp+8]
    mov word ptr [bp-0eh], ax
    cmp ax, 3fh
    jg loc_3bdc
    mov al, byte ptr [bp-2]
    sub al, byte ptr [bp-0eh]
    mov byte ptr [bp-2], al
    or al, al
    jle loc_3bdc
    mov ax, word ptr [bp-0eh]
    add word ptr [bp-10h], ax
    mov ax, word ptr ds:[v_port_left]
    mov word ptr [bp+8], ax
    mov word ptr [bp-18h], 1
loc_3bdc:
    mov ax, word ptr [bp-0ch]
    cmp ax, word ptr ds:[v_port_right]
    jle loc_3c09
    sub ax, word ptr ds:[v_port_right]
    dec ax
    mov word ptr [bp-0eh], ax
    cmp ax, 3fh
    jg loc_3c04
    mov al, byte ptr [bp-2]
    sub al, byte ptr [bp-0eh]
    mov byte ptr [bp-2], al
    or al, al
    jle loc_3c04
    mov ax, 1
    jmp short loc_3c06
loc_3c04:
    xor ax, ax
loc_3c06:
    mov word ptr [bp-18h], ax
loc_3c09:
    cmp word ptr [bp-18h], 0
    je loc_3c2e
loc_3c0f:
    push si
    push di
    mov cl, byte ptr [bp-2]
    db 30h, 0e4h       ; xor ah, ah
    db 88h, 0e5h       ; mov ch, ah
    mov si, word ptr [bp-10h]
    mov di, word ptr [bp-14h]
    mov bx, word ptr [bp+8]
    mov es, word ptr [bp-16h]
    clc
    mov dx, word ptr [bp+0ah]
    call dword ptr ds:[v_ds_509e]
    pop di
    pop si
loc_3c2e:
    mov ax, word ptr [bp-0ch]
    mov word ptr [bp+8], ax
    jmp near ptr loc_3a1e
loc_3c37:
    and byte ptr [bp-1], 3fh
    les bx, dword ptr [bp-6]
    mov al, byte ptr es:[bx]
    mov byte ptr [bp-1ah], al
    inc word ptr [bp-6]
    test byte ptr [bp+0ch], 2
    jne loc_3c50
    jmp near ptr loc_3d1a
loc_3c50:
    mov al, byte ptr [bp-1]
    cbw
    mov dx, word ptr [bp+8]
    sub dx, ax
    mov word ptr [bp-0ch], dx
    mov al, byte ptr [bp-12h]
    cbw
    or ax, ax
    jne loc_3c67
    jmp near ptr loc_3cf5
loc_3c67:
    cmp byte ptr [bp-11h], 0
    jne loc_3c70
    jmp near ptr loc_3ddc
loc_3c70:
    mov ax, word ptr [bp-0ch]
    cmp ax, word ptr ds:[v_port_left]
    jl loc_3c87
    mov ax, word ptr [bp+8]
    cmp ax, word ptr ds:[v_port_right]
    jge loc_3c87
    mov ax, 1
    jmp short loc_3c89
loc_3c87:
    xor ax, ax
loc_3c89:
    mov word ptr [bp-18h], ax
    mov ax, word ptr [bp-0ch]
    cmp ax, word ptr ds:[v_port_left]
    jge loc_3cba
    mov ax, word ptr ds:[v_port_left]
    sub ax, word ptr [bp-0ch]
    mov word ptr [bp-0eh], ax
    cmp ax, 3fh
    jg loc_3cb5
    mov al, byte ptr [bp-1]
    sub al, byte ptr [bp-0eh]
    mov byte ptr [bp-1], al
    or al, al
    jle loc_3cb5
    mov ax, 1
    jmp short loc_3cb7
loc_3cb5:
    xor ax, ax
loc_3cb7:
    mov word ptr [bp-18h], ax
loc_3cba:
    mov ax, word ptr [bp+8]
    cmp ax, word ptr ds:[v_port_right]
    jl loc_3cec
    mov word ptr [bp-18h], 0
    sub ax, word ptr ds:[v_port_right]
    mov word ptr [bp-0eh], ax
    cmp ax, 3fh
    jg loc_3cec
    mov al, byte ptr [bp-1]
    sub al, byte ptr [bp-0eh]
    mov byte ptr [bp-1], al
    or al, al
    jle loc_3cec
    mov ax, word ptr ds:[v_port_right]
    mov word ptr [bp+8], ax
    mov word ptr [bp-18h], 1
loc_3cec:
    cmp word ptr [bp-18h], 0
    jne loc_3cf5
    jmp near ptr loc_3ddc
loc_3cf5:
    push di
    mov al, byte ptr [bp-19h]
    add al, byte ptr [bp-1ah]
    db 30h, 0e4h       ; xor ah, ah
    db 88h, 0e5h       ; mov ch, ah
    mov bx, word ptr [bp+8]
    mov cl, byte ptr [bp-1]
    db 29h, 0cbh       ; sub bx, cx
    inc bx
    mov di, word ptr [bp-14h]
    mov es, word ptr [bp-16h]
    mov dx, word ptr [bp+0ah]
    call dword ptr ds:[v_solid_span]
    pop di
    jmp near ptr loc_3ddc
loc_3d1a:
    mov al, byte ptr [bp-1]
    cbw
    mov dx, word ptr [bp+8]
    add dx, ax
    mov word ptr [bp-0ch], dx
    mov al, byte ptr [bp-12h]
    cbw
    or ax, ax
    jne loc_3d31
    jmp near ptr loc_3dbd
loc_3d31:
    cmp byte ptr [bp-11h], 0
    jne loc_3d3a
    jmp near ptr loc_3ddc
loc_3d3a:
    mov ax, word ptr [bp+8]
    cmp ax, word ptr ds:[v_port_left]
    jl loc_3d51
    mov ax, word ptr [bp-0ch]
    cmp ax, word ptr ds:[v_port_right]
    jg loc_3d51
    mov ax, 1
    jmp short loc_3d53
loc_3d51:
    xor ax, ax
loc_3d53:
    mov word ptr [bp-18h], ax
    mov ax, word ptr [bp+8]
    cmp ax, word ptr ds:[v_port_left]
    jge loc_3d8a
    mov word ptr [bp-18h], 0
    mov ax, word ptr ds:[v_port_left]
    sub ax, word ptr [bp+8]
    mov word ptr [bp-0eh], ax
    cmp ax, 3fh
    jg loc_3d8a
    mov al, byte ptr [bp-1]
    sub al, byte ptr [bp-0eh]
    mov byte ptr [bp-1], al
    or al, al
    jle loc_3d8a
    mov ax, word ptr [bp-0eh]
    add word ptr [bp+8], ax
    mov word ptr [bp-18h], 1
loc_3d8a:
    mov ax, word ptr [bp-0ch]
    cmp ax, word ptr ds:[v_port_right]
    jle loc_3db7
    sub ax, word ptr ds:[v_port_right]
    dec ax
    mov word ptr [bp-0eh], ax
    cmp ax, 3fh
    jg loc_3db2
    mov al, byte ptr [bp-1]
    sub al, byte ptr [bp-0eh]
    mov byte ptr [bp-1], al
    or al, al
    jle loc_3db2
    mov ax, 1
    jmp short loc_3db4
loc_3db2:
    xor ax, ax
loc_3db4:
    mov word ptr [bp-18h], ax
loc_3db7:
    cmp word ptr [bp-18h], 0
    je loc_3ddc
loc_3dbd:
    push di
    mov al, byte ptr [bp-1ah]
    add al, byte ptr [bp-19h]
    db 30h, 0e4h       ; xor ah, ah
    db 88h, 0e5h       ; mov ch, ah
    mov bx, word ptr [bp+8]
    mov cl, byte ptr [bp-1]
    mov di, word ptr [bp-14h]
    mov es, word ptr [bp-16h]
    mov dx, word ptr [bp+0ah]
    call dword ptr ds:[v_solid_span]
    pop di
loc_3ddc:
    mov ax, word ptr [bp-0ch]
    mov word ptr [bp+8], ax
    jmp near ptr loc_3a1e
    jmp near ptr loc_3a1e
loc_3de8:
    test byte ptr [bp-1], 40h
    je loc_3e1d
    and byte ptr [bp-1], 3fh
    jne loc_3df7
    jmp near ptr loc_3eba
loc_3df7:
    test byte ptr [bp+0ch], 2
    je loc_3e07
    mov al, byte ptr [bp-1]
    cbw
    sub word ptr [bp+8], ax
    jmp near ptr loc_3a1e
loc_3e07:
    mov al, byte ptr [bp-1]
    cbw
    add word ptr [bp+8], ax
    jmp near ptr loc_3a1e
    jmp near ptr loc_3a1e
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
    jmp near ptr loc_3a1e
loc_3e1d:
    and byte ptr [bp-1], 3fh
    mov ax, word ptr [bp-0ah]
    add word ptr [bp+0ah], ax
    mov al, byte ptr [bp-12h]
    cbw
    or ax, ax
    je loc_3e4c
    mov ax, word ptr [bp+0ah]
    cmp ax, word ptr ds:[v_port_bottom]
    jg loc_3e43
    cmp ax, word ptr ds:[v_port_top]
    jl loc_3e43
    mov ax, 1
    jmp short loc_3e45
loc_3e43:
    xor ax, ax
loc_3e45:
    mov byte ptr [bp-11h], al
    or al, al
    je loc_3e58
loc_3e4c:
    mov bx, word ptr [bp+0ah]
    shl bx, 1
    mov ax, word ptr [bx+v_screen_rows]
    mov word ptr [bp-14h], ax
loc_3e58:
    test byte ptr [bp+0ch], 2
    je loc_3e67
    mov al, byte ptr [bp-1]
    cbw
    add word ptr [bp+8], ax
    jmp short loc_3e6e
loc_3e67:
    mov al, byte ptr [bp-1]
    cbw
    sub word ptr [bp+8], ax
loc_3e6e:
    les bx, dword ptr [bp-6]
    mov al, byte ptr es:[bx]
    mov byte ptr [bp-1], al
    cbw
    test ax, 0c0h
    je loc_3e80
    jmp near ptr loc_3a1e
loc_3e80:
    mov al, byte ptr [bp-1]
    cbw
    and ax, 3fh
    mov word ptr [bp-8], ax
    or ax, ax
    jne loc_3e91
    jmp near ptr loc_3a1e
loc_3e91:
    inc word ptr [bp-6]
    mov cl, 6
    shl word ptr [bp-8], cl
    test byte ptr [bp+0ch], 2
    je loc_3eab
    mov ax, word ptr [bp+8]
    add ax, word ptr [bp-8]
    mov word ptr [bp+8], ax
    jmp near ptr loc_3a1e
loc_3eab:
    mov ax, word ptr [bp+8]
    sub ax, word ptr [bp-8]
    mov word ptr [bp+8], ax
    jmp near ptr loc_3a1e
    jmp near ptr loc_3a1e
loc_3eba:
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

VIDEO_TEXT ends
end
