; 0ADD:12AE. Adaptive Huffman coding with a 4096-byte sliding window.
.286
include video.inc

extrn padd@:far

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

extrn get_stream_byte:near
extrn put_encoded_byte:near
extrn put_stream_byte:near
public _init_lzh_reader
public _decompress_lzh

; 12AE
init_lzh_writer:
    push bp
    mov bp, sp
    mov word ptr ds:[v_ds_821e], 0
    mov word ptr ds:[v_lzh_write_buffer], 0
    mov byte ptr ds:[v_lzh_write_count], 0
    mov bx, word ptr ds:[v_active_stream]
    mov dx, word ptr [bx+4]
    mov ax, word ptr [bx+2]
    xor cx, cx
    mov bx, 2164h
    call padd@
    mov word ptr ds:[v_dictionary_left_seg], dx
    mov word ptr ds:[v_dictionary_left], ax
    mov bx, word ptr ds:[v_active_stream]
    mov dx, word ptr [bx+4]
    mov ax, word ptr [bx+2]
    xor cx, cx
    mov bx, 4166h
    call padd@
    mov word ptr ds:[v_dictionary_right_seg], dx
    mov word ptr ds:[v_dictionary_right], ax
    mov bx, word ptr ds:[v_active_stream]
    mov dx, word ptr [bx+4]
    mov ax, word ptr [bx+2]
    xor cx, cx
    mov bx, 6368h
    call padd@
    mov word ptr ds:[v_dictionary_parent_seg], dx
    mov word ptr ds:[v_dictionary_parent], ax
    mov bx, word ptr ds:[v_active_stream]
    mov ax, word ptr [bx+4]
    mov dx, word ptr [bx+2]
    mov word ptr ds:[v_window_ptr+2], ax
    mov word ptr ds:[v_window_ptr], dx
    xor ax, ax
    pop bp
    ret

; 1328. Method 3. Reset the bit reader and point at the sliding window.
_init_lzh_reader:
    push bp
    mov bp, sp
    mov word ptr ds:[v_ds_8220], 0
    mov word ptr ds:[v_lzh_bit_buffer], 0
    mov byte ptr ds:[v_lzh_bit_count], 0
    mov bx, word ptr ds:[v_active_stream]
    mov ax, word ptr [bx+4]
    mov dx, word ptr [bx+2]
    mov word ptr ds:[v_window_ptr+2], ax
    mov word ptr ds:[v_window_ptr], dx
    xor ax, ax
    pop bp
    ret

; 1351
start_dictionary:
    push bp
    mov bp, sp
    mov dx, 1001h
    jmp short loc_1369
loc_1359:
    mov ax, dx
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_right]
    add bx, ax
    mov word ptr es:[bx], 1000h
    inc dx
loc_1369:
    cmp dx, 1100h
    jle loc_1359
    xor dx, dx
    jmp short loc_1383
loc_1373:
    mov ax, dx
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_parent]
    add bx, ax
    mov word ptr es:[bx], 1000h
    inc dx
loc_1383:
    cmp dx, 1000h
    jl loc_1373
    pop bp
    ret

; 138B
insert_string:
    push bp
    mov bp, sp
    sub sp, 6
    push si
    push di
    mov di, 1
    mov ax, word ptr ds:[v_window_ptr+2]
    mov dx, word ptr ds:[v_window_ptr]
    add dx, word ptr [bp+4]
    mov word ptr [bp-2], ax
    mov word ptr [bp-4], dx
    les bx, dword ptr [bp-4]
    mov al, byte ptr es:[bx]
    mov ah, 0
    add ax, 1001h
    mov si, ax
    mov ax, word ptr [bp+4]
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_left]
    add bx, ax
    mov ax, 1000h
    mov word ptr es:[bx], ax
    mov dx, word ptr [bp+4]
    shl dx, 1
    les bx, dword ptr ds:[v_dictionary_right]
    add bx, dx
    mov word ptr es:[bx], ax
    mov word ptr ds:[v_ds_822e], 0
loc_13d8:
    or di, di
    jl loc_1415
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_right]
    add bx, ax
    cmp word ptr es:[bx], 1000h
    je loc_13f2
    mov si, word ptr es:[bx]
    jmp short loc_144c
loc_13f2:
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_right]
    add bx, ax
    mov ax, word ptr [bp+4]
    mov word ptr es:[bx], ax
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_parent]
    add bx, ax
    mov word ptr es:[bx], si
    pop di
    pop si
    mov sp, bp
    pop bp
    ret
    jmp short loc_144c
loc_1415:
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_left]
    add bx, ax
    cmp word ptr es:[bx], 1000h
    je loc_142b
    mov si, word ptr es:[bx]
    jmp short loc_144c
loc_142b:
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_left]
    add bx, ax
    mov ax, word ptr [bp+4]
    mov word ptr es:[bx], ax
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_parent]
    add bx, ax
    mov word ptr es:[bx], si
    pop di
    pop si
    mov sp, bp
    pop bp
    ret
loc_144c:
    mov cx, 1
    jmp short loc_1475
loc_1451:
    les bx, dword ptr [bp-4]
    add bx, cx
    mov al, byte ptr es:[bx]
    mov ah, 0
    mov bx, si
    add bx, cx
    mov es, word ptr ds:[v_window_ptr+2]
    add bx, word ptr ds:[v_window_ptr]
    mov dl, byte ptr es:[bx]
    mov dh, 0
    sub ax, dx
    mov di, ax
    or ax, ax
    jne loc_147a
    inc cx
loc_1475:
    cmp cx, 3ch
    jl loc_1451
