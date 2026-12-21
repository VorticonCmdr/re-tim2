; 0ADD:6EBB. Font resource loader and storage release.
.286
include video.inc

extrn _alloc_pixels:far
extrn _bank_size:far
extrn _close_bank:far
extrn _close_sound_stream:far
extrn _find_chunk:far
extrn _free_pixels:far
extrn _game_free:far
extrn _game_malloc:far
extrn _is_bank:far
extrn _open_bank:far
extrn _open_sound_stream:far
extrn _read_sound_stream:far
extrn _resource_read:far
extrn _sound_stream_size:far
extrn font_loaded:far

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

public _read_font
public _discard_font

; 6EBB
_read_font:
    push bp
    mov bp, sp
    sub sp, 0eh
    push si
    push di
    mov di, word ptr [bp+6]
    mov si, 2
    jmp short loc_6ecc
loc_6ecb:
    inc si
loc_6ecc:
    mov bx, si
    shl bx, 1
    shl bx, 1
    mov ax, word ptr [bx+v_font_data]
    or ax, word ptr [bx+v_font_data_seg]
    je loc_6ee1
    cmp si, 14h
    jl loc_6ecb
loc_6ee1:
    cmp si, 14h
    jl loc_6ee9
    jmp near ptr loc_7230
loc_6ee9:
    push di
    call _is_bank
    add sp, 2
    or ax, ax
    jne loc_6f08
    mov word ptr [bp-2], 1
    push di
    call _open_bank
    add sp, 2
    mov di, ax
    jmp short loc_6f0d
loc_6f08:
    mov word ptr [bp-2], 0
loc_6f0d:
    xor ax, ax
    push ax
    push word ptr ds:[v_ds_5838]
    push di
    call _find_chunk
    add sp, 6
    cmp dx, -1
    jne loc_6f2a
    cmp ax, 0ffffh
    jne loc_6f2a
    jmp near ptr loc_721b
loc_6f2a:
    push di
    mov ax, 1
    push ax
    push ax
    mov ax, si
    add ax, v_font_width
    push ax
    call _resource_read
    add sp, 8
    cmp byte ptr [si+v_font_width], 0fdh
    je loc_6f4f
    cmp byte ptr [si+v_font_width], 0ffh
    je loc_6f4f
    jmp near ptr loc_70fa
loc_6f4f:
    mov al, byte ptr [si+v_font_width]
    neg al
    mov byte ptr [si+v_ds_8a92], al
    push di
    mov ax, 1
    push ax
    push ax
    mov ax, si
    add ax, v_font_width
    push ax
    call _resource_read
    add sp, 8
    push di
    mov ax, 1
    push ax
    push ax
    mov ax, si
    add ax, v_font_height
    push ax
    call _resource_read
    add sp, 8
    push di
    mov ax, 1
    push ax
    push ax
    mov ax, si
    add ax, v_ds_8b96
    push ax
    call _resource_read
    add sp, 8
    push di
    mov ax, 1
    push ax
    push ax
    mov ax, si
    add ax, v_ds_45ac
    push ax
    call _resource_read
    add sp, 8
    push di
    mov ax, 1
    push ax
    push ax
    mov ax, si
    add ax, v_ds_45c0
    push ax
    call _resource_read
    add sp, 8
    push di
    mov ax, 2
    push ax
    mov ax, 1
    push ax
    lea ax, [bp-4]
    push ax
    call _resource_read
    add sp, 8
    push di
    call _bank_size
    add sp, 2
    push dx
    push ax
    mov ax, 583fh
    push ax
    push di
    mov ax, 0ffffh
    push ax
    call _open_sound_stream
    add sp, 0ah
    mov word ptr [bp-6], ax
    or ax, ax
    jge loc_6ffa
    mov ax, 1
    jmp short loc_6ffc
loc_6ffa:
    xor ax, ax
loc_6ffc:
    mov word ptr [bp-8], ax
    cmp word ptr [bp-8], 0
    jne loc_701f
    push word ptr [bp-6]
    call _sound_stream_size
    add sp, 2
    cmp ax, word ptr [bp-4]
    je loc_701a
    mov ax, 1
    jmp short loc_701c
loc_701a:
    xor ax, ax
loc_701c:
    mov word ptr [bp-8], ax
