; 0ADD:0C43. Open, close, read and seek compressed streams.
.286
include video.inc

extrn _read_byte:far
extrn _resource_read:far
extrn _resource_seek:far
extrn _resource_tell:far
extrn _resource_write:far
extrn _write_byte:far
extrn copy_far_bytes:far
extrn normalize_pointer:far
extrn pada@:far
extrn padd@:far
extrn pina@:far

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

extrn decode_bytes:near
extrn init_stream:near
extrn mode_has_read:near
extrn release_stream:near
extrn reserve_stream:near
extrn select_stream:near
public _open_sound_stream
public _close_sound_stream
public _read_sound_stream
public _sound_stream_size
public _seek_sound_stream

; 0C43. Save the initial position. A method byte and a 32-bit size precede the data.
_open_sound_stream:
    push bp
    mov bp, sp
    sub sp, 6
    push si
    push di
    mov si, word ptr [bp+6]
    mov di, word ptr [bp+8]
    push word ptr [bp+0ah]
    call reserve_stream
    add sp, 2
    mov word ptr [bp-2], ax
    cmp ax, 0ffffh
    jne loc_0c6b
    mov ax, 0ffffh
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
loc_0c6b:
    mov bx, word ptr ds:[v_active_stream]
    mov word ptr [bx+6], di
    push di
    call _resource_tell
    add sp, 2
    mov bx, word ptr ds:[v_active_stream]
    mov word ptr [bx+1eh], dx
    mov word ptr [bx+1ch], ax
    mov word ptr [bx+0ch], 0
    mov word ptr [bx+0ah], 5
    push word ptr [bp+0ah]
    call mode_has_read
    add sp, 2
    or ax, ax
    jne loc_0c9f
    jmp near ptr loc_0d35
loc_0c9f:
    push word ptr [bp+0ah]
    push di
    call _read_byte
    add sp, 2
    mov bx, word ptr ds:[v_active_stream]
    mov byte ptr [bx+20h], al
    mov ah, 0
    mov si, ax
    push ax
    call init_stream
    add sp, 4
    cmp ax, 0ffffh
    jne loc_0ce6
    mov ax, 1
    push ax
    mov ax, 0ffffh
    mov dx, 0ffffh
    push ax
    push dx
    push di
    call _resource_seek
    add sp, 8
    push word ptr [bp-2]
    call release_stream
    add sp, 2
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
loc_0ce6:
    mov bx, word ptr ds:[v_active_stream]
    mov ax, word ptr [bp+0eh]
    mov dx, word ptr [bp+0ch]
    mov word ptr [bx+10h], ax
    mov word ptr [bx+0eh], dx
    push di
    mov ax, 4
    push ax
    mov ax, 1
    push ax
    mov ax, word ptr ds:[v_active_stream]
    add ax, 12h
    push ax
    call _resource_read
    add sp, 8
    mov ax, si
    mov dx, 0eh
    imul dx
    mov bx, ax
    cmp word ptr [bx+v_init_read], 0
    je loc_0d2b
    mov ax, si
    mov dx, 0eh
    imul dx
    mov bx, ax
    call word ptr [bx+v_init_read]
loc_0d2b:
    mov bx, word ptr ds:[v_active_stream]
    or byte ptr [bx+20h], 40h
    jmp short loc_0d8f
loc_0d35:
    push word ptr [bp+0ah]
    push si
    call init_stream
    add sp, 4
    cmp ax, 0ffffh
    jne loc_0d53
    push word ptr [bp-2]
    call release_stream
    add sp, 2
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
loc_0d53:
    push di
    push si
    call _write_byte
    add sp, 4
    push di
    mov ax, 4
    push ax
    mov ax, 1
    push ax
    lea ax, [bp-6]
    push ax
    call _resource_write
    add sp, 8
    mov ax, si
    mov dx, 0eh
    imul dx
    mov bx, ax
    cmp word ptr [bx+v_init_write], 0
    je loc_0d8f
    mov ax, si
    mov dx, 0eh
    imul dx
    mov bx, ax
    call word ptr [bx+v_init_write]
