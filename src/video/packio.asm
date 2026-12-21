; 0ADD:0006. Buffered input and output for four compressed streams.
.286
include video.inc

extrn _alloc_pixels:far
extrn _far_fill:far
extrn _free_pixels:far
extrn _game_calloc:far
extrn _game_free:far
extrn _read_byte:far
extrn _resource_read:far
extrn _resource_seek:far
extrn _write_byte:far
extrn copy_far_bytes:far
extrn normalize_pointer:far
extrn pada@:far
extrn padd@:far
extrn pina@:far

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

extrn read_run_code:near
public _copy_stream_bytes
public _unpack_runs
public _flush_raw
public get_stream_byte
public refill_stream
public put_stream_byte
public put_encoded_byte
public select_stream
public mode_has_read
public release_stream
public reserve_stream
public init_stream
public decode_bytes

; 0006. Pass through method 0 until the caller buffer is full or the input ends.
_copy_stream_bytes:
    push bp
    mov bp, sp
    push si
    push di
    mov si, 1
    jmp short loc_0019
loc_0010:
    push di
    call put_stream_byte
    add sp, 2
    mov si, ax
loc_0019:
    or si, si
    je loc_0027
    call get_stream_byte
    mov di, ax
    cmp ax, 0ffffh
    jne loc_0010
loc_0027:
    xor ax, ax
    pop di
    pop si
    pop bp
    ret

; 002D. Method 1. Bit 7 distinguishes repeated bytes from literal runs.
_unpack_runs:
    push bp
    mov bp, sp
    push si
    push di
    mov di, 1
    mov al, byte ptr ds:[v_dest_flags]
    mov ah, 0
    test al, 20h
    jne loc_0069
    call read_run_code
    jmp short loc_0079
loc_0043:
    test si, 80h
    je loc_005b
    mov ax, si
    and ax, 7fh
    push ax
    call get_stream_byte
    push ax
    call repeat_byte
    add sp, 4
    jmp short loc_0067
loc_005b:
    mov ax, si
    and ax, 7fh
    push ax
    call copy_literal_run
    add sp, 2
loc_0067:
    mov di, ax
loc_0069:
    or di, di
    je loc_0077
    call get_stream_byte
    mov si, ax
    cmp ax, 0ffffh
    jne loc_0043
loc_0077:
    xor ax, ax
loc_0079:
    pop di
    pop si
    pop bp
    ret

; 007D. Write the queued bytes, wrapping at the end of the 128-byte buffer.
_flush_raw:
    push bp
    mov bp, sp
    sub sp, 2
    push si
    mov bx, word ptr ds:[v_active_stream]
    mov al, byte ptr [bx+1bh]
    mov ah, 0
    mov word ptr [bp-2], ax
    mov si, word ptr ds:[v_stream_buffer]
    jmp short loc_00ab
loc_0096:
    mov bx, word ptr [bp-2]
    inc word ptr [bp-2]
    mov al, byte ptr [bx+si]
    mov ah, 0
    push ax
    call put_encoded_byte
    add sp, 2
    and word ptr [bp-2], 7fh
loc_00ab:
    mov bx, word ptr ds:[v_active_stream]
    mov al, byte ptr [bx+1ah]
    mov ah, 0
    cmp ax, word ptr [bp-2]
    jne loc_0096
    mov al, byte ptr [bp-2]
    mov byte ptr [bx+1bh], al
    xor ax, ax
    pop si
    leave
    ret

; 00C4
transfer_block:
    push bp
    mov bp, sp
    sub sp, 2
    push si
    push di
    mov si, word ptr [bp+8]
    mov di, 1
    jmp short loc_011d
loc_00d4:
    cmp si, 32h
    jbe loc_00de
    mov ax, 32h
    jmp short loc_00e0
loc_00de:
    mov ax, si
loc_00e0:
    mov word ptr [bp-2], ax
    push word ptr ds:[v_stream_handle]
    push ax
    push 1
    push 61fah
    call _resource_read
    add sp, 8
    mov di, ax
    sub si, ax
    push ax
    push ds
    push 61fah
    push word ptr [bp+6]
    push word ptr [bp+4]
    call copy_far_bytes
    add sp, 0ah
    mov ax, di
    cwd
    push ax
    push dx
    mov dx, ss
    lea ax, [bp+4]
    pop cx
    pop bx
    call pada@