loc_147a:
    cmp cx, 2
    jg loc_1482
    jmp near ptr loc_13d8
loc_1482:
    cmp cx, word ptr ds:[v_ds_822e]
    jle loc_149e
    mov ax, word ptr [bp+4]
    sub ax, si
    and ax, 0fffh
    dec ax
    mov word ptr ds:[v_ds_8230], ax
    mov ax, cx
    mov word ptr ds:[v_ds_822e], ax
    cmp ax, 3ch
    jge loc_14c5
loc_149e:
    cmp cx, word ptr ds:[v_ds_822e]
    je loc_14a7
    jmp near ptr loc_13d8
loc_14a7:
    mov ax, word ptr [bp+4]
    sub ax, si
    and ax, 0fffh
    dec ax
    mov word ptr [bp-6], ax
    cmp ax, word ptr ds:[v_ds_8230]
    jb loc_14bc
    jmp near ptr loc_13d8
loc_14bc:
    mov word ptr ds:[v_ds_8230], ax
    jmp near ptr loc_13d8
    jmp near ptr loc_13d8
loc_14c5:
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_parent]
    add bx, ax
    mov ax, word ptr es:[bx]
    mov dx, word ptr [bp+4]
    shl dx, 1
    mov bx, word ptr ds:[v_dictionary_parent]
    add bx, dx
    mov word ptr es:[bx], ax
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_left]
    add bx, ax
    mov ax, word ptr es:[bx]
    mov dx, word ptr [bp+4]
    shl dx, 1
    mov bx, word ptr ds:[v_dictionary_left]
    add bx, dx
    mov word ptr es:[bx], ax
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_right]
    add bx, ax
    mov ax, word ptr es:[bx]
    mov dx, word ptr [bp+4]
    shl dx, 1
    mov bx, word ptr ds:[v_dictionary_right]
    add bx, dx
    mov word ptr es:[bx], ax
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_left]
    add bx, ax
    mov ax, word ptr es:[bx]
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_parent]
    add bx, ax
    mov ax, word ptr [bp+4]
    mov word ptr es:[bx], ax
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_right]
    add bx, ax
    mov ax, word ptr es:[bx]
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_parent]
    add bx, ax
    mov ax, word ptr [bp+4]
    mov word ptr es:[bx], ax
    mov ax, si
    shl ax, 1
    mov bx, word ptr ds:[v_dictionary_parent]
    add bx, ax
    mov ax, word ptr es:[bx]
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_right]
    add bx, ax
    cmp word ptr es:[bx], si
    jne loc_1583
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_parent]
    add bx, ax
    mov ax, word ptr es:[bx]
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_right]
    add bx, ax
    mov ax, word ptr [bp+4]
    mov word ptr es:[bx], ax
    jmp short loc_159e
loc_1583:
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_parent]
    add bx, ax
    mov ax, word ptr es:[bx]
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_left]
    add bx, ax
    mov ax, word ptr [bp+4]
    mov word ptr es:[bx], ax
loc_159e:
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_parent]
    add bx, ax
    mov word ptr es:[bx], 1000h
    pop di
    pop si
    mov sp, bp
    pop bp
    ret

; 15B3
delete_string:
    push bp
    mov bp, sp
    push si
    mov si, word ptr [bp+4]
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_parent]
    add bx, ax
    cmp word ptr es:[bx], 1000h
    jne loc_15ce
    jmp near ptr loc_1772
loc_15ce:
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_right]
    add bx, ax
    cmp word ptr es:[bx], 1000h
    jne loc_15ef
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_left]
    add bx, ax
    mov cx, word ptr es:[bx]
    jmp near ptr loc_16fd
loc_15ef:
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_left]
    add bx, ax
    cmp word ptr es:[bx], 1000h
    jne loc_1610
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_right]
    add bx, ax
    mov cx, word ptr es:[bx]
    jmp near ptr loc_16fd
loc_1610:
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_left]
    add bx, ax
    mov cx, word ptr es:[bx]
    mov ax, cx
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_right]
    add bx, ax
    cmp word ptr es:[bx], 1000h
    jne loc_1631
    jmp near ptr loc_16cb
loc_1631:
    mov ax, cx
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_right]
    add bx, ax
    mov cx, word ptr es:[bx]
    mov ax, cx
    shl ax, 1
    mov bx, word ptr ds:[v_dictionary_right]
    add bx, ax
    cmp word ptr es:[bx], 1000h
    jne loc_1631
    mov ax, cx
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_left]
    add bx, ax
    mov ax, word ptr es:[bx]
    mov dx, cx
    shl dx, 1
    les bx, dword ptr ds:[v_dictionary_parent]
    add bx, dx
    mov dx, word ptr es:[bx]
    shl dx, 1
    les bx, dword ptr ds:[v_dictionary_right]
    add bx, dx
    mov word ptr es:[bx], ax
    mov ax, cx
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_parent]
    add bx, ax
    mov ax, word ptr es:[bx]
    mov dx, cx
    shl dx, 1
    les bx, dword ptr ds:[v_dictionary_left]
    add bx, dx
    mov dx, word ptr es:[bx]
    shl dx, 1
    les bx, dword ptr ds:[v_dictionary_parent]
    add bx, dx
    mov word ptr es:[bx], ax
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_left]
    add bx, ax
    mov ax, word ptr es:[bx]
    mov dx, cx
    shl dx, 1
    mov bx, word ptr ds:[v_dictionary_left]
    add bx, dx
    mov word ptr es:[bx], ax
    mov ax, si
    shl ax, 1
    mov bx, word ptr ds:[v_dictionary_left]
    add bx, ax
    mov ax, word ptr es:[bx]
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_parent]
    add bx, ax
    mov word ptr es:[bx], cx