loc_0d8f:
    mov bx, word ptr ds:[v_active_stream]
    or byte ptr [bx+20h], 20h
    mov ax, word ptr [bp-2]
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

; 0DA0
open_memory_stream:
    push bp
    mov bp, sp
    push si
    push di
    mov si, word ptr [bp+0ch]
    push si
    call reserve_stream
    add sp, 2
    mov di, ax
    cmp ax, 0ffffh
    jne loc_0dbd
    mov ax, 0ffffh
    pop di
    pop si
    pop bp
    retf
loc_0dbd:
    mov bx, word ptr ds:[v_active_stream]
    mov ax, word ptr [bp+0ah]
    mov dx, word ptr [bp+8]
    mov word ptr [bx+8], ax
    mov word ptr [bx+6], dx
    mov al, byte ptr [bp+6]
    mov byte ptr [bx+20h], al
    mov word ptr [bx+0ch], 0
    mov word ptr [bx+0ah], 5
    push si
    call mode_has_read
    add sp, 2
    or ax, ax
    jne loc_0deb
    jmp near ptr loc_0e78
loc_0deb:
    push si
    xor dx, dx
    mov ax, 1
    push ss
    pop es
    lea bx, [bp+8]
    call pina@
    mov bx, ax
    mov es, dx
    mov al, byte ptr es:[bx]
    mov bx, word ptr ds:[v_active_stream]
    mov byte ptr [bx+20h], al
    mov ah, 0
    mov word ptr [bp+6], ax
    push ax
    call init_stream
    add sp, 4
    cmp ax, 0ffffh
    jne loc_0e25
    push di
    call release_stream
    add sp, 2
    pop di
    pop si
    pop bp
    retf
loc_0e25:
    mov ax, 4
    push ax
    push word ptr [bp+0ah]
    push word ptr [bp+8]
    push ds
    mov ax, word ptr ds:[v_active_stream]
    add ax, 12h
    push ax
    call copy_far_bytes
    add sp, 0ah
    mov bx, word ptr ds:[v_active_stream]
    mov ax, word ptr [bp+10h]
    mov dx, word ptr [bp+0eh]
    mov word ptr [bx+10h], ax
    mov word ptr [bx+0eh], dx
    mov ax, word ptr [bp+6]
    mov dx, 0eh
    imul dx
    mov bx, ax
    cmp word ptr [bx+v_init_read], 0
    je loc_0e6e
    mov ax, word ptr [bp+6]
    mov dx, 0eh
    imul dx
    mov bx, ax
    call word ptr [bx+v_init_read]
loc_0e6e:
    mov bx, word ptr ds:[v_active_stream]
    or byte ptr [bx+20h], 40h
    jmp short loc_0e9f
loc_0e78:
    push si
    push word ptr [bp+6]
    call init_stream
    add sp, 4
    cmp ax, 0ffffh
    jne loc_0e92
    push di
    call release_stream
    add sp, 2
    pop di
    pop si
    pop bp
    retf
loc_0e92:
    mov bx, word ptr ds:[v_active_stream]
    les bx, dword ptr [bx+6]
    mov al, byte ptr [bp+6]
    mov byte ptr es:[bx], al
loc_0e9f:
    mov ax, di
    pop di
    pop si
    pop bp
    retf

; 0EA5
_close_sound_stream:
    push bp
    mov bp, sp
    push si
    mov si, word ptr [bp+6]
    push si
    call select_stream
    add sp, 2
    or ax, ax
    jne loc_0ebd
    mov ax, 0ffffh
    pop si
    pop bp
    retf
loc_0ebd:
    mov word ptr ds:[v_encoded_size], 0
    mov al, byte ptr ds:[v_source_flags]
    mov ah, 0
    test ax, 40h
    je loc_0ed0
    jmp near ptr loc_0f6a
