; 0ADD:0798. Variable-width LZW dictionary and bit reader.
.286
include video.inc

extrn _far_fill:far
extrn padd@:far

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

extrn put_stream_byte:near
extrn refill_stream:near
public _init_lzw
public _decode_lzw
public read_run_code

; 0798. Method 2. Initialize the first 256 dictionary entries and nine-bit codes.
_init_lzw:
    push bp
    mov bp, sp
    sub sp, 2
    push si
    xor ax, ax
    mov dx, 3aa1h
    push ax
    push dx
    push ax
    push word ptr ds:[v_work_area+2]
    push word ptr ds:[v_work_area]
    call _far_fill
    add sp, 0ah
    mov ax, 9
    mov word ptr ds:[v_lzw_width], ax
    mov cx, ax
    mov ax, 1
    shl ax, cl
    dec ax
    mov word ptr ds:[v_lzw_mask], ax
    mov word ptr [bp-2], 0ffh
    jmp short loc_081b
loc_07cf:
    mov ax, word ptr [bp-2]
    cwd
    shl ax, 1
    rcl dx, 1
    push ax
    push dx
    mov dx, word ptr ds:[v_work_area+2]
    mov ax, word ptr ds:[v_work_area]
    pop cx
    pop bx
    call padd@
    mov bx, ax
    mov es, dx
    mov word ptr es:[bx], 0
    mov ax, word ptr [bp-2]
    cwd
    push ax
    push dx
    mov dx, word ptr ds:[v_work_area+2]
    mov ax, word ptr ds:[v_work_area]
    pop cx
    pop bx
    call padd@
    xor cx, cx
    mov bx, 2720h
    call padd@
    mov bl, byte ptr [bp-2]
    mov es, dx
    db 87h, 0d8h       ; xchg ax, bx (two-byte form)
    mov byte ptr es:[bx], al
    dec word ptr [bp-2]
loc_081b:
    cmp word ptr [bp-2], 0
    jge loc_07cf
    mov word ptr ds:[v_lzw_next], 101h
    mov word ptr ds:[v_lzw_clear], 0
    mov byte ptr ds:[v_lzw_first_code], 1
    mov byte ptr ds:[v_lzw_pending], 0
    mov word ptr ds:[v_lzw_bit_index], 0
    mov word ptr ds:[v_lzw_bits], 0
    mov dx, word ptr ds:[v_work_area+2]
    mov ax, word ptr ds:[v_work_area]
    xor cx, cx
    mov bx, 3720h
    call padd@
    mov word ptr ds:[v_ds_81de], dx
    mov word ptr ds:[v_ds_81dc], ax
    pop si
    mov sp, bp
    pop bp
    ret

; 0860
lzw_noop:
    push bp
    mov bp, sp
    pop bp
    ret

; 0865
lzw_done:
    push bp
    mov bp, sp
    pop bp
    ret

lzw_reset:
    mov byte ptr ds:[v_lzw_first_code], 0
    mov bp, es
    call next_lzw_code
    mov word ptr ds:[v_lzw_previous], ax
    mov word ptr ds:[v_lzw_first], ax
    push ax
    call put_stream_byte
    add sp, 2
    mov es, bp
    jmp short loc_08c7
    nop

; 0886. Resume any partial output before fetching another dictionary code.
_decode_lzw:
    push bp
    push si
    push di
    mov ax, word ptr ds:[v_work_area+2]
    add ax, 372h
    mov es, ax
    cmp byte ptr ds:[v_lzw_pending], 0
    je loc_08c0
    mov cx, word ptr ds:[v_bytes_left]
    inc cx
    mov bp, es
    les di, dword ptr ds:[v_stream_dest]
    mov al, byte ptr ds:[v_dest_flags]
    mov si, word ptr ds:[v_ds_42bf]
    mov byte ptr ds:[v_lzw_pending], 0
    mov dx, ds
    mov ds, bp
    mov bx, 2
    test al, 40h
    je loc_08bd
    jmp near ptr loc_09c4
loc_08bd:
    jmp near ptr loc_0a17