loc_16cb:
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_right]
    add bx, ax
    mov ax, word ptr es:[bx]
    mov dx, cx
    shl dx, 1
    mov bx, word ptr ds:[v_dictionary_right]
    add bx, dx
    mov word ptr es:[bx], ax
    mov ax, si
    shl ax, 1
    mov bx, word ptr ds:[v_dictionary_right]
    add bx, ax
    mov ax, word ptr es:[bx]
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_parent]
    add bx, ax
    mov word ptr es:[bx], cx
loc_16fd:
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_parent]
    add bx, ax
    mov ax, word ptr es:[bx]
    mov dx, cx
    shl dx, 1
    mov bx, word ptr ds:[v_dictionary_parent]
    add bx, dx
    mov word ptr es:[bx], ax
    mov ax, si
    shl ax, 1
    mov bx, word ptr ds:[v_dictionary_parent]
    add bx, ax
    mov ax, word ptr es:[bx]
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_right]
    add bx, ax
    cmp word ptr es:[bx], si
    jne loc_174b
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_parent]
    add bx, ax
    mov ax, word ptr es:[bx]
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_right]
    add bx, ax
    mov word ptr es:[bx], cx
    jmp short loc_1763
loc_174b:
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_parent]
    add bx, ax
    mov ax, word ptr es:[bx]
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_left]
    add bx, ax
    mov word ptr es:[bx], cx
loc_1763:
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_dictionary_parent]
    add bx, ax
    mov word ptr es:[bx], 1000h
loc_1772:
    pop si
    pop bp
    ret

; 1775
read_bit:
    push bp
    mov bp, sp
    sub sp, 4
    cmp byte ptr ds:[v_lzh_bit_count], 8
    ja loc_179e
    call get_stream_byte
    mov byte ptr [bp-3], al
    mov ah, 0
    mov cl, 8
    sub cl, byte ptr ds:[v_lzh_bit_count]
    shl ax, cl
    or word ptr ds:[v_lzh_bit_buffer], ax
    mov al, byte ptr ds:[v_lzh_bit_count]
    add al, 8
    mov byte ptr ds:[v_lzh_bit_count], al
loc_179e:
    mov ax, word ptr ds:[v_lzh_bit_buffer]
    mov word ptr [bp-2], ax
    shl word ptr ds:[v_lzh_bit_buffer], 1
    mov al, byte ptr ds:[v_lzh_bit_count]
    add al, 0ffh
    mov byte ptr ds:[v_lzh_bit_count], al
    cmp word ptr [bp-2], 0
    jge loc_17bb
    mov ax, 1
    jmp short loc_17bd
loc_17bb:
    xor ax, ax
loc_17bd:
    mov sp, bp
    pop bp
    ret

; 17C1
read_bits:
    push bp
    mov bp, sp
    push si
    jmp short loc_17e0
loc_17c7:
    call get_stream_byte
    mov ah, 0
    mov cl, 8
    sub cl, byte ptr ds:[v_lzh_bit_count]
    shl ax, cl
    or word ptr ds:[v_lzh_bit_buffer], ax
    mov al, byte ptr ds:[v_lzh_bit_count]
    add al, 8
    mov byte ptr ds:[v_lzh_bit_count], al
loc_17e0:
    cmp byte ptr ds:[v_lzh_bit_count], 8
    jbe loc_17c7
    mov si, word ptr ds:[v_lzh_bit_buffer]
    mov cl, 8
    shl word ptr ds:[v_lzh_bit_buffer], cl
    mov al, byte ptr ds:[v_lzh_bit_count]
    add al, 0f8h
    mov byte ptr ds:[v_lzh_bit_count], al
    mov ax, si
    shr ax, cl
    pop si
    pop bp
    ret

; 1800
emit_bits:
    push bp
    mov bp, sp
    push si
    mov si, word ptr [bp+6]
    mov ax, si
    mov cl, byte ptr ds:[v_lzh_write_count]
    shr ax, cl
    or word ptr ds:[v_lzh_write_buffer], ax
    mov al, byte ptr ds:[v_lzh_write_count]
    add al, byte ptr [bp+4]
    mov byte ptr ds:[v_lzh_write_count], al
    cmp al, 8
    jb loc_1863
    mov ax, word ptr ds:[v_lzh_write_buffer]
    mov cl, 8
    shr ax, cl
    push ax
    call put_encoded_byte
    add sp, 2
    mov al, byte ptr ds:[v_lzh_write_count]
    add al, 0f8h
    mov byte ptr ds:[v_lzh_write_count], al
    cmp al, 8
    jb loc_185d
    push word ptr ds:[v_lzh_write_buffer]
    call put_encoded_byte
    add sp, 2
    mov al, byte ptr ds:[v_lzh_write_count]
    add al, 0f8h
    mov byte ptr ds:[v_lzh_write_count], al
    mov cl, byte ptr [bp+4]
    sub cl, byte ptr ds:[v_lzh_write_count]
    mov ax, si
    shl ax, cl
    mov word ptr ds:[v_lzh_write_buffer], ax
    pop si
    pop bp
    ret
loc_185d:
    mov cl, 8
    shl word ptr ds:[v_lzh_write_buffer], cl
loc_1863:
    pop si
    pop bp
    ret

