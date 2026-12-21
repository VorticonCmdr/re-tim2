; 0ADD:74B6. Frame flags, buffer layout and planar conversion.
.286
include video.inc

extrn _alloc_pixels:far
extrn _free_pixels:far
extrn _game_free:far
extrn _game_malloc:far
extrn copy_far_bytes:far

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

public _set_frame_flag

; 74B6
convert_plane:
    push bp
    mov bp, sp
    sub sp, 0eh
    push si
    mov si, word ptr [bp+0eh]
    mov byte ptr [bp-0dh], 80h
    mov ax, word ptr [bp+0ch]
    mov dx, word ptr [bp+0ah]
    add dx, si
    mov word ptr [bp-2], ax
    mov word ptr [bp-4], dx
    mov ax, word ptr [bp-2]
    add dx, si
    mov word ptr [bp-6], ax
    mov word ptr [bp-8], dx
    mov ax, word ptr [bp-6]
    add dx, si
    mov word ptr [bp-0ah], ax
    mov word ptr [bp-0ch], dx
    jmp short loc_754a
loc_74ea:
    mov cl, 0
    les bx, dword ptr [bp+0ah]
    mov al, byte ptr [bp-0dh]
    test byte ptr es:[bx], al
    je loc_74fa
    or cl, 1
loc_74fa:
    les bx, dword ptr [bp-4]
    mov al, byte ptr [bp-0dh]
    test byte ptr es:[bx], al
    je loc_7508
    or cl, 2
loc_7508:
    les bx, dword ptr [bp-8]
    mov al, byte ptr [bp-0dh]
    test byte ptr es:[bx], al
    je loc_7516
    or cl, 4
loc_7516:
    les bx, dword ptr [bp-0ch]
    mov al, byte ptr [bp-0dh]
    test byte ptr es:[bx], al
    je loc_7524
    or cl, 8
loc_7524:
    les bx, dword ptr [bp+6]
    mov byte ptr es:[bx], cl
    inc word ptr [bp+6]
    shr byte ptr [bp-0dh], 1
    mov al, byte ptr [bp-0dh]
    mov ah, 0
    or ax, ax
    jne loc_754a
    dec si
    mov byte ptr [bp-0dh], 80h
    inc word ptr [bp+0ah]
    inc word ptr [bp-4]
    inc word ptr [bp-8]
    inc word ptr [bp-0ch]
loc_754a:
    or si, si
    jne loc_74ea
    pop si
    mov sp, bp
    pop bp
    retf

; 7553
_set_frame_flag:
    push bp
    mov bp, sp
    sub sp, 0eh
    push si
    push di
    mov al, byte ptr [bp+8]
    dec al
    mov byte ptr ds:[v_ds_8cfe], al
    mov ax, 7d0h
    push ax
    call _game_malloc
    add sp, 2
    mov word ptr ds:[v_ds_8d0f], ax
    mov si, word ptr [bp+6]
    mov bx, word ptr [bp+6]
    mov bx, word ptr [bx]
    mov ax, word ptr [bx]
    xor dx, dx
    mov bx, word ptr [bp+6]
    mov bx, word ptr [bx]
    or dx, word ptr [bx+2]
    push dx
    cwd
    mov word ptr ds:[v_ds_8d05], ax
    pop dx
    mov word ptr ds:[v_ds_8d03], dx
    mov word ptr ds:[v_ds_8d09], ax
    mov word ptr ds:[v_ds_8d07], dx
    jmp near ptr loc_765b