loc_0ed0:
    mov ax, 1
    push ax
    mov al, byte ptr ds:[v_stream_method]
    mov ah, 0
    mov dx, 0eh
    imul dx
    mov bx, ax
    call word ptr [bx+v_stream_encode]
    add sp, 2
    test byte ptr ds:[v_source_flags], 20h
    je loc_0f40
    xor ax, ax
    push ax
    mov bx, word ptr ds:[v_active_stream]
    mov ax, word ptr [bx+1eh]
    mov dx, word ptr [bx+1ch]
    add dx, 1
    adc ax, 0
    push ax
    push dx
    push word ptr ds:[v_stream_handle]
    call _resource_seek
    add sp, 8
    push word ptr ds:[v_stream_handle]
    mov ax, 1
    push ax
    mov ax, 4
    push ax
    mov ax, word ptr ds:[v_active_stream]
    add ax, 12h
    push ax
    call _resource_write
    add sp, 8
    mov ax, 2
    push ax
    xor ax, ax
    push ax
    push ax
    push word ptr ds:[v_stream_handle]
    call _resource_seek
    add sp, 8
    jmp short loc_0f6a
loc_0f40:
    mov ax, 4
    push ax
    push ds
    mov ax, word ptr ds:[v_active_stream]
    add ax, 12h
    push ax
    mov bx, word ptr ds:[v_active_stream]
    mov dx, word ptr [bx+8]
    mov ax, word ptr [bx+6]
    xor cx, cx
    mov bx, 1
    call padd@
    push dx
    push ax
    call copy_far_bytes
    add sp, 0ah
loc_0f6a:
    push si
    call release_stream
    add sp, 2
    mov ax, word ptr ds:[v_encoded_size]
    pop si
    pop bp
    retf

; 0F77
_read_sound_stream:
    push bp
    mov bp, sp
    push si
    mov si, word ptr [bp+6]
    push si
    call select_stream
    add sp, 2
    or ax, ax
    jne loc_0f8f
    mov ax, 0ffffh
    pop si
    pop bp
    retf
loc_0f8f:
    push word ptr [bp+0ah]
    push word ptr [bp+8]
    call normalize_pointer
    add sp, 4
    mov word ptr ds:[v_stream_dest_seg], dx
    mov word ptr ds:[v_stream_dest], ax
    or byte ptr ds:[v_dest_flags], 40h
    push word ptr [bp+0ch]
    push si
    call decode_bytes
    add sp, 4
    pop si
    pop bp
    retf

; 0FB6
write_sound_stream:
    push bp
    mov bp, sp
    sub sp, 8
    push si
    push di
    push word ptr [bp+6]
    call select_stream
    add sp, 2
    or ax, ax
    jne loc_0fd4
    mov ax, 0ffffh
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
loc_0fd4:
    mov word ptr ds:[v_encoded_size], 0
    mov ax, word ptr [bp+0ch]
    mov bx, word ptr ds:[v_active_stream]
    add word ptr [bx+12h], ax
    adc word ptr [bx+14h], 0
    mov di, word ptr [bx]
    mov ax, word ptr [bp+0ah]
    mov dx, word ptr [bp+8]
    mov word ptr [bp-2], ax
    mov word ptr [bp-4], dx
    jmp short loc_1064
loc_0ff8:
    mov bx, word ptr ds:[v_active_stream]
    mov al, byte ptr [bx+1ah]
    mov ah, 0
    mov word ptr [bp-6], ax
    mov al, byte ptr [bx+1bh]
    mov ah, 0
    dec ax
    and ax, 7fh
    mov word ptr [bp-8], ax
loc_1010:
    mov bx, word ptr [bp-6]
    les si, dword ptr [bp-4]
    mov al, byte ptr es:[si]
    mov byte ptr [bx+di], al
    xor cx, cx
    mov bx, 1
    mov dx, ss
    lea ax, [bp-4]
    call pada@
    inc word ptr [bp-6]
    dec word ptr [bp+0ch]
    and word ptr [bp-6], 7fh
    mov ax, word ptr [bp-6]
    cmp ax, word ptr [bp-8]
    je loc_1042
    cmp word ptr [bp+0ch], 0
    jne loc_1010