; 1866. Start the adaptive tree with unit frequencies at the leaves.
init_huffman:
    push bp
    mov bp, sp
    push si
    push di
    mov bx, word ptr ds:[v_active_stream]
    mov dx, word ptr [bx+4]
    mov ax, word ptr [bx+2]
    xor cx, cx
    mov bx, 103ch
    call padd@
    mov word ptr ds:[v_ds_821c], dx
    mov word ptr ds:[v_ds_821a], ax
    mov bx, word ptr ds:[v_active_stream]
    mov dx, word ptr [bx+4]
    mov ax, word ptr [bx+2]
    xor cx, cx
    mov bx, 1524h
    call padd@
    mov word ptr ds:[v_ds_8218], dx
    mov word ptr ds:[v_ds_8216], ax
    mov bx, word ptr ds:[v_active_stream]
    mov dx, word ptr [bx+4]
    mov ax, word ptr [bx+2]
    xor cx, cx
    mov bx, 1c7eh
    call padd@
    mov word ptr ds:[v_ds_8214], dx
    mov word ptr ds:[v_ds_8212], ax
    xor si, si
    jmp short loc_18f3
loc_18c0:
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_ds_821a]
    add bx, ax
    mov word ptr es:[bx], 1
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_ds_8212]
    add bx, ax
    mov ax, si
    add ax, 273h
    mov word ptr es:[bx], ax
    mov bx, si
    shl bx, 1
    mov es, word ptr ds:[v_ds_8218]
    add bx, word ptr ds:[v_ds_8216]
    mov word ptr es:[bx+4e6h], si
    inc si
loc_18f3:
    cmp si, 13ah
    jl loc_18c0
    xor si, si
    mov di, 13ah
    jmp short loc_1944
loc_1900:
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_ds_821a]
    add bx, ax
    mov ax, word ptr es:[bx]
    add ax, word ptr es:[bx+2]
    mov dx, di
    shl dx, 1
    mov bx, word ptr ds:[v_ds_821a]
    add bx, dx
    mov word ptr es:[bx], ax
    mov ax, di
    shl ax, 1
    les bx, dword ptr ds:[v_ds_8212]
    add bx, ax
    mov word ptr es:[bx], si
    mov bx, si
    shl bx, 1
    mov es, word ptr ds:[v_ds_8218]
    add bx, word ptr ds:[v_ds_8216]
    mov ax, di
    mov word ptr es:[bx+2], ax
    mov word ptr es:[bx], ax
    add si, 2
    inc di
loc_1944:
    cmp di, 272h
    jle loc_1900
    les bx, dword ptr ds:[v_ds_821a]
    mov word ptr es:[bx+4e6h], 0ffffh
    les bx, dword ptr ds:[v_ds_8216]
    mov word ptr es:[bx+4e4h], 0
    pop di
    pop si
    pop bp
    ret

; 1964. Rescale the leaf frequencies, then rebuild the internal nodes.
halve_frequencies:
    push bp
    mov bp, sp
    sub sp, 6
    push si
    push di
    mov word ptr [bp-2], 0
    xor di, di
    jmp short loc_19c3
loc_1975:
    mov ax, di
    shl ax, 1
    les bx, dword ptr ds:[v_ds_8212]
    add bx, ax
    cmp word ptr es:[bx], 273h
    jl loc_19c2
    mov ax, di
    shl ax, 1
    les bx, dword ptr ds:[v_ds_821a]
    add bx, ax
    mov ax, word ptr es:[bx]
    inc ax
    shr ax, 1
    mov dx, word ptr [bp-2]
    shl dx, 1
    mov bx, word ptr ds:[v_ds_821a]
    add bx, dx
    mov word ptr es:[bx], ax
    mov ax, di
    shl ax, 1
    les bx, dword ptr ds:[v_ds_8212]
    add bx, ax
    mov ax, word ptr es:[bx]
    mov dx, word ptr [bp-2]
    shl dx, 1
    mov bx, word ptr ds:[v_ds_8212]
    add bx, dx
    mov word ptr es:[bx], ax
    inc word ptr [bp-2]
loc_19c2:
    inc di
loc_19c3:
    cmp di, 273h
    jl loc_1975
    xor di, di
    mov word ptr [bp-2], 13ah
    jmp near ptr loc_1a90
loc_19d3:
    mov ax, di
    inc ax
    mov cx, ax
    mov ax, di
    shl ax, 1
    les bx, dword ptr ds:[v_ds_821a]
    add bx, ax
    mov ax, word ptr es:[bx]
    mov dx, cx
    shl dx, 1
    mov bx, word ptr ds:[v_ds_821a]
    add bx, dx
    add ax, word ptr es:[bx]
    mov dx, word ptr [bp-2]
    shl dx, 1
    mov bx, word ptr ds:[v_ds_821a]
    add bx, dx
    mov word ptr es:[bx], ax
    mov word ptr [bp-4], ax
    mov ax, word ptr [bp-2]
    dec ax
    mov cx, ax
    jmp short loc_1a0c
loc_1a0b:
    dec cx
loc_1a0c:
    mov ax, cx
    shl ax, 1
    les bx, dword ptr ds:[v_ds_821a]
    add bx, ax
    mov ax, word ptr es:[bx]
    cmp ax, word ptr [bp-4]
    ja loc_1a0b
    inc cx
    mov ax, word ptr [bp-2]
    sub ax, cx
    shl ax, 1
    mov word ptr [bp-6], ax
    dec ax
    mov si, ax
    jmp short loc_1a69