loc_759a:
    mov ax, word ptr ds:[v_ds_8d09]
    mov word ptr [bp-6], ax
    mov di, word ptr ds:[v_ds_8d07]
    mov ax, di
    mov cl, 4
    sar ax, cl
    push ax
    mov ax, word ptr [bp-6]
    pop dx
    add ax, dx
    mov dx, di
    and dx, 0fh
    push dx
    cwd
    mov word ptr ds:[v_ds_8d09], ax
    pop dx
    mov word ptr ds:[v_ds_8d07], dx
    mov word ptr [bp-2], ax
    mov word ptr [bp-4], dx
    mov al, byte ptr ds:[v_ds_456f]
    cbw
    or ax, ax
    jne loc_763c
    mov bx, word ptr [si]
    mov ax, word ptr [bx+6]
    imul word ptr [bx+8]
    mov word ptr [bp-0ah], ax
    xor ax, ax
    push ax
    push ax
    push ax
    push word ptr [bp-0ah]
    call _alloc_pixels
    add sp, 8
    mov word ptr [bp-0ch], dx
    mov word ptr [bp-0eh], ax
    shr word ptr [bp-0ah], 1
    shr word ptr [bp-0ah], 1
    shr word ptr [bp-0ah], 1
    push word ptr [bp-0ah]
    mov bx, word ptr [si]
    mov ax, word ptr [bx]
    xor dx, dx
    or dx, word ptr [bx+2]
    push dx
    cwd
    push ax
    pop ax
    push ax
    push word ptr [bp-0ch]
    push word ptr [bp-0eh]
    push cs
    call convert_plane
    add sp, 0ah
    mov bx, word ptr [si]
    mov ax, word ptr [bp-0ch]
    mov word ptr [bx], ax
    mov ax, word ptr [bp-0eh]
    mov word ptr [bx+2], ax
    push bx
    nop
    push cs
    call copy_planes
    add sp, 2
    push word ptr [bp-0ch]
    push word ptr [bp-0eh]
    call _free_pixels
    add sp, 4
    jmp short loc_7646
loc_763c:
    push word ptr [si]
    nop
    push cs
    call copy_planes
    add sp, 2
loc_7646:
    mov bx, word ptr [si]
    mov ax, word ptr [bp-2]
    mov word ptr [bx], ax
    mov ax, word ptr [bp-4]
    mov word ptr [bx+2], ax
    mov word ptr [bx+4], 0fffeh
    add si, 2
loc_765b:
    cmp word ptr [si], 0
    je loc_7663
    jmp near ptr loc_759a
loc_7663:
    mov ax, word ptr ds:[v_ds_8d09]
    sub ax, word ptr ds:[v_ds_8d05]
    mov word ptr [bp-6], ax
    mov ax, word ptr ds:[v_ds_8d07]
    sub ax, word ptr ds:[v_ds_8d03]
    mov di, ax
    add ax, 0fh
    mov cl, 4
    sar ax, cl
    mov dx, word ptr [bp-6]
    add dx, ax
    mov word ptr ds:[v_ds_8cff], dx
    mov bx, word ptr [bp+6]
    mov bx, word ptr [bx]
    mov ax, word ptr [bx]
    mov word ptr [bp-8], ax
    mov bx, word ptr ds:[v_ds_8cff]
    mov ax, word ptr [bp-8]
    mov es, ax
    mov ah, 4ah
    int 21h
    push word ptr ds:[v_ds_8d0f]
    call _game_free
    add sp, 2
    mov ax, word ptr [bp-6]
    mov cl, 4
    shl ax, cl
    add ax, di
    cwd
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

; 76B9
frame_storage:
    push bp
    mov bp, sp
    mov dx, word ptr [bp+6]
    cmp word ptr ds:[v_ds_8d01], 0
    jne loc_76c9
    jmp near ptr loc_774c
loc_76c9:
    or dx, dx
    jge loc_7726
    mov ax, dx
    neg ax
    mov dx, ax
    mov al, dl
    and al, 3fh
    les bx, dword ptr ds:[v_ds_8d07]
    mov byte ptr es:[bx], al
    inc word ptr ds:[v_ds_8d07]
    mov ax, dx
    and ax, 1c0h
    mov cl, 6
    sar ax, cl
    mov dx, ax
    or dx, dx
    je loc_7710
    mov al, dl
    and al, 3fh
    les bx, dword ptr ds:[v_ds_8d07]
    mov byte ptr es:[bx], al
    inc word ptr ds:[v_ds_8d07]
    jmp short loc_7710
    jmp short loc_7710
loc_7704:
    les bx, dword ptr ds:[v_ds_8d07]
    mov byte ptr es:[bx], 0
    inc word ptr ds:[v_ds_8d07]
loc_7710:
    dec word ptr ds:[v_ds_8d01]
    jne loc_7704
    pop bp
    retf
    jmp short loc_7726