loc_011d:
    or si, si
    jbe loc_0125
    or di, di
    jg loc_00d4
loc_0125:
    xor ax, ax
    pop di
    pop si
    leave
    ret

; 012B
get_stream_byte:
    push bp
    mov bp, sp
    mov bx, word ptr ds:[v_active_stream]
    mov dx, word ptr [bx+0ch]
    mov ax, word ptr [bx+0ah]
    cmp dx, word ptr [bx+10h]
    jne loc_0147
    cmp ax, word ptr [bx+0eh]
    jne loc_0147
    mov ax, 0ffffh
    pop bp
    ret
loc_0147:
    mov bx, word ptr ds:[v_active_stream]
    add word ptr [bx+0ah], 1
    adc word ptr [bx+0ch], 0
    test byte ptr ds:[v_source_flags], 20h
    je loc_0168
    push word ptr ds:[v_stream_handle]
    call _read_byte
    add sp, 2
    pop bp
    ret
loc_0168:
    xor dx, dx
    mov ax, 1
    push ds
    pop es
    mov bx, v_stream_src
    call pina@
    mov bx, ax
    mov es, dx
    mov al, byte ptr es:[bx]
    cbw
    and ax, 0ffh
    pop bp
    ret

; 0184
refill_stream:
    push bp
    mov bp, sp
    sub sp, 4
    push si
    push di
    mov si, word ptr [bp+4]
    mov di, word ptr [bp+6]
    mov bx, word ptr ds:[v_active_stream]
    mov dx, word ptr [bx+10h]
    mov ax, word ptr [bx+0eh]
    sub ax, word ptr [bx+0ah]
    sbb dx, word ptr [bx+0ch]
    mov word ptr [bp-2], dx
    mov word ptr [bp-4], ax
    or ax, dx
    jne loc_01b0
    xor ax, ax
    jmp short loc_021b
loc_01b0:
    xor ax, ax
    cmp ax, word ptr [bp-2]
    jl loc_01c6
    jg loc_01be
    cmp di, word ptr [bp-4]
    jbe loc_01c6
loc_01be:
    mov dx, word ptr [bp-2]
    mov ax, word ptr [bp-4]
    jmp short loc_01ca
loc_01c6:
    mov ax, di
    xor dx, dx
loc_01ca:
    mov word ptr [bp-2], dx
    mov word ptr [bp-4], ax
    mov bx, word ptr ds:[v_active_stream]
    add word ptr [bx+0ah], ax
    adc word ptr [bx+0ch], dx
    test byte ptr ds:[v_source_flags], 20h
    je loc_01f3
    push word ptr ds:[v_stream_handle]
    push ax
    push 1
    push si
    call _resource_read
    add sp, 8
    jmp short loc_021b
loc_01f3:
    push word ptr [bp-4]
    push word ptr ds:[v_stream_src_seg]
    push word ptr ds:[v_stream_src]
    push ds
    push si
    call copy_far_bytes
    add sp, 0ah
    mov cx, word ptr [bp-2]
    mov bx, word ptr [bp-4]
    mov dx, ds
    mov ax, v_stream_src
    call pada@
    mov ax, word ptr [bp-4]
loc_021b:
    pop di
    pop si
    leave
    ret

; 021F
copy_literal_run:
    push bp
    mov bp, sp
    mov ax, word ptr [bp+4]
    mov bx, word ptr ds:[v_active_stream]
    add word ptr [bx+0ah], ax
    adc word ptr [bx+0ch], 0
    mov ax, word ptr ds:[v_bytes_left]
    cmp ax, word ptr [bp+4]
    jb loc_0280
    test byte ptr ds:[v_dest_flags], 40h
    je loc_0252
    push word ptr [bp+4]
    push word ptr ds:[v_stream_dest_seg]
    push word ptr ds:[v_stream_dest]
    call transfer_block
    add sp, 6
    jmp short loc_0265
loc_0252:
    push 1
    push 0
    push word ptr [bp+4]
    push word ptr ds:[v_stream_handle]
    call _resource_seek
    add sp, 8
