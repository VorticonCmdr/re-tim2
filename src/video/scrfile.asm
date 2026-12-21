; 0ADD:7ABE. Decode legacy screen resources.
.286
include video.inc

extrn _bank_size:far
extrn _close_bank:far
extrn _close_sound_stream:far
extrn _find_chunk:far
extrn _game_free:far
extrn _game_malloc:far
extrn _is_bank:far
extrn _open_bank:far
extrn _open_sound_stream:far
extrn _read_sound_stream:far
extrn _resource_read:far
extrn _setup_vga:far
extrn expand_nibbles:far
extrn screen_chunky:far
extrn screen_plane:far

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

public _read_legacy_screen

; 7ABE
_read_legacy_screen:
    push bp
    mov bp, sp
    sub sp, 14h
    push si
    push di
    mov word ptr [bp-10h], 140h
    mov word ptr [bp-12h], 0c8h
    call _setup_vga
    mov word ptr [bp-6], 0
    push word ptr [bp+6]
    call _is_bank
    add sp, 2
    or ax, ax
    jne loc_7afe
    mov word ptr [bp-4], 1
    push word ptr [bp+6]
    call _open_bank
    add sp, 2
    mov word ptr [bp+6], ax
    jmp short loc_7b03
loc_7afe:
    mov word ptr [bp-4], 0
loc_7b03:
    xor ax, ax
    push ax
    mov ax, 58a8h
    push ax
    push word ptr [bp+6]
    call _find_chunk
    add sp, 6
    cmp dx, -1
    jne loc_7b1f
    cmp ax, 0ffffh
    je loc_7b4d
loc_7b1f:
    push word ptr [bp+6]
    mov ax, 2
    push ax
    mov ax, 1
    push ax
    lea ax, [bp-10h]
    push ax
    call _resource_read
    add sp, 8
    push word ptr [bp+6]
    mov ax, 2
    push ax
    mov ax, 1
    push ax
    lea ax, [bp-12h]
    push ax
    call _resource_read
    add sp, 8
loc_7b4d:
    xor ax, ax
    push ax
    mov ax, 58b1h
    push ax
    push word ptr [bp+6]
    call _find_chunk
    add sp, 6
    cmp dx, -1
    jne loc_7b6c
    cmp ax, 0ffffh
    jne loc_7b6c
    jmp near ptr loc_7d7a
loc_7b6c:
    push word ptr [bp+6]
    call _bank_size
    add sp, 2
    push dx
    push ax
    mov ax, 58bah
    push ax
    push word ptr [bp+6]
    xor ax, ax
    push ax
    call _open_sound_stream
    add sp, 0ah
    mov word ptr [bp-2], ax
    or ax, ax
    jge loc_7b95
    jmp near ptr loc_7d7a
loc_7b95:
    mov ax, word ptr [bp-10h]
    sar ax, 1
    mov word ptr [bp-14h], ax
    mov cl, 7
    shl ax, cl
    mov word ptr [bp-8], ax
loc_7ba4:
    push word ptr [bp-8]
    call _game_malloc
    add sp, 2
    mov word ptr [bp-0ch], ds
    mov word ptr [bp-0eh], ax
    cmp word ptr [bp-0eh], 0
    jne loc_7bc6
    shr word ptr [bp-8], 1
    mov ax, word ptr [bp-8]
    cmp ax, word ptr [bp-14h]
    jae loc_7ba4
loc_7bc6:
    cmp word ptr [bp-0eh], 0
    jne loc_7bcf
    jmp near ptr loc_7d6f
loc_7bcf:
    xor di, di
    mov ax, word ptr [bp-8]
    xor dx, dx
    div word ptr [bp-14h]
    mov si, ax
    mov ax, word ptr [bp-8]
    mov word ptr [bp-0ah], ax
    cmp si, word ptr [bp-12h]
    jle loc_7c32
    mov si, word ptr [bp-12h]
    jmp short loc_7c32
    jmp short loc_7c32
loc_7bed:
    push word ptr [bp-0ah]
    push word ptr [bp-0ch]
    push word ptr [bp-0eh]
    push word ptr [bp-2]
    call _read_sound_stream
    add sp, 8
    push si
    mov ax, word ptr [bp-14h]
    shl ax, 1
    push ax
    push di
    xor ax, ax
    push ax
    push word ptr [bp-0ch]
    push word ptr [bp-0eh]
    call screen_plane
    add sp, 0ch
    add di, si
    mov ax, di
    add ax, si
    cmp ax, word ptr [bp-12h]
    jle loc_7c32
    mov ax, word ptr [bp-12h]
    sub ax, di
    mov si, ax
    imul word ptr [bp-14h]
    mov word ptr [bp-0ah], ax