loc_771a:
    les bx, dword ptr ds:[v_ds_8d07]
    mov byte ptr es:[bx], 0
    inc word ptr ds:[v_ds_8d07]
loc_7726:
    mov ax, word ptr ds:[v_ds_8d01]
    dec word ptr ds:[v_ds_8d01]
    or ax, ax
    jne loc_771a
    mov word ptr ds:[v_ds_8d01], 0
    jmp short loc_774c
    pop bp
    retf
    jmp short loc_774c
loc_773d:
    les bx, dword ptr ds:[v_ds_8d07]
    mov byte ptr es:[bx], 7fh
    inc word ptr ds:[v_ds_8d07]
    sub dx, 3fh
loc_774c:
    cmp dx, 3fh
    jg loc_773d
    mov al, 40h
    or al, dl
    les bx, dword ptr ds:[v_ds_8d07]
    mov byte ptr es:[bx], al
    inc word ptr ds:[v_ds_8d07]
    pop bp
    retf

; 7762
frame_layout:
    push bp
    mov bp, sp
    sub sp, 2
    push si
    mov si, word ptr [bp+8]
    mov al, byte ptr [bp+6]
    or al, 0c0h
    les bx, dword ptr ds:[v_ds_8d07]
    mov byte ptr es:[bx], al
    inc word ptr ds:[v_ds_8d07]
    test byte ptr [bp+6], 1
    je loc_778f
    mov al, byte ptr [bp+6]
    mov ah, 0
    mov bx, ax
    mov byte ptr [bx+si], 0
    inc byte ptr [bp+6]
loc_778f:
    cmp byte ptr ds:[v_ds_8cfe], 0fh
    jne loc_77c4
    xor dx, dx
    jmp short loc_77b6
loc_779a:
    mov bx, dx
    mov al, byte ptr [bx+si]
    mov cl, 4
    shl al, cl
    or al, byte ptr [bx+si+1]
    mov byte ptr [bp-1], al
    les bx, dword ptr ds:[v_ds_8d07]
    mov byte ptr es:[bx], al
    inc word ptr ds:[v_ds_8d07]
    add dx, 2
loc_77b6:
    mov al, byte ptr [bp+6]
    mov ah, 0
    cmp ax, dx
    jg loc_779a
    pop si
    mov sp, bp
    pop bp
    retf
loc_77c4:
    xor dx, dx
    jmp short loc_77d8
loc_77c8:
    mov bx, dx
    mov al, byte ptr [bx+si]
    les bx, dword ptr ds:[v_ds_8d07]
    mov byte ptr es:[bx], al
    inc word ptr ds:[v_ds_8d07]
    inc dx
loc_77d8:
    mov al, byte ptr [bp+6]
    mov ah, 0
    cmp ax, dx
    jg loc_77c8
    pop si
    mov sp, bp
    pop bp
    retf

; 77E6
unpack_pixels:
    push bp
    mov bp, sp
    sub sp, 104h
    push si
    push di
    mov di, word ptr [bp+6]
    mov byte ptr [bp-2], 0
    mov byte ptr [bp-3], 0
    jmp near ptr loc_78e6
loc_77fd:
    mov si, di
    mov byte ptr [bp-2], 1
    mov al, byte ptr [si]
    mov byte ptr [bp-1], al
    inc si
    jmp short loc_780e
loc_780b:
    inc byte ptr [bp-2]
loc_780e:
    mov bx, si
    inc si
    mov al, byte ptr [bx]
    cmp al, byte ptr [bp-1]
    je loc_780b
    mov al, byte ptr [bp-2]
    mov ah, 0
    cmp ax, word ptr ds:[v_ds_58a6]
    jge loc_7826
    jmp near ptr loc_78b3
loc_7826:
    mov al, byte ptr [bp-2]
    mov ah, 0
    cmp ax, word ptr [bp+8]
    jle loc_7836
    mov al, byte ptr [bp+8]
    mov byte ptr [bp-2], al