loc_1a2e:
    mov ax, cx
    add ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_ds_821a]
    add bx, ax
    mov ax, word ptr es:[bx]
    mov bx, cx
    add bx, si
    shl bx, 1
    add bx, word ptr ds:[v_ds_821a]
    mov word ptr es:[bx+2], ax
    mov ax, cx
    add ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_ds_8212]
    add bx, ax
    mov ax, word ptr es:[bx]
    mov bx, cx
    add bx, si
    shl bx, 1
    add bx, word ptr ds:[v_ds_8212]
    mov word ptr es:[bx+2], ax
    dec si
loc_1a69:
    or si, si
    jge loc_1a2e
    mov ax, cx
    shl ax, 1
    les bx, dword ptr ds:[v_ds_821a]
    add bx, ax
    mov ax, word ptr [bp-4]
    mov word ptr es:[bx], ax
    mov ax, cx
    shl ax, 1
    les bx, dword ptr ds:[v_ds_8212]
    add bx, ax
    mov word ptr es:[bx], di
    add di, 2
    inc word ptr [bp-2]
loc_1a90:
    cmp word ptr [bp-2], 273h
    jge loc_1a9a
    jmp near ptr loc_19d3
loc_1a9a:
    xor di, di
    jmp short loc_1ad5
loc_1a9e:
    mov ax, di
    shl ax, 1
    les bx, dword ptr ds:[v_ds_8212]
    add bx, ax
    mov ax, word ptr es:[bx]
    mov cx, ax
    cmp ax, 273h
    jl loc_1abf
    shl ax, 1
    les bx, dword ptr ds:[v_ds_8216]
    add bx, ax
    mov word ptr es:[bx], di
    jmp short loc_1ad4
loc_1abf:
    mov bx, cx
    shl bx, 1
    mov es, word ptr ds:[v_ds_8218]
    add bx, word ptr ds:[v_ds_8216]
    mov ax, di
    mov word ptr es:[bx+2], ax
    mov word ptr es:[bx], ax
loc_1ad4:
    inc di
loc_1ad5:
    cmp di, 273h
    jl loc_1a9e
    pop di
    pop si
    mov sp, bp
    pop bp
    ret

; 1AE1
update_tree:
    push bp
    mov bp, sp
    sub sp, 4
    push si
    push di
    les bx, dword ptr ds:[v_ds_821a]
    cmp word ptr es:[bx+4e4h], 8000h
    jne loc_1af9
    call halve_frequencies
loc_1af9:
    mov bx, word ptr [bp+4]
    shl bx, 1
    mov es, word ptr ds:[v_ds_8218]
    add bx, word ptr ds:[v_ds_8216]
    mov ax, word ptr es:[bx+4e6h]
    mov word ptr [bp+4], ax
loc_1b0e:
    mov ax, word ptr [bp+4]
    shl ax, 1
    les bx, dword ptr ds:[v_ds_821a]
    add bx, ax
    inc word ptr es:[bx]
    mov ax, word ptr es:[bx]
    mov word ptr [bp-2], ax
    mov ax, word ptr [bp+4]
    inc ax
    mov si, ax
    shl ax, 1
    mov bx, word ptr ds:[v_ds_821a]
    add bx, ax
    mov ax, word ptr es:[bx]
    cmp ax, word ptr [bp-2]
    jb loc_1b3b
    jmp near ptr loc_1bdf
loc_1b3b:
    inc si
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_ds_821a]
    add bx, ax
    mov ax, word ptr es:[bx]
    cmp ax, word ptr [bp-2]
    jb loc_1b3b
    dec si
    mov ax, si
    shl ax, 1
    mov bx, word ptr ds:[v_ds_821a]
    add bx, ax
    mov ax, word ptr es:[bx]
    mov dx, word ptr [bp+4]
    shl dx, 1
    mov bx, word ptr ds:[v_ds_821a]
    add bx, dx
    mov word ptr es:[bx], ax
    mov ax, si
    shl ax, 1
    mov bx, word ptr ds:[v_ds_821a]
    add bx, ax
    mov ax, word ptr [bp-2]
    mov word ptr es:[bx], ax
    mov ax, word ptr [bp+4]
    shl ax, 1
    les bx, dword ptr ds:[v_ds_8212]
    add bx, ax
    mov ax, word ptr es:[bx]
    mov word ptr [bp-4], ax
    shl ax, 1
    les bx, dword ptr ds:[v_ds_8216]
    add bx, ax
    mov word ptr es:[bx], si
    cmp word ptr [bp-4], 273h
    jge loc_1ba1
    mov word ptr es:[bx+2], si
loc_1ba1:
    mov ax, si
    shl ax, 1
    les bx, dword ptr ds:[v_ds_8212]
    add bx, ax
    mov di, word ptr es:[bx]
    mov ax, word ptr [bp-4]
    mov word ptr es:[bx], ax
    mov ax, di
    shl ax, 1
    les bx, dword ptr ds:[v_ds_8216]
    add bx, ax
    mov ax, word ptr [bp+4]
    mov word ptr es:[bx], ax
    cmp di, 273h
    jge loc_1bce
    mov word ptr es:[bx+2], ax
loc_1bce:
    mov ax, word ptr [bp+4]
    shl ax, 1
    les bx, dword ptr ds:[v_ds_8212]
    add bx, ax
    mov word ptr es:[bx], di
    mov word ptr [bp+4], si
loc_1bdf:
    mov ax, word ptr [bp+4]
    shl ax, 1
    les bx, dword ptr ds:[v_ds_8216]
    add bx, ax
    mov ax, word ptr es:[bx]
    mov word ptr [bp+4], ax
    or ax, ax
    je loc_1bf7
    jmp near ptr loc_1b0e