loc_1042:
    mov al, byte ptr [bp-6]
    and al, 7fh
    mov bx, word ptr ds:[v_active_stream]
    mov byte ptr [bx+1ah], al
    xor ax, ax
    push ax
    mov al, byte ptr ds:[v_stream_method]
    mov ah, 0
    mov dx, 0eh
    imul dx
    mov bx, ax
    call word ptr [bx+v_stream_encode]
    add sp, 2
loc_1064:
    cmp word ptr [bp+0ch], 0
    jne loc_0ff8
    mov ax, word ptr ds:[v_encoded_size]
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

; 1073
_sound_stream_size:
    push bp
    mov bp, sp
    push word ptr [bp+6]
    call select_stream
    add sp, 2
    or ax, ax
    jne loc_108b
    mov dx, 0ffffh
    mov ax, 0ffffh
    pop bp
    retf
loc_108b:
    mov bx, word ptr ds:[v_active_stream]
    mov dx, word ptr [bx+14h]
    mov ax, word ptr [bx+12h]
    pop bp
    retf

; 1097
_seek_sound_stream:
    push bp
    mov bp, sp
    sub sp, 4
    push si
    mov si, word ptr [bp+6]
    push si
    call select_stream
    add sp, 2
    or ax, ax
    jne loc_10b7
    mov dx, 0ffffh
    mov ax, 0ffffh
    pop si
    mov sp, bp
    pop bp
    retf
loc_10b7:
    mov word ptr [bp-2], 0
    mov word ptr [bp-4], 0
    mov ax, word ptr [bp+0ch]
    cmp ax, 1
    je loc_10d0
    cmp ax, 2
    je loc_10e2
    jmp short loc_10f2
loc_10d0:
    mov bx, word ptr ds:[v_active_stream]
    mov ax, word ptr [bx+18h]
    mov dx, word ptr [bx+16h]
    mov word ptr [bp-2], ax
    mov word ptr [bp-4], dx
    jmp short loc_10f2
loc_10e2:
    mov bx, word ptr ds:[v_active_stream]
    mov ax, word ptr [bx+14h]
    mov dx, word ptr [bx+12h]
    mov word ptr [bp-2], ax
    mov word ptr [bp-4], dx
loc_10f2:
    mov ax, word ptr [bp+0ah]
    mov dx, word ptr [bp+8]
    add word ptr [bp-4], dx
    adc word ptr [bp-2], ax
    mov bx, word ptr ds:[v_active_stream]
    mov ax, word ptr [bx+18h]
    mov dx, word ptr [bx+16h]
    cmp ax, word ptr [bp-2]
    jne loc_111d
    cmp dx, word ptr [bp-4]
    jne loc_111d
    mov dx, word ptr [bp-2]
    mov ax, word ptr [bp-4]
    pop si
    mov sp, bp
    pop bp
    retf
loc_111d:
    mov bx, word ptr ds:[v_active_stream]
    mov ax, word ptr [bx+18h]
    mov dx, word ptr [bx+16h]
    cmp ax, word ptr [bp-2]
    jl loc_1155
    jg loc_1133
    cmp dx, word ptr [bp-4]
    jbe loc_1155
loc_1133:
    push si
    nop
    push cs
    call skip_stream_bytes
    add sp, 2
    cmp word ptr [bp-2], 0
    jg loc_11bd
    jne loc_114a
    cmp word ptr [bp-4], 0
    ja loc_11bd
loc_114a:
    xor dx, dx
    xor ax, ax
    pop si
    mov sp, bp
    pop bp
    retf
    jmp short loc_11bd
loc_1155:
    mov bx, word ptr ds:[v_active_stream]
    mov ax, word ptr [bx+14h]
    mov dx, word ptr [bx+12h]
    cmp ax, word ptr [bp-2]
    jg loc_1183
    jne loc_116b
    cmp dx, word ptr [bp-4]
    ja loc_1183
