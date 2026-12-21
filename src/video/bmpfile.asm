; 0ADD:7D94. Bitmap headers, frame data and packed nibble expansion.
.286
include video.inc

extrn _alloc_pixels:far
extrn _bank_size:far
extrn _close_bank:far
extrn _close_sound_stream:far
extrn _find_chunk:far
extrn _free_pixels:far
extrn _game_calloc:far
extrn _game_free:far
extrn _game_malloc:far
extrn _is_bank:far
extrn _open_bank:far
extrn _open_sound_stream:far
extrn _read_sound_stream:far
extrn _resource_read:far
extrn _sound_stream_size:far
extrn f_psba@:far
extrn normalize_pointer:far
extrn pada@:far
extrn pcmp@:far

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

public _read_headers
public _read_legacy_frames
public _release_frames
public expand_nibbles

; 7D94
_read_headers:
    push bp
    mov bp, sp
    sub sp, 0ch
    push si
    push di
    mov si, word ptr [bp+8]
    mov word ptr [bp-0ch], 0
    mov bx, word ptr [bp+0ah]
    mov word ptr [bx], 0
    xor ax, ax
    push ax
    mov ax, 58d0h
    push ax
    push word ptr [bp+6]
    call _find_chunk
    add sp, 6
    cmp dx, -1
    jne loc_7dcf
    cmp ax, 0ffffh
    jne loc_7dcf
    xor ax, ax
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
loc_7dcf:
    push word ptr [bp+6]
    mov ax, 1
    push ax
    mov ax, 2
    push ax
    push si
    call _resource_read
    add sp, 8
    cmp ax, 1
    je loc_7df0
    xor ax, ax
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
loc_7df0:
    mov ax, 1
    push ax
    mov ax, word ptr [si]
    inc ax
    shl ax, 1
    push ax
    call _game_calloc
    add sp, 4
    mov bx, word ptr [bp+0ah]
    mov word ptr [bx], ax
    or ax, ax
    jne loc_7e0e
    jmp near ptr loc_7f0e
loc_7e0e:
    push word ptr [si]
    mov ax, 0ah
    push ax
    call _game_calloc
    add sp, 4
    mov bx, word ptr [bp+0ah]
    mov bx, word ptr [bx]
    mov word ptr [bx], ax
    or ax, ax
    jne loc_7e2a
    jmp near ptr loc_7f0e
loc_7e2a:
    push word ptr [bp+6]
    call _bank_size
    add sp, 2
    add ax, 0fffeh
    adc dx, -1
    push ax
    mov ax, word ptr [si]
    shl ax, 1
    shl ax, 1
    push dx
    cwd
    pop bx
    cmp bx, dx
    pop dx
    jg loc_7e57
    jl loc_7e50
    cmp dx, ax
    jae loc_7e57
loc_7e50:
    mov word ptr [bp-8], 1
    jmp short loc_7e5c
loc_7e57:
    mov ax, word ptr [si]
    mov word ptr [bp-8], ax
loc_7e5c:
    mov ax, word ptr [bp-8]
    shl ax, 1
    shl ax, 1
    push ax
    call _game_malloc
    add sp, 2
    mov word ptr [bp-0ch], ax
    or ax, ax
    jne loc_7e76
    jmp near ptr loc_7f0e
loc_7e76:
    push word ptr [bp+6]
    mov ax, 1
    push ax
    mov ax, word ptr [bp-8]
    shl ax, 1
    shl ax, 1
    push ax
    push word ptr [bp-0ch]
    call _resource_read
    add sp, 8
    cmp ax, 1
    jne loc_7f0e
    mov ax, word ptr [bp-0ch]
    mov word ptr [bp-2], ax
    mov ax, word ptr [bp-8]
    shl ax, 1
    mov dx, word ptr [bp-0ch]
    add dx, ax
    mov word ptr [bp-4], dx
    mov bx, word ptr [bp+0ah]
    mov bx, word ptr [bx]
    mov di, word ptr [bx]
    mov bx, word ptr [bp+0ah]
    mov ax, word ptr [bx]
    mov word ptr [bp-0ah], ax
    mov word ptr [bp-6], 0
    jmp short loc_7eec
loc_7ebe:
    mov bx, word ptr [bp-0ah]
    mov word ptr [bx], di
    mov bx, word ptr [bp-2]
    mov ax, word ptr [bx]
    mov word ptr [di+6], ax
    mov bx, word ptr [bp-4]
    mov ax, word ptr [bx]
    mov word ptr [di+8], ax
    mov ax, word ptr [si]
    cmp ax, word ptr [bp-8]
    jne loc_7ee2
    add word ptr [bp-2], 2
    add word ptr [bp-4], 2