loc_0265:
    mov ax, word ptr [bp+4]
    sub word ptr ds:[v_bytes_left], ax
    mov bx, word ptr [bp+4]
    xor cx, cx
    mov dx, ds
    mov ax, v_stream_dest
    call pada@
    mov ax, 1
    pop bp
    ret
loc_0280:
    mov bx, word ptr ds:[v_active_stream]
    mov al, byte ptr [bx+1ah]
    add al, byte ptr [bp+4]
    mov byte ptr [bx+1ah], al
    push word ptr [bp+4]
    push ds
    push word ptr ds:[v_stream_buffer]
    call transfer_block
    add sp, 6
    xor ax, ax
    pop bp
    ret

; 029F
repeat_byte:
    push bp
    mov bp, sp
    push si
    mov si, word ptr [bp+4]
    mov ax, word ptr ds:[v_bytes_left]
    cmp ax, word ptr [bp+6]
    jb loc_02e7
    test byte ptr ds:[v_dest_flags], 40h
    je loc_02cc
    mov ax, word ptr [bp+6]
    cwd
    push dx
    push ax
    push si
    push word ptr ds:[v_stream_dest_seg]
    push word ptr ds:[v_stream_dest]
    call _far_fill
    add sp, 0ah
loc_02cc:
    mov ax, word ptr [bp+6]
    sub word ptr ds:[v_bytes_left], ax
    cwd
    push ax
    push dx
    mov dx, ds
    mov ax, v_stream_dest
    pop cx
    pop bx
    call pada@
    mov ax, 1
    jmp short loc_0314
loc_02e7:
    mov ax, word ptr [bp+6]
    cwd
    push dx
    push ax
    push si
    push ds
    mov bx, word ptr ds:[v_active_stream]
    mov al, byte ptr [bx+1ah]
    mov ah, 0
    add ax, word ptr ds:[v_stream_buffer]
    push ax
    call _far_fill
    add sp, 0ah
    mov bx, word ptr ds:[v_active_stream]
    mov al, byte ptr [bx+1ah]
    add al, byte ptr [bp+6]
    mov byte ptr [bx+1ah], al
    xor ax, ax
loc_0314:
    pop si
    pop bp
    ret

; 0317
put_stream_byte:
    push bp
    mov bp, sp
    cmp word ptr ds:[v_bytes_left], 1
    jb loc_034a
    test byte ptr ds:[v_dest_flags], 40h
    je loc_0332
    les bx, dword ptr ds:[v_stream_dest]
    mov al, byte ptr [bp+4]
    mov byte ptr es:[bx], al
loc_0332:
    xor cx, cx
    mov bx, 1
    mov dx, ds
    mov ax, v_stream_dest
    call pada@
    dec word ptr ds:[v_bytes_left]
    mov ax, 1
    pop bp
    ret
loc_034a:
    mov bx, word ptr ds:[v_active_stream]
    mov al, byte ptr [bx+1ah]
    inc byte ptr [bx+1ah]
    mov ah, 0
    add ax, word ptr ds:[v_stream_buffer]
    mov dl, byte ptr [bp+4]
    mov bx, ax
    mov byte ptr [bx], dl
    xor ax, ax
    pop bp
    ret

; 0365
put_encoded_byte:
    push bp
    mov bp, sp
    push si
    inc word ptr ds:[v_encoded_size]
    test byte ptr ds:[v_source_flags], 20h
    je loc_0385
    push word ptr ds:[v_stream_handle]
    push word ptr [bp+4]
    call _write_byte
    add sp, 4
    jmp short loc_03b4
loc_0385:
    mov bx, word ptr ds:[v_active_stream]
    mov cx, word ptr [bx+0ch]
    push cx
    push bx
    mov bx, word ptr [bx+0ah]
    pop si
    add word ptr [si+0ah], 1
    adc word ptr [si+0ch], 0
    mov si, word ptr ds:[v_active_stream]
    mov dx, word ptr [si+8]
    mov ax, word ptr [si+6]
    pop cx
    call padd@
    mov bl, byte ptr [bp+4]
    mov es, dx
    xchg bx, ax
    mov byte ptr es:[bx], al
    cbw