loc_7836:
    cmp byte ptr [bp-3], 0
    je loc_7850
    lea ax, [bp-104h]
    push ax
    mov al, byte ptr [bp-3]
    push ax
    push cs
    call frame_layout
    add sp, 4
    mov byte ptr [bp-3], 0
loc_7850:
    mov al, byte ptr [bp-2]
    mov ah, 0
    sub word ptr [bp+8], ax
    mov al, byte ptr [bp-2]
    mov ah, 0
    add di, ax
    jmp short loc_7883
loc_7861:
    mov al, byte ptr [bp-2]
    add al, 0c1h
    mov byte ptr [bp-2], al
    les bx, dword ptr ds:[v_ds_8d07]
    mov byte ptr es:[bx], 0bfh
    inc word ptr ds:[v_ds_8d07]
    les bx, dword ptr ds:[v_ds_8d07]
    mov al, byte ptr [bp-1]
    mov byte ptr es:[bx], al
    inc word ptr ds:[v_ds_8d07]
loc_7883:
    cmp byte ptr [bp-2], 3fh
    ja loc_7861
    cmp byte ptr [bp-2], 0
    je loc_78ad
    mov al, 80h
    or al, byte ptr [bp-2]
    les bx, dword ptr ds:[v_ds_8d07]
    mov byte ptr es:[bx], al
    inc word ptr ds:[v_ds_8d07]
    les bx, dword ptr ds:[v_ds_8d07]
    mov al, byte ptr [bp-1]
    mov byte ptr es:[bx], al
    inc word ptr ds:[v_ds_8d07]
loc_78ad:
    mov byte ptr [bp-2], 0
    jmp short loc_78cc
loc_78b3:
    dec word ptr [bp+8]
    mov al, byte ptr [bp-3]
    mov ah, 0
    lea dx, [bp-104h]
    add ax, dx
    mov dl, byte ptr [bp-1]
    mov bx, ax
    mov byte ptr [bx], dl
    inc byte ptr [bp-3]
    inc di
loc_78cc:
    cmp byte ptr [bp-3], 3fh
    jne loc_78e6
    lea ax, [bp-104h]
    push ax
    mov al, byte ptr [bp-3]
    push ax
    push cs
    call frame_layout
    add sp, 4
    mov byte ptr [bp-3], 0
loc_78e6:
    cmp word ptr [bp+8], 0
    jle loc_78ef
    jmp near ptr loc_77fd
loc_78ef:
    cmp byte ptr [bp-3], 0
    je loc_7905
    lea ax, [bp-104h]
    push ax
    mov al, byte ptr [bp-3]
    push ax
    push cs
    call frame_layout
    add sp, 4
loc_7905:
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

; 790B
copy_planes:
    push bp
    mov bp, sp
    sub sp, 14eh
    push si
    push di
    mov si, word ptr [bp+6]
    xor di, di
    mov word ptr [bp-6], 0
    mov byte ptr [bp-7], 0ffh
    mov word ptr ds:[v_ds_8d01], 0
    mov word ptr ds:[v_ds_8cff], 0
    mov ax, word ptr [si]
    xor dx, dx
    or dx, word ptr [si+2]
    push dx
    cwd
    mov word ptr ds:[v_ds_8d0d], ax
    pop ax
    mov word ptr ds:[v_ds_8d0b], ax
    cmp byte ptr ds:[v_ds_8cfe], 0fh
    jne loc_798e
    cmp byte ptr ds:[v_ds_456f], 0
    je loc_798e
    mov word ptr [bp-4], 0
    jmp short loc_7984
loc_7953:
    mov word ptr [bp-2], 0
    jmp short loc_7979
loc_795a:
    les bx, dword ptr ds:[v_ds_8d0b]
    mov al, byte ptr es:[bx]
    mov byte ptr [bp-8], al
    inc word ptr ds:[v_ds_8d0b]
    cmp byte ptr [bp-8], 0
    je loc_7976
    cmp al, byte ptr [bp-7]
    jae loc_7976
    mov byte ptr [bp-7], al
loc_7976:
    inc word ptr [bp-2]
loc_7979:
    mov ax, word ptr [si+6]
    cmp ax, word ptr [bp-2]
    jg loc_795a
    inc word ptr [bp-4]