loc_7ee2:
    add di, 0ah
    add word ptr [bp-0ah], 2
    inc word ptr [bp-6]
loc_7eec:
    mov ax, word ptr [si]
    cmp ax, word ptr [bp-6]
    jg loc_7ebe
    mov bx, word ptr [bp-0ah]
    mov word ptr [bx], 0
    push word ptr [bp-0ch]
    call _game_free
    add sp, 2
    mov ax, 1
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
loc_7f0e:
    cmp word ptr [bp-0ch], 0
    je loc_7f1f
    push word ptr [bp-0ch]
    call _game_free
    add sp, 2
loc_7f1f:
    mov bx, word ptr [bp+0ah]
    cmp word ptr [bx], 0
    je loc_7f4a
    mov bx, word ptr [bx]
    cmp word ptr [bx], 0
    je loc_7f3d
    mov bx, word ptr [bp+0ah]
    mov bx, word ptr [bx]
    push word ptr [bx]
    call _game_free
    add sp, 2
loc_7f3d:
    mov bx, word ptr [bp+0ah]
    push word ptr [bx]
    call _game_free
    add sp, 2
loc_7f4a:
    xor ax, ax
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

; 7F52
_read_legacy_frames:
    push bp
    mov bp, sp
    sub sp, 1eh
    push si
    push di
    mov si, word ptr [bp+6]
    mov word ptr [bp-1ah], 0
    mov word ptr [bp-18h], 0
    mov word ptr [bp-2], 0
    xor ax, ax
    xor dx, dx
    mov word ptr [bp-4], ax
    mov word ptr [bp-6], dx
    mov word ptr [bp-0ch], ax
    mov word ptr [bp-0eh], dx
    mov word ptr [bp-10h], 0
    xor di, di
    push si
    call _is_bank
    add sp, 2
    or ax, ax
    jne loc_7fa7
    mov word ptr [bp-18h], 1
    push si
    call _open_bank
    add sp, 2
    mov si, ax
    or ax, ax
    jae loc_7fa7
    jmp near ptr loc_8259
loc_7fa7:
    lea ax, [bp-2]
    push ax
    lea ax, [bp-12h]
    push ax
    push si
    push cs
    call _read_headers
    add sp, 6
    or ax, ax
    jne loc_7fbe
    jmp near ptr loc_8259
loc_7fbe:
    lea ax, [bp-16h]
    push ax
    push word ptr [bp-2]
    call dword ptr ds:[v_frame_bytes]
    add sp, 4
    mov word ptr [bp-1ch], dx
    mov word ptr [bp-1eh], ax
    xor ax, ax
    push ax
    push ax
    push word ptr [bp-1ch]
    push word ptr [bp-1eh]
    call _alloc_pixels
    add sp, 8
    mov word ptr [bp-4], dx
    mov word ptr [bp-6], ax
    or ax, dx
    jne loc_7ff1
    jmp near ptr loc_8259
loc_7ff1:
    cmp word ptr [bp-16h], 0
    je loc_8016
    xor ax, ax
    push ax
    push ax
    mov ax, word ptr [bp-16h]
    cwd
    push dx
    push ax
    call _alloc_pixels
    add sp, 8
    mov word ptr [bp-0ch], dx
    mov word ptr [bp-0eh], ax
    or ax, dx
    jne loc_8016
    jmp near ptr loc_8259
loc_8016:
    mov ax, word ptr ds:[214h]
    or ax, word ptr ds:[216h]
    jne loc_807e
    mov ax, 3cc4h
    push ax
    call _game_malloc
    add sp, 2
    mov word ptr [bp-10h], ax
    or ax, ax
    je loc_807e
    push ax
    call _game_free
    add sp, 2
    mov ax, 3ac4h
    push ax
    call _game_malloc
    add sp, 2
    mov word ptr [bp-10h], ax
    or ax, ax
    je loc_807e
    mov word ptr ds:[216h], ds
    mov word ptr ds:[214h], ax
    xor cx, cx
    mov bx, 10h
    mov dx, ds
    mov ax, 214h
    call pada@
    mov ax, word ptr ds:[214h]
    and ax, 0fff0h
    push word ptr ds:[216h]
    push ax
    call normalize_pointer
    add sp, 4
    mov word ptr ds:[216h], dx
    mov word ptr ds:[214h], ax
loc_807e:
    xor ax, ax
    push ax
    mov ax, 58d9h
    push ax
    push si
    call _find_chunk
    add sp, 6
    cmp dx, -1
    jne loc_809b
    cmp ax, 0ffffh
    jne loc_809b
    jmp near ptr loc_8259
loc_809b:
    push si
    call _bank_size
    add sp, 2
    push dx
    push ax
    mov ax, 58e2h
    push ax
    push si
    xor ax, ax
    push ax
    call _open_sound_stream
    add sp, 0ah
    mov di, ax
    or ax, ax
    jge loc_80bf
    jmp near ptr loc_8259