loc_03b4:
    pop si
    pop bp
    ret

; 03B7. Select one of four handles and restore its working pointers.
select_stream:
    push bp
    mov bp, sp
    push si
    mov si, word ptr [bp+4]
    or si, si
    jl loc_03d6
    cmp si, 4
    jge loc_03d6
    mov bx, si
    add bx, bx
    mov ax, word ptr [bx+v_stream_slots]
    mov word ptr ds:[v_active_stream], ax
    or ax, ax
    jne loc_03da
loc_03d6:
    xor ax, ax
    jmp short loc_043d
loc_03da:
    mov bx, word ptr ds:[v_active_stream]
    mov dx, word ptr [bx+4]
    mov ax, word ptr [bx+2]
    mov word ptr ds:[v_work_area+2], dx
    mov word ptr ds:[v_work_area], ax
    mov ax, word ptr [bx]
    mov word ptr ds:[v_stream_buffer], ax
    mov al, byte ptr [bx+20h]
    mov byte ptr ds:[v_source_flags], al
    and al, 1fh
    mov byte ptr ds:[v_stream_method], al
    test byte ptr ds:[v_source_flags], 20h
    je loc_040f
    mov ax, word ptr [bx+6]
    mov word ptr ds:[v_stream_handle], ax
    mov byte ptr ds:[v_dest_flags], 20h
    jmp short loc_043a
loc_040f:
    mov byte ptr ds:[v_dest_flags], 0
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
loc_043a:
    mov ax, 1
loc_043d:
    pop si
    pop bp
    ret

; 0440
mode_has_read:
    push bp
    mov bp, sp
    push si
    mov si, word ptr [bp+4]
    jmp short loc_0456
loc_0449:
    mov bx, si
    inc si
    cmp byte ptr [bx], 72h
    jne loc_0456
    mov ax, 1
    jmp short loc_045d
loc_0456:
    cmp byte ptr [si], 0
    jne loc_0449
    xor ax, ax
loc_045d:
    pop si
    pop bp
    ret

; 0460
free_stream_buffer:
    push bp
    mov bp, sp
    push si
    mov si, word ptr [bp+4]
    or si, si
    je loc_0474
    push si
    call _game_free
    add sp, 2
loc_0474:
    pop si
    pop bp
    ret

; 0477
release_stream:
    push bp
    mov bp, sp
    push si
    push di
    mov di, word ptr [bp+4]
    mov bx, di
    add bx, bx
    mov ax, word ptr [bx+v_stream_slots]
    mov word ptr ds:[v_active_stream], ax
    or ax, ax
    je loc_04f2
    mov bx, word ptr ds:[v_active_stream]
    mov ax, word ptr [bx+2]
    or ax, word ptr [bx+4]
    je loc_04b1
    mov ax, word ptr ds:[214h]
    or ax, word ptr ds:[216h]
    jne loc_04b1
    push word ptr [bx+4]
    push word ptr [bx+2]
    call _free_pixels
    add sp, 4
loc_04b1:
    xor si, si
    jmp short loc_04c6
loc_04b5:
    mov bx, si
    add bx, bx
    mov ax, word ptr [bx+v_buffer_slots]
    mov bx, word ptr ds:[v_active_stream]
    cmp ax, word ptr [bx]
    je loc_04cb
    inc si
loc_04c6:
    cmp si, 4
    jl loc_04b5
loc_04cb:
    cmp si, 4
    jge loc_04dc
    mov bx, si
    add bx, bx
    mov word ptr [bx+v_buffer_slots], 0
    jmp short loc_04e8
loc_04dc:
    mov bx, word ptr ds:[v_active_stream]
    push word ptr [bx]
    call free_stream_buffer
    add sp, 2
loc_04e8:
    mov bx, di
    add bx, bx
    mov word ptr [bx+v_stream_slots], 0
loc_04f2:
    mov ax, 0ffffh
    pop di
    pop si
    pop bp
    ret

; 04F9. Reserve a 33-byte stream descriptor. Return -1 if all four are busy.
reserve_stream:
    push bp
    mov bp, sp
    push si
    xor dx, dx
    jmp short loc_050d