loc_701f:
    cmp word ptr [bp-8], 0
    jne loc_7049
    xor ax, ax
    push ax
    push ax
    push ax
    push word ptr [bp-4]
    call _alloc_pixels
    add sp, 8
    mov word ptr [bp-0ah], dx
    mov word ptr [bp-0ch], ax
    or ax, dx
    jne loc_7044
    mov ax, 1
    jmp short loc_7046
loc_7044:
    xor ax, ax
loc_7046:
    mov word ptr [bp-8], ax
loc_7049:
    cmp word ptr [bp-8], 0
    jne loc_7072
    push word ptr [bp-4]
    push word ptr [bp-0ah]
    push word ptr [bp-0ch]
    push word ptr [bp-6]
    call _read_sound_stream
    add sp, 8
    cmp ax, word ptr [bp-4]
    je loc_706d
    mov ax, 1
    jmp short loc_706f
loc_706d:
    xor ax, ax
loc_706f:
    mov word ptr [bp-8], ax
loc_7072:
    cmp word ptr [bp-8], 0
    jne loc_70c8
    mov bx, si
    shl bx, 1
    shl bx, 1
    mov ax, word ptr [bp-0ah]
    mov dx, word ptr [bp-0ch]
    mov word ptr [bx+v_glyph_widths_seg], ax
    mov word ptr [bx+v_glyph_widths], dx
    mov al, byte ptr [si+v_ds_45c0]
    mov ah, 0
    shl ax, 1
    add word ptr [bp-0ch], ax
    mov bx, si
    shl bx, 1
    shl bx, 1
    mov ax, word ptr [bp-0ah]
    mov dx, word ptr [bp-0ch]
    mov word ptr [bx+v_glyph_offsets_seg], ax
    mov word ptr [bx+v_glyph_offsets], dx
    mov al, byte ptr [si+v_ds_45c0]
    mov ah, 0
    add word ptr [bp-0ch], ax
    mov bx, si
    shl bx, 1
    shl bx, 1
    mov ax, word ptr [bp-0ah]
    mov dx, word ptr [bp-0ch]
    mov word ptr [bx+v_font_data_seg], ax
    mov word ptr [bx+v_font_data], dx
loc_70c8:
    push word ptr [bp-6]
    call _close_sound_stream
    add sp, 2
    cmp word ptr [bp-8], 0
    jne loc_70dc
    jmp near ptr loc_721d
loc_70dc:
    mov ax, word ptr [bp-0ch]
    or ax, word ptr [bp-0ah]
    je loc_70f2
    push word ptr [bp-0ah]
    push word ptr [bp-0ch]
    call _free_pixels
    add sp, 4
loc_70f2:
    xor si, si
    jmp near ptr loc_721d
    jmp near ptr loc_721d
loc_70fa:
    cmp byte ptr [si+v_font_width], 0feh
    jne loc_7125
    mov byte ptr [si+v_ds_8a92], 2
    push di
    mov ax, 1
    push ax
    push ax
    mov ax, si
    add ax, v_font_width
    push ax
    call _resource_read
    add sp, 8
    mov al, byte ptr [si+v_font_width]
    mov ah, 0
    mov word ptr [bp-4], ax
    jmp short loc_713c
loc_7125:
    mov byte ptr [si+v_ds_8a92], 0
    mov al, byte ptr [si+v_font_width]
    mov ah, 0
    add ax, 7
    sar ax, 1
    sar ax, 1
    sar ax, 1
    mov word ptr [bp-4], ax
loc_713c:
    push di
    mov ax, 1
    push ax
    push ax
    mov ax, si
    add ax, v_font_height
    push ax
    call _resource_read
    add sp, 8
    push di
    mov ax, 1
    push ax
    push ax
    mov ax, si
    add ax, v_ds_45ac
    push ax
    call _resource_read
    add sp, 8
    push di
    mov ax, 1
    push ax
    push ax
    mov ax, si
    add ax, v_ds_45c0
    push ax
    call _resource_read
    add sp, 8
    mov al, byte ptr [si+v_font_height]
    mov ah, 0
    mov dl, byte ptr [si+v_ds_45c0]
    mov dh, 0
    imul dx
    push ax
    mov ax, word ptr [bp-4]
    pop dx
    imul dx
    mov word ptr [bp-4], ax
    push ax
    call _game_malloc
    add sp, 2
    mov word ptr [bp-0eh], ax
    or ax, ax
    jne loc_71a5
    mov ax, 1
    jmp short loc_71a7