loc_08c0:
    cmp byte ptr ds:[v_lzw_first_code], 0
    jne lzw_reset
loc_08c7:
    mov bp, es
    call next_lzw_code
    mov es, bp
    cmp ax, 0
    jl loc_08f8
    cmp ax, 100h
    jne loc_08fc
    mov bp, es
    les di, dword ptr ds:[v_work_area]
    mov ax, di
    mov cx, 100h
    rep stosw
    inc ax
    mov word ptr ds:[v_lzw_clear], ax
    xchg ah, al
    mov word ptr ds:[v_lzw_next], ax
    call next_lzw_code
    mov es, bp
    cmp ax, 0
    jge loc_08fc
loc_08f8:
    pop di
    pop si
    pop bp
    ret
loc_08fc:
    sub di, di
    mov si, ax
    mov word ptr ds:[v_lzw_code], ax
    cmp ax, word ptr ds:[v_lzw_next]
    jl loc_0911
    mov ax, word ptr ds:[v_lzw_first]
    stosb
    mov si, word ptr ds:[v_lzw_previous]
loc_0911:
    mov dx, ds
    mov ax, word ptr ds:[v_work_area+2]
    mov ds, ax
    mov cx, 100h
    mov bx, 2720h
loc_091e:
    cmp si, cx
    jl loc_0999
    mov al, byte ptr [bx+si]
    stosb
    shl si, 1
    mov si, word ptr [si]
    cmp si, cx
    jl loc_0999
    mov al, byte ptr [bx+si]
    stosb
    shl si, 1
    mov si, word ptr [si]
    cmp si, cx
    jl loc_0999
    mov al, byte ptr [bx+si]
    stosb
    shl si, 1
    mov si, word ptr [si]
    cmp si, cx
    jl loc_0999
    mov al, byte ptr [bx+si]
    stosb
    shl si, 1
    mov si, word ptr [si]
    cmp si, cx
    jl loc_0999
    mov al, byte ptr [bx+si]
    stosb
    shl si, 1
    mov si, word ptr [si]
    cmp si, cx
    jl loc_0999
    mov al, byte ptr [bx+si]
    stosb
    shl si, 1
    mov si, word ptr [si]
    cmp si, cx
    jl loc_0999
    mov al, byte ptr [bx+si]
    stosb
    shl si, 1
    mov si, word ptr [si]
    cmp si, cx
    jl loc_0999
    mov al, byte ptr [bx+si]
    stosb
    shl si, 1
    mov si, word ptr [si]
    cmp si, cx
    jl loc_0999
    mov al, byte ptr [bx+si]
    stosb
    shl si, 1
    mov si, word ptr [si]
    cmp si, cx
    jl loc_0999
    mov al, byte ptr [bx+si]
    stosb
    shl si, 1
    mov si, word ptr [si]
    cmp si, cx
    jl loc_0999
    mov al, byte ptr [bx+si]
    stosb
    shl si, 1
    mov si, word ptr [si]
    jmp short loc_091e
loc_0999:
    mov al, byte ptr [bx+si]
    stosb
    mov ds, dx
    mov ah, 0
    mov word ptr ds:[v_lzw_first], ax
    mov cx, word ptr ds:[v_bytes_left]
    inc cx
    mov si, di
    dec si
    mov bp, es
    les di, dword ptr ds:[v_stream_dest]
    mov al, byte ptr ds:[v_dest_flags]
    mov dx, ds
    mov ds, bp
    mov bx, 2
    test al, 40h
    je loc_0a12
loc_09bf:
    lodsb
    dec cx
    je loc_0a1d
    stosb