loc_1bf7:
    pop di
    pop si
    mov sp, bp
    pop bp
    ret

; 1BFD
encode_symbol:
    push bp
    mov bp, sp
    sub sp, 2
    push si
    push di
    xor si, si
    mov ax, word ptr [bp+4]
    add ax, 273h
    shl ax, 1
    les bx, dword ptr ds:[v_ds_8216]
    add bx, ax
    mov di, word ptr es:[bx]
    mov word ptr [bp-2], 0
loc_1c1d:
    shr si, 1
    test di, 1
    je loc_1c29
    add si, 8000h
loc_1c29:
    inc word ptr [bp-2]
    mov ax, di
    shl ax, 1
    les bx, dword ptr ds:[v_ds_8216]
    add bx, ax
    mov ax, word ptr es:[bx]
    mov di, ax
    cmp ax, 272h
    jne loc_1c1d
    push si
    push word ptr [bp-2]
    call emit_bits
    add sp, 4
    mov word ptr ds:[v_ds_8210], si
    mov ax, word ptr [bp-2]
    mov word ptr ds:[v_ds_820e], ax
    push word ptr [bp+4]
    call update_tree
    add sp, 2
    pop di
    pop si
    mov sp, bp
    pop bp
    ret

; 1C63
encode_distance:
    push bp
    mov bp, sp
    push si
    push di
    mov di, word ptr [bp+4]
    mov ax, di
    mov cl, 6
    shr ax, cl
    mov si, ax
    mov al, byte ptr [si+v_position_codes]
    mov ah, 0
    mov cl, 8
    shl ax, cl
    push ax
    mov al, byte ptr [si+v_position_lengths]
    mov ah, 0
    push ax
    call emit_bits
    add sp, 4
    mov ax, di
    and ax, 3fh
    mov cl, 0ah
    shl ax, cl
    push ax
    mov ax, 6
    push ax
    call emit_bits
    add sp, 4
    pop di
    pop si
    pop bp
    ret

; 1CA3
finish_bits:
    push bp
    mov bp, sp
    cmp byte ptr ds:[v_lzh_write_count], 0
    je loc_1cbb
    mov ax, word ptr ds:[v_lzh_write_buffer]
    mov cl, 8
    shr ax, cl
    push ax
    call put_encoded_byte
    add sp, 2
loc_1cbb:
    pop bp
    ret

; 1CBD
decode_symbol:
    push bp
    mov bp, sp
    push si
    les bx, dword ptr ds:[v_ds_8212]
    mov si, word ptr es:[bx+4e4h]
    jmp short loc_1cde
loc_1ccc:
    call read_bit
    mov dx, si
    add dx, ax
    shl dx, 1
    les bx, dword ptr ds:[v_ds_8212]
    add bx, dx
    mov si, word ptr es:[bx]
loc_1cde:
    cmp si, 273h
    jb loc_1ccc
    sub si, 273h
    push si
    call update_tree
    add sp, 2
    mov ax, si
    pop si
    pop bp
    ret

; 1CF4
decode_distance:
    push bp
    mov bp, sp
    sub sp, 2
    push si
    push di
    call read_bits
    mov si, ax
    mov al, byte ptr [si+v_decode_positions]
    mov ah, 0
    mov cl, 6
    shl ax, cl
    mov word ptr [bp-2], ax
    mov al, byte ptr [si+v_decode_lengths]
    mov ah, 0
    mov di, ax
    sub di, 2
    jmp short loc_1d26
loc_1d1b:
    call read_bit
    mov dx, si
    shl dx, 1
    add dx, ax
    mov si, dx
loc_1d26:
    mov ax, di
    dec di
    or ax, ax
    jne loc_1d1b
    mov ax, si
    and ax, 3fh
    push ax
    mov ax, word ptr [bp-2]
    pop dx
    or ax, dx
    pop di
    pop si
    mov sp, bp
    pop bp
    ret

; 1D3F
compress_lzh:
    push bp
    mov bp, sp
    sub sp, 4
    push si
    push di
    mov bx, word ptr ds:[v_active_stream]
    mov al, byte ptr [bx+1bh]
    mov ah, 0
    mov word ptr [bp-2], ax
    mov al, byte ptr [bx+1ah]
    mov ah, 0
    mov di, ax
    mov si, word ptr ds:[v_stream_buffer]
    mov ax, word ptr [bp-2]
    mov word ptr [bp-4], ax
    cmp word ptr ds:[v_ds_821e], 0
    je loc_1d6e
    jmp near ptr loc_1e42
loc_1d6e:
    cmp word ptr ds:[v_ds_81ee], 0
    jne loc_1dae
    call init_huffman
    call start_dictionary
    mov word ptr ds:[v_ds_81f8], 0
    mov word ptr ds:[v_ds_81f6], 0fc4h
    mov ax, word ptr ds:[v_ds_81f8]
    mov word ptr ds:[v_ds_81f0], ax
    jmp short loc_1d9f
loc_1d8f:
    les bx, dword ptr ds:[v_window_ptr]
    add bx, word ptr ds:[v_ds_81f0]
    mov byte ptr es:[bx], 20h
    inc word ptr ds:[v_ds_81f0]
loc_1d9f:
    mov ax, word ptr ds:[v_ds_81f0]
    cmp ax, word ptr ds:[v_ds_81f6]
    jl loc_1d8f
    mov word ptr ds:[v_ds_81f4], 0
loc_1dae:
    mov word ptr ds:[v_ds_81ee], 0
    jmp short loc_1de2