loc_0501:
    mov bx, dx
    add bx, bx
    cmp word ptr [bx+v_stream_slots], 0
    je loc_0512
    inc dx
loc_050d:
    cmp dx, 4
    jl loc_0501
loc_0512:
    cmp dx, 4
    jne loc_051c
    mov ax, 0ffffh
    jmp short loc_0544
loc_051c:
    mov ax, dx
    imul ax, ax, 21h
    add ax, v_stream_pool
    mov word ptr ds:[v_active_stream], ax
    mov si, ax
    mov cx, 21h
    jmp short loc_0533
loc_052e:
    mov byte ptr [si], 0
    inc si
    dec cx
loc_0533:
    or cx, cx
    jne loc_052e
    mov bx, dx
    add bx, bx
    mov ax, word ptr ds:[v_active_stream]
    mov word ptr [bx+v_stream_slots], ax
    mov ax, dx
loc_0544:
    pop si
    pop bp
    ret

; 0547. Index the 14-byte method table by the format byte.
init_stream:
    push bp
    mov bp, sp
    sub sp, 0ah
    push si
    push di
    cmp word ptr [bp+4], 3
    jle loc_0558
    jmp near ptr loc_06cd
loc_0558:
    mov ax, word ptr [bp+4]
    imul ax, ax, 0eh
    add ax, v_methods
    mov word ptr [bp-4], ax
    mov word ptr [bp-2], 80h
    push word ptr [bp+6]
    call mode_has_read
    add sp, 2
    or ax, ax
    je loc_0583
    mov bx, word ptr [bp-4]
    mov ax, word ptr [bx]
    mov word ptr [bp-2], ax
    mov ax, word ptr [bx+2]
    jmp short loc_0589
loc_0583:
    mov bx, word ptr [bp-4]
    mov ax, word ptr [bx+4]
loc_0589:
    mov word ptr [bp-6], ax
    mov bx, word ptr ds:[v_active_stream]
    mov word ptr [bx], 0
    cmp word ptr [bp-2], 80h
    jne loc_05db
    xor si, si
    jmp short loc_05a0
loc_059f:
    inc si
loc_05a0:
    cmp si, 4
    jge loc_05b0
    mov bx, si
    add bx, bx
    cmp word ptr [bx+v_buffer_slots], 0
    jne loc_059f
loc_05b0:
    cmp si, 4
    jge loc_05db
    mov ax, si
    shl ax, 7
    add ax, v_stream_buffers
    mov di, ax
    mov bx, si
    add bx, bx
    mov word ptr [bx+v_buffer_slots], ax
    mov bx, word ptr ds:[v_active_stream]
    mov word ptr [bx], ax
    mov si, word ptr [bp-2]
    jmp short loc_05d7
loc_05d2:
    mov byte ptr [di], 0
    inc di
    dec si
loc_05d7:
    or si, si
    jne loc_05d2
loc_05db:
    mov bx, word ptr ds:[v_active_stream]
    cmp word ptr [bx], 0
    jne loc_05fe
    push word ptr [bp-2]
    push 1
    call _game_calloc
    add sp, 4
    mov bx, word ptr ds:[v_active_stream]
    mov word ptr [bx], ax
    or ax, ax
    jne loc_05fe
    jmp near ptr loc_06cd
loc_05fe:
    cmp word ptr [bp-6], 0
    jne loc_0607
    jmp near ptr loc_06d2
loc_0607:
    mov ax, word ptr ds:[214h]
    or ax, word ptr ds:[216h]
    je loc_0624
    mov bx, word ptr ds:[v_active_stream]
    mov dx, word ptr ds:[216h]
    mov ax, word ptr ds:[214h]
    mov word ptr [bx+4], dx
    mov word ptr [bx+2], ax
    jmp near ptr loc_06ba
loc_0624:
    push 0
    push 0
    push -1
    push -1
    call _alloc_pixels
    add sp, 8
    mov word ptr [bp-8], dx
    mov word ptr [bp-0ah], ax
    mov ax, word ptr [bp-6]
    add ax, 20h
    xor dx, dx
    cmp dx, word ptr [bp-8]
    jg loc_06a2
    jl loc_064e
    cmp ax, word ptr [bp-0ah]
    jae loc_06a2