loc_09c4:
    sub si, bx
    jl loc_0a46
    lodsb
    dec cx
    je loc_0a1d
    stosb
    sub si, bx
    jl loc_0a46
    lodsb
    dec cx
    je loc_0a1d
    stosb
    sub si, bx
    jl loc_0a46
    lodsb
    dec cx
    je loc_0a1d
    stosb
    sub si, bx
    jl loc_0a46
    lodsb
    dec cx
    je loc_0a1d
    stosb
    sub si, bx
    jl loc_0a46
    lodsb
    dec cx
    je loc_0a1d
    stosb
    sub si, bx
    jl loc_0a46
    lodsb
    dec cx
    je loc_0a1d
    stosb
    sub si, bx
    jl loc_0a46
    lodsb
    dec cx
    je loc_0a1d
    stosb
    sub si, bx
    jl loc_0a46
    lodsb
    dec cx
    je loc_0a1d
    stosb
    sub si, bx
    jl loc_0a46
    jmp short loc_09bf
loc_0a12:
    lodsb
    dec cx
    je loc_0a1d
    inc di
loc_0a17:
    sub si, bx
    jl loc_0a46
    jmp short loc_0a12
loc_0a1d:
    mov ds, dx
    mov word ptr ds:[v_stream_dest], di
    mov word ptr ds:[v_ds_42bf], si
    mov si, word ptr ds:[v_active_stream]
    mov bl, byte ptr [si+1ah]
    inc word ptr [si+1ah]
    sub bh, bh
    mov si, word ptr ds:[v_stream_buffer]
    mov byte ptr [bx+si], al
    sub ax, ax
    mov word ptr ds:[v_bytes_left], ax
    inc ax
    mov byte ptr ds:[v_lzw_pending], al
    pop di
    pop si
    pop bp
    ret
loc_0a46:
    mov ax, ds
    mov es, ax
    mov ds, dx
    dec cx
    mov word ptr ds:[v_bytes_left], cx
    mov word ptr ds:[v_stream_dest], di
    mov ax, word ptr ds:[v_lzw_next]
    cmp ax, 1000h
    jge loc_0a80
    mov di, ax
    shl di, 1
    mov ax, word ptr ds:[v_lzw_previous]
    mov bx, es
    mov bp, es
    sub bx, 372h
    mov es, bx
    stosw
    shr di, 1
    mov ax, di
    mov word ptr ds:[v_lzw_next], ax
    add di, 271fh
    mov ax, word ptr ds:[v_lzw_first]
    stosb
    mov es, bp
loc_0a80:
    mov ax, word ptr ds:[v_lzw_code]
    mov word ptr ds:[v_lzw_previous], ax
    jmp near ptr loc_08c7

; 0A89
next_lzw_code:
    mov ax, word ptr ds:[v_lzw_next]
    cmp ax, word ptr ds:[v_lzw_mask]
    jg loc_0aec
    cmp word ptr ds:[v_lzw_clear], 0
    jne loc_0b0d
    mov ax, word ptr ds:[v_lzw_bit_index]
    cmp ax, word ptr ds:[v_lzw_bits]
    jge loc_0b1f
loc_0aa2:
    mov si, 42aah
    mov bx, word ptr ds:[v_lzw_width]
    mov ch, al
    mov dx, ax
    add ax, bx
    mov word ptr ds:[v_lzw_bit_index], ax
    shr dx, 1
    shr dx, 1
    shr dx, 1
    add si, dx
    and ch, 7
    lodsb
    mov cl, ch
    shr ax, cl
    mov dx, ax
    sub ch, 8
    neg ch
    sub bl, ch
    cmp bl, 8
    jl loc_0add
    lodsb
    mov cl, ch
    shl ax, cl
    or dx, ax
    add ch, 8
    sub bl, 8
loc_0add:
    sub ax, ax
    mov al, byte ptr [bx+v_ds_42b6]
    and al, byte ptr [si]
    mov cl, ch
    shl ax, cl
    or ax, dx
    ret
loc_0aec:
    mov cx, word ptr ds:[v_lzw_width]
    inc cx
    mov word ptr ds:[v_lzw_width], cx
    mov ax, 1000h
    cmp cl, 0ch
    je loc_0b03
    mov ax, 1
    shl ax, cl
    dec ax
loc_0b03:
    mov word ptr ds:[v_lzw_mask], ax
    cmp word ptr ds:[v_lzw_clear], 0
    je loc_0b1f