loc_71a5:
    xor ax, ax
loc_71a7:
    mov word ptr [bp-8], ax
    cmp word ptr [bp-8], 0
    jne loc_71c3
    push di
    mov ax, 1
    push ax
    push word ptr [bp-4]
    push word ptr [bp-0eh]
    call _resource_read
    add sp, 8
loc_71c3:
    cmp word ptr [bp-8], 0
    jne loc_71fe
    mov ax, word ptr [bp-0eh]
    mov bx, si
    shl bx, 1
    shl bx, 1
    mov word ptr [bx+v_font_data_seg], ds
    mov word ptr [bx+v_font_data], ax
    mov bx, si
    shl bx, 1
    shl bx, 1
    mov word ptr [bx+v_glyph_widths_seg], 0
    mov word ptr [bx+v_glyph_widths], 0
    mov bx, si
    shl bx, 1
    shl bx, 1
    mov word ptr [bx+v_glyph_offsets_seg], 0
    mov word ptr [bx+v_glyph_offsets], 0
loc_71fe:
    cmp word ptr [bp-8], 0
    je loc_721d
    cmp word ptr [bp-0eh], 0
    je loc_7215
    push word ptr [bp-0eh]
    call _game_free
    add sp, 2
loc_7215:
    xor si, si
    jmp short loc_721d
    jmp short loc_721d
loc_721b:
    xor si, si
loc_721d:
    cmp word ptr [bp-2], 0
    je loc_7232
    push di
    call _close_bank
    add sp, 2
    jmp short loc_7232
    jmp short loc_7232
loc_7230:
    xor si, si
loc_7232:
    mov ax, si
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

; 723A
_discard_font:
    push bp
    mov bp, sp
    push si
    mov si, word ptr [bp+6]
    push si
    call font_loaded
    add sp, 2
    or ax, ax
    jne loc_7251
    jmp near ptr loc_731c
loc_7251:
    mov bx, si
    shl bx, 1
    shl bx, 1
    mov ax, word ptr [bx+v_font_data_seg]
    mov dx, word ptr [bx+v_font_data]
    cmp ax, word ptr ds:[v_font_data_seg]
    jne loc_72a7
    cmp dx, word ptr ds:[v_font_data]
    jne loc_72a7
    mov byte ptr ds:[v_ds_8a92], 0
    mov al, 0
    mov byte ptr ds:[v_ds_45c0], al
    mov byte ptr ds:[v_ds_45ac], al
    mov al, 0
    mov byte ptr ds:[v_ds_8b96], al
    mov byte ptr ds:[v_font_height], al
    mov byte ptr ds:[v_font_width], al
    mov word ptr ds:[v_glyph_widths_seg], 0
    mov word ptr ds:[v_glyph_widths], 0
    mov word ptr ds:[v_glyph_offsets_seg], 0
    mov word ptr ds:[v_glyph_offsets], 0
    mov word ptr ds:[v_font_data_seg], 0
    mov word ptr ds:[v_font_data], 0
loc_72a7:
    mov bx, si
    shl bx, 1
    shl bx, 1
    mov ax, word ptr [bx+v_glyph_widths]
    or ax, word ptr [bx+v_glyph_widths_seg]
    je loc_72cf
    mov bx, si
    shl bx, 1
    shl bx, 1
    push word ptr [bx+v_glyph_widths_seg]
    push word ptr [bx+v_glyph_widths]
    call _free_pixels
    add sp, 4
    jmp short loc_72e1
loc_72cf:
    mov bx, si
    shl bx, 1
    shl bx, 1
    push word ptr [bx+v_font_data]
    call _game_free
    add sp, 2
loc_72e1:
    mov byte ptr [si+v_ds_8a92], 0
    mov bx, si
    shl bx, 1
    shl bx, 1
    mov word ptr [bx+v_font_data_seg], 0
    mov word ptr [bx+v_font_data], 0
    mov bx, si
    shl bx, 1
    shl bx, 1
    mov word ptr [bx+v_glyph_widths_seg], 0
    mov word ptr [bx+v_glyph_widths], 0
    mov bx, si
    shl bx, 1
    shl bx, 1
    mov word ptr [bx+v_glyph_offsets_seg], 0
    mov word ptr [bx+v_glyph_offsets], 0
loc_731c:
    pop si
    pop bp
    retf

VIDEO_TEXT ends
end