loc_064e:
    push 0
    push 0
    mov dx, word ptr [bp-8]
    mov ax, word ptr [bp-0ah]
    sub ax, word ptr [bp-6]
    sbb dx, 0
    add ax, 0ffe0h
    adc dx, -1
    push dx
    push ax
    call _alloc_pixels
    add sp, 8
    mov word ptr ds:[v_work_area+2], dx
    mov word ptr ds:[v_work_area], ax
    push 0
    push 0
    push 0
    push word ptr [bp-6]
    call _alloc_pixels
    add sp, 8
    mov bx, word ptr ds:[v_active_stream]
    mov word ptr [bx+4], dx
    mov word ptr [bx+2], ax
    push word ptr ds:[v_work_area+2]
    push word ptr ds:[v_work_area]
    call _free_pixels
    add sp, 4
    jmp short loc_06b0
loc_06a2:
    mov bx, word ptr ds:[v_active_stream]
    mov word ptr [bx+4], 0
    mov word ptr [bx+2], 0
loc_06b0:
    mov bx, word ptr ds:[v_active_stream]
    mov dx, word ptr [bx+4]
    mov ax, word ptr [bx+2]
loc_06ba:
    mov word ptr ds:[v_work_area+2], dx
    mov word ptr ds:[v_work_area], ax
    mov bx, word ptr ds:[v_active_stream]
    mov ax, word ptr [bx+2]
    or ax, word ptr [bx+4]
    jne loc_06d2
loc_06cd:
    mov ax, 0ffffh
    jmp short loc_06de
loc_06d2:
    mov bx, word ptr ds:[v_active_stream]
    mov al, byte ptr [bp+4]
    mov byte ptr [bx+20h], al
    xor ax, ax
loc_06de:
    pop di
    pop si
    leave
    ret

; 06E2
drain_pending:
    push bp
    mov bp, sp
    push si
    push di
    mov bx, word ptr ds:[v_active_stream]
    mov al, byte ptr [bx+1bh]
    mov ah, 0
    mov di, ax
    mov al, byte ptr [bx+1ah]
    mov ah, 0
    sub ax, di
    mov si, ax
    cmp si, word ptr ds:[v_bytes_left]
    jbe loc_070e
    mov al, byte ptr [bx+1bh]
    mov dx, word ptr ds:[v_bytes_left]
    mov si, dx
    add al, dl
    jmp short loc_0717
loc_070e:
    mov bx, word ptr ds:[v_active_stream]
    mov al, 0
    mov byte ptr [bx+1ah], al
loc_0717:
    mov bx, word ptr ds:[v_active_stream]
    mov byte ptr [bx+1bh], al
    or si, si
    je loc_0753
    test byte ptr ds:[v_dest_flags], 40h
    je loc_0741
    push si
    push ds
    mov ax, word ptr ds:[v_stream_buffer]
    add ax, di
    push ax
    push word ptr ds:[v_stream_dest_seg]
    push word ptr ds:[v_stream_dest]
    call copy_far_bytes
    add sp, 0ah
loc_0741:
    sub word ptr ds:[v_bytes_left], si
    mov bx, si
    xor cx, cx
    mov dx, ds
    mov ax, v_stream_dest
    call pada@
loc_0753:
    pop di
    pop si
    pop bp
    ret

; 0757
decode_bytes:
    push bp
    mov bp, sp
    push si
    mov si, word ptr [bp+6]
    mov word ptr ds:[v_bytes_left], si
    call drain_pending
    cmp word ptr ds:[v_bytes_left], 0
    je loc_0784
    mov al, byte ptr ds:[v_stream_method]
    mov ah, 0
    imul ax, ax, 0eh
    mov bx, ax
    call word ptr [bx+v_stream_decode]
    cmp word ptr ds:[v_bytes_left], 0
    je loc_0784
    call drain_pending
loc_0784:
    sub si, word ptr ds:[v_bytes_left]
    mov bx, word ptr ds:[v_active_stream]
    add word ptr [bx+16h], si
    adc word ptr [bx+18h], 0
    mov ax, si
    pop si
    pop bp
    ret

VIDEO_TEXT ends
end