loc_7c32:
    cmp di, word ptr [bp-12h]
    jl loc_7bed
    mov word ptr [bp-6], 1
    cmp byte ptr ds:[v_ds_456f], 0
    jne loc_7c46
    jmp near ptr loc_7d64
loc_7c46:
    push word ptr [bp-2]
    call _close_sound_stream
    add sp, 2
    xor ax, ax
    push ax
    mov ax, 58bch
    push ax
    push word ptr [bp+6]
    call _find_chunk
    add sp, 6
    cmp dx, -1
    jne loc_7c6d
    cmp ax, 0ffffh
    je loc_7c74
loc_7c6d:
    mov word ptr [bp-6], 5
    jmp short loc_7c95
loc_7c74:
    xor ax, ax
    push ax
    mov ax, 58c5h
    push ax
    push word ptr [bp+6]
    call _find_chunk
    add sp, 6
    cmp dx, -1
    jne loc_7c90
    cmp ax, 0ffffh
    je loc_7c95
loc_7c90:
    mov word ptr [bp-6], 6
loc_7c95:
    cmp word ptr [bp-6], 5
    jge loc_7c9e
    jmp near ptr loc_7d64
loc_7c9e:
    push word ptr [bp+6]
    call _bank_size
    add sp, 2
    push dx
    push ax
    mov ax, 58ceh
    push ax
    push word ptr [bp+6]
    xor ax, ax
    push ax
    call _open_sound_stream
    add sp, 0ah
    mov word ptr [bp-2], ax
    or ax, ax
    jge loc_7cc7
    jmp near ptr loc_7d64
loc_7cc7:
    xor di, di
    mov ax, word ptr [bp-8]
    xor dx, dx
    div word ptr [bp-14h]
    mov si, ax
    cmp word ptr [bp-6], 6
    jne loc_7cdf
    shr word ptr [bp-8], 1
    shr word ptr [bp-8], 1
loc_7cdf:
    mov ax, word ptr [bp-8]
    mov word ptr [bp-0ah], ax
    cmp si, word ptr [bp-12h]
    jle loc_7d5f
    mov si, word ptr [bp-12h]
    jmp short loc_7d5f
    jmp short loc_7d5f
loc_7cf1:
    push word ptr [bp-0ah]
    push word ptr [bp-0ch]
    push word ptr [bp-0eh]
    push word ptr [bp-2]
    call _read_sound_stream
    add sp, 8
    cmp word ptr [bp-6], 6
    jne loc_7d22
    push word ptr [bp-0ah]
    push word ptr [bp-0ch]
    push word ptr [bp-0eh]
    push word ptr [bp-0ch]
    push word ptr [bp-0eh]
    call expand_nibbles
    add sp, 0ah
loc_7d22:
    push si
    mov ax, word ptr [bp-14h]
    shl ax, 1
    push ax
    push di
    xor ax, ax
    push ax
    push word ptr [bp-0ch]
    push word ptr [bp-0eh]
    call screen_chunky
    add sp, 0ch
    add di, si
    mov ax, di
    add ax, si
    cmp ax, word ptr [bp-12h]
    jle loc_7d5f
    mov ax, word ptr [bp-12h]
    sub ax, di
    mov si, ax
    imul word ptr [bp-14h]
    mov word ptr [bp-0ah], ax
    cmp word ptr [bp-6], 6
    jne loc_7d5f
    shr word ptr [bp-0ah], 1
    shr word ptr [bp-0ah], 1
loc_7d5f:
    cmp di, word ptr [bp-12h]
    jl loc_7cf1
loc_7d64:
    push word ptr [bp-0eh]
    call _game_free
    add sp, 2
loc_7d6f:
    push word ptr [bp-2]
    call _close_sound_stream
    add sp, 2
loc_7d7a:
    cmp word ptr [bp-4], 0
    je loc_7d8b
    push word ptr [bp+6]
    call _close_bank
    add sp, 2
loc_7d8b:
    mov ax, word ptr [bp-6]
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

VIDEO_TEXT ends
end