loc_7984:
    mov ax, word ptr [si+8]
    cmp ax, word ptr [bp-4]
    jg loc_7953
    jmp short loc_7992
loc_798e:
    mov byte ptr [bp-7], 1
loc_7992:
    mov ax, word ptr [si]
    xor dx, dx
    or dx, word ptr [si+2]
    push dx
    cwd
    mov word ptr ds:[v_ds_8d0d], ax
    pop ax
    mov word ptr ds:[v_ds_8d0b], ax
    mov ax, word ptr ds:[v_ds_8d09]
    mov dx, word ptr ds:[v_ds_8d07]
    mov word ptr [bp-0ch], ax
    mov word ptr [bp-0eh], dx
    inc word ptr ds:[v_ds_8d07]
    mov word ptr [bp-4], 0
    jmp near ptr loc_7a8a
loc_79bb:
    lea ax, [bp-14eh]
    mov word ptr [bp-0ah], ax
    push word ptr [si+6]
    push word ptr ds:[v_ds_8d0d]
    push word ptr ds:[v_ds_8d0b]
    push ss
    push ax
    call copy_far_bytes
    add sp, 0ah
    mov ax, word ptr [si+6]
    add word ptr ds:[v_ds_8d0b], ax
    mov word ptr [bp-2], 0
    jmp short loc_7a60
loc_79e5:
    mov bx, word ptr [bp-0ah]
    mov al, byte ptr [bx]
    mov byte ptr [bp-8], al
    inc word ptr [bp-0ah]
    cbw
    or ax, ax
    jne loc_7a0c
    or di, di
    je loc_7a07
    push di
    push word ptr ds:[v_ds_8d0f]
    push cs
    call unpack_pixels
    add sp, 4
    xor di, di
loc_7a07:
    inc word ptr [bp-6]
    jmp short loc_7a5d
loc_7a0c:
    mov al, byte ptr [bp-8]
    sub al, byte ptr [bp-7]
    and al, byte ptr ds:[v_ds_8cfe]
    mov byte ptr [bp-8], al
    mov bx, word ptr ds:[v_ds_8d0f]
    mov byte ptr [bx+di], al
    inc di
    cmp word ptr [bp-6], 0
    je loc_7a37
    push word ptr [bp-6]
    push cs
    call frame_storage
    add sp, 2
    mov word ptr [bp-6], 0
    jmp short loc_7a5d
loc_7a37:
    cmp word ptr ds:[v_ds_8d01], 0
    je loc_7a5d
    jmp short loc_7a4c
loc_7a40:
    les bx, dword ptr ds:[v_ds_8d07]
    mov byte ptr es:[bx], 0
    inc word ptr ds:[v_ds_8d07]
loc_7a4c:
    mov ax, word ptr ds:[v_ds_8d01]
    dec word ptr ds:[v_ds_8d01]
    or ax, ax
    jne loc_7a40
    mov word ptr ds:[v_ds_8d01], 0
loc_7a5d:
    inc word ptr [bp-2]
loc_7a60:
    mov ax, word ptr [si+6]
    cmp ax, word ptr [bp-2]
    jle loc_7a6b
    jmp near ptr loc_79e5
loc_7a6b:
    or di, di
    je loc_7a7d
    push di
    push word ptr ds:[v_ds_8d0f]
    push cs
    call unpack_pixels
    add sp, 4
    xor di, di
loc_7a7d:
    mov ax, word ptr [si+6]
    sub word ptr [bp-6], ax
    inc word ptr ds:[v_ds_8d01]
    inc word ptr [bp-4]
loc_7a8a:
    mov ax, word ptr [si+8]
    cmp ax, word ptr [bp-4]
    jle loc_7a95
    jmp near ptr loc_79bb
loc_7a95:
    or di, di
    je loc_7aa5
    push di
    push word ptr ds:[v_ds_8d0f]
    push cs
    call unpack_pixels
    add sp, 4
loc_7aa5:
    xor ax, ax
    push ax
    push cs
    call frame_storage
    add sp, 2
    les bx, dword ptr [bp-0eh]
    mov al, byte ptr [bp-7]
    mov byte ptr es:[bx], al
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

VIDEO_TEXT ends
end