loc_80bf:
    mov ax, word ptr [bp-4]
    mov dx, word ptr [bp-6]
    mov word ptr [bp-8], ax
    mov word ptr [bp-0ah], dx
    jmp short loc_80dc
loc_80cd:
    xor cx, cx
    mov bx, 7fffh
    mov dx, ss
    lea ax, [bp-0ah]
    call pada@
loc_80dc:
    mov ax, 7fffh
    push ax
    push word ptr [bp-8]
    push word ptr [bp-0ah]
    push di
    call _read_sound_stream
    add sp, 8
    cmp ax, 7fffh
    je loc_80cd
    push word ptr [bp-1ch]
    push word ptr [bp-1eh]
    push word ptr [bp-0ch]
    push word ptr [bp-0eh]
    push di
    call _sound_stream_size
    add sp, 2
    push dx
    push ax
    push word ptr [bp-4]
    push word ptr [bp-6]
    push word ptr [bp-2]
    call dword ptr ds:[v_ds_503e]
    add sp, 12h
    push di
    call _close_sound_stream
    add sp, 2
    mov word ptr [bp-1ah], 1
    cmp byte ptr ds:[v_ds_456f], 0
    jne loc_8133
    jmp near ptr loc_8259
loc_8133:
    xor ax, ax
    push ax
    mov ax, 58e4h
    push ax
    push si
    call _find_chunk
    add sp, 6
    cmp dx, -1
    jne loc_814d
    cmp ax, 0ffffh
    je loc_8154
loc_814d:
    mov word ptr [bp-1ah], 5
    jmp short loc_8173
loc_8154:
    xor ax, ax
    push ax
    mov ax, 58edh
    push ax
    push si
    call _find_chunk
    add sp, 6
    cmp dx, -1
    jne loc_816e
    cmp ax, 0ffffh
    je loc_8173
loc_816e:
    mov word ptr [bp-1ah], 6
loc_8173:
    cmp word ptr [bp-1ah], 5
    jge loc_817c
    jmp near ptr loc_8259
loc_817c:
    push si
    call _bank_size
    add sp, 2
    push dx
    push ax
    mov ax, 58f6h
    push ax
    push si
    xor ax, ax
    push ax
    call _open_sound_stream
    add sp, 0ah
    mov di, ax
    or ax, ax
    jge loc_81a0
    jmp near ptr loc_8259
loc_81a0:
    mov word ptr [bp-1ch], 0
    mov word ptr [bp-1eh], 7fffh
    jmp short loc_81bc
loc_81ac:
    mov ax, word ptr [bp-1ch]
    mov dx, word ptr [bp-1eh]
    sar ax, 1
    rcr dx, 1
    mov word ptr [bp-1ch], ax
    mov word ptr [bp-1eh], dx
loc_81bc:
    xor ax, ax
    push ax
    push ax
    push word ptr [bp-1ch]
    push word ptr [bp-1eh]
    call _alloc_pixels
    add sp, 8
    mov word ptr [bp-0ch], dx
    mov word ptr [bp-0eh], ax
    or ax, dx
    je loc_81ac
    mov ax, word ptr [bp-4]
    mov dx, word ptr [bp-6]
    mov word ptr [bp-8], ax
    mov word ptr [bp-0ah], dx
    jmp short loc_8237
loc_81e6:
    cmp word ptr [bp-1ah], 6
    jne loc_8209
    push word ptr [bp-14h]
    push word ptr [bp-0ch]
    push word ptr [bp-0eh]
    push word ptr [bp-0ch]
    push word ptr [bp-0eh]
    nop
    push cs
    call expand_nibbles
    add sp, 0ah
    shl word ptr [bp-14h], 1
    shl word ptr [bp-14h], 1
loc_8209:
    push word ptr [bp-14h]
    push word ptr [bp-8]
    push word ptr [bp-0ah]
    push word ptr [bp-0ch]
    push word ptr [bp-0eh]
    call dword ptr ds:[v_ds_5042]
    add sp, 0ah
    mov ax, word ptr [bp-1ch]
    mov bx, word ptr [bp-1eh]
    shl bx, 1
    rcl ax, 1
    mov dx, ss
    push bx
    push ax
    lea ax, [bp-0ah]
    pop cx
    pop bx
    call pada@
loc_8237:
    push word ptr [bp-1eh]
    push word ptr [bp-0ch]
    push word ptr [bp-0eh]
    push di
    call _read_sound_stream
    add sp, 8
    mov word ptr [bp-14h], ax
    or ax, ax
    jg loc_81e6
    push di
    call _close_sound_stream
    add sp, 2