loc_0b0d:
    mov ax, 9
    mov word ptr ds:[v_lzw_width], ax
    mov ax, 1ffh
    mov word ptr ds:[v_lzw_mask], ax
    mov word ptr ds:[v_lzw_clear], 0
loc_0b1f:
    mov si, word ptr ds:[v_lzw_width]
    push si
    mov ax, 42aah
    push ax
    call refill_stream
    add sp, 4
    sub bx, bx
    cmp ax, bx
    jle loc_0b49
    mov word ptr ds:[v_lzw_bit_index], bx
    shl ax, 1
    shl ax, 1
    shl ax, 1
    dec si
    sub ax, si
    mov word ptr ds:[v_lzw_bits], ax
    mov ax, bx
    jmp near ptr loc_0aa2
loc_0b49:
    mov word ptr ds:[v_lzw_bits], ax
    mov ax, 0ffffh
    ret

; 0B50
read_run_code:
    push bp
    push si
    push di
    sub cx, cx
    mov bx, cx
    mov si, word ptr ds:[v_active_stream]
    mov cl, byte ptr [si+1ah]
    mov ax, word ptr ds:[v_stream_buffer]
    add ax, cx
    mov word ptr ds:[v_ds_42c2], ax
    mov ax, word ptr [si+0eh]
    mov dx, word ptr [si+10h]
    sub ax, word ptr [si+0ah]
    sbb dx, word ptr [si+0ch]
    mov bp, 0ffffh
    jne loc_0b79
    mov bp, ax
loc_0b79:
    les di, dword ptr ds:[v_stream_dest]
    mov dx, word ptr ds:[v_bytes_left]
    mov al, byte ptr ds:[v_dest_flags]
    lds si, dword ptr ds:[v_stream_src]
    test al, 40h
    je loc_0bd9
loc_0b8c:
    sub cx, cx
    cmp bx, bp
    je loc_0bd4
    lodsb
    shl al, 1
    jae loc_0bb7
    shr al, 1
    mov cl, al
    lodsb
    add bx, 2
    sub dx, cx
    jb loc_0bf0
    mov ah, al
    test di, 1
    je loc_0bad
    stosb
    dec cx
loc_0bad:
    shr cx, 1
    rep stosw
    rcl cx, 1
    rep stosb
    jmp short loc_0b8c
loc_0bb7:
    shr al, 1
    mov cl, al
    add bx, cx
    inc bx
    sub dx, cx
    jb loc_0c2d
    test di, 1
    je loc_0bca
    movsb
    dec cx
loc_0bca:
    shr cx, 1
    rep movsw
    rcl cx, 1
    rep movsb
    jmp short loc_0b8c
loc_0bd4:
    mov bp, cx
    jmp short loc_0c04
    nop
loc_0bd9:
    sub cx, cx
    cmp bx, bp
    je loc_0bd4
    lodsb
    shl al, 1
    jae loc_0c20
    shr al, 1
    mov cl, al
    lodsb
    add bx, 2
    sub dx, cx
    jae loc_0bd9
loc_0bf0:
    add dx, cx
    mov bp, ss
    mov es, bp
    mov word ptr ss:[v_stream_dest], di
    mov di, word ptr ss:[v_ds_42c2]
    mov bp, cx
    rep stosb
loc_0c04:
    mov ax, ss
    mov ds, ax
    mov si, word ptr ds:[v_active_stream]
    mov ax, bp
    add byte ptr [si+1ah], al
    mov word ptr ds:[v_bytes_left], dx
    add word ptr [si+0ah], bx
    adc word ptr [si+0ch], 0
    pop di
    pop si
    pop bp
    ret
loc_0c20:
    shr al, 1
    mov cl, al
    add bx, cx
    inc bx
    add si, cx
    sub dx, cx
    jae loc_0bd9
loc_0c2d:
    add dx, cx
    mov bp, ss
    mov es, bp
    mov word ptr ss:[v_stream_dest], di
    mov di, word ptr ss:[v_ds_42c2]
    mov bp, cx
    rep movsb
    jmp short loc_0c04

VIDEO_TEXT ends
end