loc_1db6:
    mov bx, word ptr [bp-4]
    mov al, byte ptr [bx+si]
    mov bx, word ptr ds:[v_ds_81f6]
    add bx, word ptr ds:[v_ds_81f4]
    mov es, word ptr ds:[v_window_ptr+2]
    add bx, word ptr ds:[v_window_ptr]
    mov byte ptr es:[bx], al
    inc word ptr [bp-4]
    mov bx, 80h
    mov ax, word ptr [bp-4]
    xor dx, dx
    div bx
    mov word ptr [bp-4], dx
    inc word ptr ds:[v_ds_81f4]
loc_1de2:
    cmp word ptr ds:[v_ds_81f4], 3ch
    jge loc_1dee
    cmp word ptr [bp-4], di
    jne loc_1db6
loc_1dee:
    cmp word ptr [bp-4], di
    jne loc_1e11
    cmp word ptr [bp+4], 0
    jne loc_1e11
    mov word ptr ds:[v_ds_81ee], 1
    mov bx, word ptr ds:[v_active_stream]
    mov al, byte ptr [bp-4]
    mov byte ptr [bx+1bh], al
    xor ax, ax
    pop di
    pop si
    mov sp, bp
    pop bp
    ret
loc_1e11:
    mov word ptr ds:[v_ds_81f0], 1
    jmp short loc_1e2b
loc_1e19:
    mov ax, word ptr ds:[v_ds_81f6]
    sub ax, word ptr ds:[v_ds_81f0]
    push ax
    call insert_string
    add sp, 2
    inc word ptr ds:[v_ds_81f0]
loc_1e2b:
    cmp word ptr ds:[v_ds_81f0], 3ch
    jle loc_1e19
    push word ptr ds:[v_ds_81f6]
    call insert_string
    add sp, 2
    mov word ptr ds:[v_ds_821e], 1
loc_1e42:
    cmp word ptr ds:[v_ds_81ee], 0
    jne loc_1e9e
    mov ax, word ptr ds:[v_ds_822e]
    cmp ax, word ptr ds:[v_ds_81f4]
    jle loc_1e58
    mov ax, word ptr ds:[v_ds_81f4]
    mov word ptr ds:[v_ds_822e], ax
loc_1e58:
    cmp word ptr ds:[v_ds_822e], 2
    jg loc_1e7b
    mov word ptr ds:[v_ds_822e], 1
    les bx, dword ptr ds:[v_window_ptr]
    add bx, word ptr ds:[v_ds_81f6]
    mov al, byte ptr es:[bx]
    mov ah, 0
    push ax
    call encode_symbol
    add sp, 2
    jmp short loc_1e92
loc_1e7b:
    mov ax, word ptr ds:[v_ds_822e]
    add ax, 0fdh
    push ax
    call encode_symbol
    add sp, 2
    push word ptr ds:[v_ds_8230]
    call encode_distance
    add sp, 2
loc_1e92:
    mov ax, word ptr ds:[v_ds_822e]
    mov word ptr ds:[v_ds_81fa], ax
    mov word ptr ds:[v_ds_81f0], 0
loc_1e9e:
    mov word ptr ds:[v_ds_81ee], 0
    jmp short loc_1f0b
loc_1ea6:
    mov bx, word ptr [bp-4]
    mov al, byte ptr [bx+si]
    mov ah, 0
    mov word ptr ds:[v_ds_81f2], ax
    inc word ptr [bp-4]
    mov bx, 80h
    mov ax, word ptr [bp-4]
    xor dx, dx
    div bx
    mov word ptr [bp-4], dx
    push word ptr ds:[v_ds_81f8]
    call delete_string
    add sp, 2
    les bx, dword ptr ds:[v_window_ptr]
    add bx, word ptr ds:[v_ds_81f8]
    mov al, byte ptr ds:[v_ds_81f2]
    mov byte ptr es:[bx], al
    cmp word ptr ds:[v_ds_81f8], 3bh
    jge loc_1eec
    mov bx, word ptr ds:[v_ds_81f8]
    add bx, word ptr ds:[v_window_ptr]
    mov byte ptr es:[bx+1000h], al
loc_1eec:
    mov ax, word ptr ds:[v_ds_81f8]
    inc ax
    and ax, 0fffh
    mov word ptr ds:[v_ds_81f8], ax
    mov ax, word ptr ds:[v_ds_81f6]
    inc ax
    and ax, 0fffh
    mov word ptr ds:[v_ds_81f6], ax
    push ax
    call insert_string
    add sp, 2
    inc word ptr ds:[v_ds_81f0]
loc_1f0b:
    mov ax, word ptr ds:[v_ds_81f0]
    cmp ax, word ptr ds:[v_ds_81fa]
    jge loc_1f19
    cmp word ptr [bp-4], di
    jne loc_1ea6
loc_1f19:
    cmp word ptr [bp-4], di
    jne loc_1f69
    cmp word ptr [bp+4], 0
    jne loc_1f69
    mov word ptr ds:[v_ds_81ee], 1
    mov bx, word ptr ds:[v_active_stream]
    mov al, byte ptr [bp-4]
    mov byte ptr [bx+1bh], al
    xor ax, ax
    pop di
    pop si
    mov sp, bp
    pop bp
    ret
    jmp short loc_1f69
loc_1f3e:
    push word ptr ds:[v_ds_81f8]
    call delete_string
    add sp, 2
    mov ax, word ptr ds:[v_ds_81f8]
    inc ax
    and ax, 0fffh
    mov word ptr ds:[v_ds_81f8], ax
    mov ax, word ptr ds:[v_ds_81f6]
    inc ax
    and ax, 0fffh
    mov word ptr ds:[v_ds_81f6], ax
    dec word ptr ds:[v_ds_81f4]
    je loc_1f69
    push ax
    call insert_string
    add sp, 2