loc_8259:
    xor cx, cx
    xor bx, bx
    mov dx, word ptr [bp-0ch]
    mov ax, word ptr [bp-0eh]
    call pcmp@
    je loc_8278
    push word ptr [bp-0ch]
    push word ptr [bp-0eh]
    call _free_pixels
    add sp, 4
loc_8278:
    cmp word ptr [bp-10h], 0
    je loc_8295
    push word ptr [bp-10h]
    call _game_free
    add sp, 2
    mov word ptr ds:[216h], 0
    mov word ptr ds:[214h], 0
loc_8295:
    cmp word ptr [bp-1ah], 0
    jne loc_82d7
    xor cx, cx
    xor bx, bx
    mov dx, word ptr [bp-4]
    mov ax, word ptr [bp-6]
    call pcmp@
    je loc_82ba
    push word ptr [bp-4]
    push word ptr [bp-6]
    call _free_pixels
    add sp, 4
loc_82ba:
    or di, di
    je loc_82c7
    push di
    call _close_sound_stream
    add sp, 2
loc_82c7:
    push word ptr [bp-2]
    nop
    push cs
    call frame_count
    add sp, 2
    mov word ptr [bp-2], 0
loc_82d7:
    cmp word ptr [bp-18h], 0
    je loc_82e6
    push si
    call _close_bank
    add sp, 2
loc_82e6:
    mov ax, word ptr [bp-2]
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

; 82EF
frame_count:
    push bp
    mov bp, sp
    push si
    mov si, word ptr [bp+6]
    cmp word ptr [si], 0
    je loc_8305
    push word ptr [si]
    call _game_free
    add sp, 2
loc_8305:
    or si, si
    je loc_8312
    push si
    call _game_free
    add sp, 2
loc_8312:
    pop si
    pop bp
    retf

; 8315
_release_frames:
    push bp
    mov bp, sp
    push si
    push di
    mov si, word ptr [bp+6]
    or si, si
    je loc_8340
    mov di, word ptr [si]
    mov ax, word ptr [di]
    cwd
    xor dx, dx
    add dx, word ptr [di+2]
    adc ax, 0
    push ax
    push dx
    call _free_pixels
    add sp, 4
    push si
    push cs
    call frame_count
    add sp, 2
loc_8340:
    pop di
    pop si
    pop bp
    retf

; 8344
frame_info:
    push bp
    mov bp, sp
    mov cx, word ptr [bp+6]
    xor dx, dx
    or cx, cx
    je loc_8360
    jmp short loc_8353
loc_8352:
    inc dx
loc_8353:
    mov ax, dx
    shl ax, 1
    mov bx, cx
    add bx, ax
    cmp word ptr [bx], 0
    jne loc_8352
loc_8360:
    mov ax, dx
    pop bp
    retf

; 8364. Split packed pixels into the two destination nibbles.
expand_nibbles:
    push bp
    mov bp, sp
    sub sp, 2
    push si
    push di
    mov di, word ptr [bp+0eh]
    mov bx, di
    dec bx
    xor cx, cx
    mov dx, ss
    lea ax, [bp+6]
    call pada@
    mov bx, di
    shl bx, 1
    shl bx, 1
    dec bx
    xor cx, cx
    mov dx, ss
    lea ax, [bp+0ah]
    call pada@
    jmp short loc_83f7
loc_8393:
    les bx, dword ptr [bp+6]
    mov al, byte ptr es:[bx]
    mov byte ptr [bp-1], al
    xor cx, cx
    mov bx, 1
    mov dx, ss
    lea ax, [bp+6]
    call f_psba@
    mov si, 1
    jmp short loc_83f1
loc_83b0:
    test si, 0aah
    je loc_83db
    mov al, byte ptr [bp-1]
    cbw
    test ax, si
    je loc_83c2
    mov al, 10h
    jmp short loc_83c4
loc_83c2:
    mov al, 0
loc_83c4:
    les bx, dword ptr [bp+0ah]
    or byte ptr es:[bx], al
    xor cx, cx
    mov bx, 1
    mov dx, ss
    lea ax, [bp+0ah]
    call f_psba@
    jmp short loc_83ef
loc_83db:
    mov al, byte ptr [bp-1]
    cbw
    test ax, si
    je loc_83e7
    mov al, 1
    jmp short loc_83e9
loc_83e7:
    mov al, 0
loc_83e9:
    les bx, dword ptr [bp+0ah]
    mov byte ptr es:[bx], al
loc_83ef:
    shl si, 1
loc_83f1:
    test si, 0ffh
    jne loc_83b0
loc_83f7:
    mov ax, di
    dec di
    or ax, ax
    jne loc_8393
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

VIDEO_TEXT ends
end