loc_116b:
    mov bx, word ptr ds:[v_active_stream]
    mov ax, word ptr [bx+14h]
    mov dx, word ptr [bx+12h]
    sub dx, word ptr [bx+16h]
    sbb ax, word ptr [bx+18h]
    mov word ptr [bp-2], ax
    mov word ptr [bp-4], dx
    jmp short loc_11bd
loc_1183:
    mov bx, word ptr ds:[v_active_stream]
    mov ax, word ptr [bx+18h]
    mov dx, word ptr [bx+16h]
    sub word ptr [bp-4], dx
    sbb word ptr [bp-2], ax
    jmp short loc_11bd
    jmp short loc_11bd
loc_1197:
    mov bx, word ptr ds:[v_active_stream]
    mov dx, word ptr [bx+8]
    mov ax, word ptr [bx+6]
    mov cx, word ptr [bx+0ch]
    mov bx, word ptr [bx+0ah]
    call padd@
    push dx
    push ax
    call normalize_pointer
    add sp, 4
    mov word ptr ds:[v_stream_src_seg], dx
    mov word ptr ds:[v_stream_src], ax
loc_11bd:
    cmp word ptr [bp-2], 0
    jg loc_11d1
    jl loc_11cc
    cmp word ptr [bp-4], 7d00h
    jae loc_11d1
loc_11cc:
    mov ax, word ptr [bp-4]
    jmp short loc_11d4
loc_11d1:
    mov ax, 7d00h
loc_11d4:
    push ax
    push si
    call decode_bytes
    add sp, 4
    sub word ptr [bp-4], ax
    mov ax, word ptr [bp-4]
    sbb word ptr [bp-2], 0
    mov dx, word ptr [bp-2]
    or ax, dx
    jne loc_1197
    mov bx, word ptr ds:[v_active_stream]
    mov dx, word ptr [bx+18h]
    mov ax, word ptr [bx+16h]
    pop si
    mov sp, bp
    pop bp
    retf

; 11FC
skip_stream_bytes:
    push bp
    mov bp, sp
    push word ptr [bp+6]
    call select_stream
    add sp, 2
    or ax, ax
    je loc_1216
    mov al, byte ptr ds:[v_source_flags]
    mov ah, 0
    test ax, 40h
    jne loc_121b
loc_1216:
    mov ax, 0ffffh
    pop bp
    retf
loc_121b:
    mov al, byte ptr ds:[v_stream_method]
    mov ah, 0
    mov dx, 0eh
    imul dx
    mov bx, ax
    cmp word ptr [bx+v_init_read], 0
    je loc_123e
    mov al, byte ptr ds:[v_stream_method]
    mov ah, 0
    mov dx, 0eh
    imul dx
    mov bx, ax
    call word ptr [bx+v_init_read]
loc_123e:
    mov bx, word ptr ds:[v_active_stream]
    mov word ptr [bx+0ch], 0
    mov word ptr [bx+0ah], 5
    test byte ptr [bx+20h], 20h
    je loc_1271
    xor ax, ax
    push ax
    mov ax, word ptr [bx+1eh]
    mov dx, word ptr [bx+1ch]
    add dx, 5
    adc ax, 0
    push ax
    push dx
    push word ptr ds:[v_stream_handle]
    call _resource_seek
    add sp, 8
    jmp short loc_1296
loc_1271:
    mov bx, word ptr ds:[v_active_stream]
    mov dx, word ptr [bx+8]
    mov ax, word ptr [bx+6]
    xor cx, cx
    mov bx, 5
    call padd@
    push dx
    push ax
    call normalize_pointer
    add sp, 4
    mov word ptr ds:[v_stream_src_seg], dx
    mov word ptr ds:[v_stream_src], ax
loc_1296:
    mov bx, word ptr ds:[v_active_stream]
    xor ax, ax
    mov word ptr [bx+18h], 0
    mov word ptr [bx+16h], ax
    mov byte ptr [bx+1bh], al
    mov byte ptr [bx+1ah], al
    xor ax, ax
    pop bp
    retf

VIDEO_TEXT ends
end