loc_1f69:
    mov ax, word ptr ds:[v_ds_81f0]
    inc word ptr ds:[v_ds_81f0]
    cmp ax, word ptr ds:[v_ds_81fa]
    jl loc_1f3e
    cmp word ptr ds:[v_ds_81f4], 0
    jle loc_1f80
    jmp near ptr loc_1e42
loc_1f80:
    call finish_bits
    mov bx, word ptr ds:[v_active_stream]
    mov al, byte ptr [bp-4]
    mov byte ptr [bx+1bh], al
    xor ax, ax
    pop di
    pop si
    mov sp, bp
    pop bp
    ret

; 1F95. Resume interrupted matches without losing the position in the window.
_decompress_lzh:
    push bp
    mov bp, sp
    sub sp, 2
    push si
    cmp word ptr ds:[v_ds_8220], 0
    je loc_1fa6
    jmp near ptr loc_20ea
loc_1fa6:
    mov word ptr ds:[v_lzh_pending], 0
    call init_huffman
    mov word ptr ds:[v_ds_81fe], 0
    jmp short loc_1fc7
loc_1fb7:
    les bx, dword ptr ds:[v_window_ptr]
    add bx, word ptr ds:[v_ds_81fe]
    mov byte ptr es:[bx], 20h
    inc word ptr ds:[v_ds_81fe]
loc_1fc7:
    cmp word ptr ds:[v_ds_81fe], 0fc4h
    jl loc_1fb7
    mov word ptr ds:[v_window_index], 0fc4h
    mov word ptr ds:[v_output_size+2], 0
    mov word ptr ds:[v_output_size], 0
    mov bx, word ptr ds:[v_active_stream]
    mov ax, word ptr [bx+14h]
    mov dx, word ptr [bx+12h]
    mov word ptr ds:[v_output_limit+2], ax
    mov word ptr ds:[v_output_limit], dx
    mov word ptr ds:[v_ds_8220], 1
    jmp near ptr loc_20ea
    jmp near ptr loc_20ea
loc_1ffe:
    cmp word ptr ds:[v_lzh_pending], 0
    jne loc_2048
    call decode_symbol
    mov word ptr [bp-2], ax
    cmp word ptr [bp-2], 100h
    jge loc_2048
    push ax
    call put_stream_byte
    add sp, 2
    mov si, ax
    les bx, dword ptr ds:[v_window_ptr]
    add bx, word ptr ds:[v_window_index]
    mov al, byte ptr [bp-2]
    mov byte ptr es:[bx], al
    inc word ptr ds:[v_window_index]
    and word ptr ds:[v_window_index], 0fffh
    add word ptr ds:[v_output_size], 1
    adc word ptr ds:[v_output_size+2], 0
    or si, si
    jne loc_2048
    xor ax, ax
    pop si
    mov sp, bp
    pop bp
    ret
loc_2048:
    cmp word ptr [bp-2], 100h
    jge loc_2059
    cmp word ptr ds:[v_lzh_pending], 0
    jne loc_2059
    jmp near ptr loc_20ea
loc_2059:
    cmp word ptr ds:[v_lzh_pending], 0
    jne loc_2081
    call decode_distance
    mov dx, word ptr ds:[v_window_index]
    sub dx, ax
    dec dx
    and dx, 0fffh
    mov word ptr ds:[v_ds_81fe], dx
    mov ax, word ptr [bp-2]
    add ax, 0ff03h
    mov word ptr ds:[v_lzh_match_length], ax
    mov word ptr ds:[v_lzh_match_index], 0
loc_2081:
    mov word ptr ds:[v_lzh_pending], 0
    jmp short loc_20e1
loc_2089:
    mov ax, word ptr ds:[v_ds_81fe]
    add ax, word ptr ds:[v_lzh_match_index]
    and ax, 0fffh
    les bx, dword ptr ds:[v_window_ptr]
    add bx, ax
    mov al, byte ptr es:[bx]
    mov ah, 0
    mov word ptr [bp-2], ax
    push ax
    call put_stream_byte
    add sp, 2
    mov si, ax
    les bx, dword ptr ds:[v_window_ptr]
    add bx, word ptr ds:[v_window_index]
    mov al, byte ptr [bp-2]
    mov byte ptr es:[bx], al
    inc word ptr ds:[v_window_index]
    and word ptr ds:[v_window_index], 0fffh
    add word ptr ds:[v_output_size], 1
    adc word ptr ds:[v_output_size+2], 0
    inc word ptr ds:[v_lzh_match_index]
    or si, si
    jne loc_20e1
    mov word ptr ds:[v_lzh_pending], 1
    xor ax, ax
    pop si
    mov sp, bp
    pop bp
    ret
loc_20e1:
    mov ax, word ptr ds:[v_lzh_match_index]
    cmp ax, word ptr ds:[v_lzh_match_length]
    jl loc_2089
loc_20ea:
    mov ax, word ptr ds:[v_output_size+2]
    mov dx, word ptr ds:[v_output_size]
    cmp ax, word ptr ds:[v_output_limit+2]
    jge loc_20fa
    jmp near ptr loc_1ffe
loc_20fa:
    jne loc_2105
    cmp dx, word ptr ds:[v_output_limit]
    jae loc_2105
    jmp near ptr loc_1ffe
loc_2105:
    xor ax, ax
    pop si
    mov sp, bp
    pop bp
    ret

VIDEO_TEXT ends
end
