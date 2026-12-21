; 0ADD:210C. Video entry vectors, planar registers and palette resources.
.286
include video.inc

extrn _alloc_pixels:far
extrn _close_bank:far
extrn _find_chunk:far
extrn _free_pixels:far
extrn _is_bank:far
extrn _open_bank:far
extrn _resource_read:far
extrn move_far:far

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

public _draw_planar
public _draw_scaled
public _setup_vga
public _video_noop
public _load_palette
public _set_palette
public _free_palette

; 210C
page_vector:
    jmp dword ptr ds:[v_drv_page]

; 2110
_draw_planar:
    jmp dword ptr ds:[v_drv_draw_planar]

; 2114
_draw_scaled:
    jmp dword ptr ds:[v_drv_draw_scaled]

; 2118
sprite_vector:
    jmp dword ptr ds:[v_drv_sprite]

; 211C. In planar mode, set the bit mask and enable all four VGA planes.
_setup_vga:
    cmp byte ptr ds:[v_color_mask], 10h
    jne loc_2135
    mov ax, 205h
    mov dx, 3ceh
    out dx, ax
    mov ax, 0ff08h
    out dx, ax
    mov dx, 3c4h
    mov ax, 0f02h
    out dx, ax
loc_2135:
    retf

; 2136
_video_noop:
    retf

; 2137
_load_palette:
    push bp
    mov bp, sp
    sub sp, 34ah
    push si
    push di
    mov word ptr [bp-8], 0
    mov word ptr [bp-0ah], 0
    mov al, byte ptr ds:[v_video_mode]
    cbw
    shl ax, 1
    mov bx, ax
    mov ax, word ptr [bx+v_ds_5126]
    mov word ptr ds:[v_ds_5124], ax
    mov di, 1
    jmp short loc_215f
loc_215e:
    inc di
loc_215f:
    mov bx, di
    shl bx, 1
    shl bx, 1
    mov ax, word ptr [bx+v_ds_46ee]
    or ax, word ptr [bx+v_ds_46f0]
    je loc_2174
    cmp di, 0ah
    jl loc_215e
loc_2174:
    cmp di, 0ah
    jl loc_217c
    jmp near ptr loc_231c
loc_217c:
    push word ptr [bp+6]
    call _is_bank
    add sp, 2
    or ax, ax
    jne loc_21a0
    mov word ptr [bp-2], 1
    push word ptr [bp+6]
    call _open_bank
    add sp, 2
    mov word ptr [bp+6], ax
    jmp short loc_21a5
loc_21a0:
    mov word ptr [bp-2], 0
loc_21a5:
    xor ax, ax
    push ax
    mov al, byte ptr ds:[v_video_mode]
    cbw
    shl ax, 1
    mov bx, ax
    push word ptr [bx+v_ds_5164]
    push word ptr [bp+6]
    call _find_chunk
    add sp, 6
    cmp dx, -1
    jne loc_21c9
    cmp ax, 0ffffh
    je loc_2220
loc_21c9:
    xor ax, ax
    push ax
    push ax
    mov ax, word ptr ds:[v_ds_5124]
    cwd
    push dx
    push ax
    call _alloc_pixels
    add sp, 8
    mov word ptr [bp-8], dx
    mov word ptr [bp-0ah], ax
    or ax, dx
    jne loc_21e8
    jmp near ptr loc_230b
loc_21e8:
    push word ptr [bp+6]
    push word ptr ds:[v_ds_5124]
    mov ax, 1
    push ax
    lea ax, [bp-30ah]
    push ax
    call _resource_read
    add sp, 8
    mov ax, word ptr ds:[v_ds_5124]
    cwd
    push dx
    push ax
    push ss
    lea ax, [bp-30ah]
    push ax
    push word ptr [bp-8]
    push word ptr [bp-0ah]
    call move_far
    add sp, 0ch
    jmp near ptr loc_230b
    jmp near ptr loc_230b
loc_2220:
    cmp byte ptr ds:[v_ds_456f], 0
    jne loc_222a
    jmp near ptr loc_230b
loc_222a:
    xor ax, ax
    push ax
    mov ax, 518ah
    push ax
    push word ptr [bp+6]
    call _find_chunk
    add sp, 6
    cmp dx, -1
    jne loc_2249
    cmp ax, 0ffffh
    jne loc_2249
    jmp near ptr loc_230b
loc_2249:
    push word ptr [bp+6]
    mov ax, 40h
    push ax
    mov ax, 1
    push ax
    lea ax, [bp-34ah]
    push ax
    call _resource_read
    add sp, 8
    or ax, ax
    jne loc_2268
    jmp near ptr loc_230b
loc_2268:
    xor ax, ax
    push ax
    push ax
    mov ax, word ptr ds:[v_ds_5124]
    cwd
    push dx
    push ax
    call _alloc_pixels
    add sp, 8
    mov word ptr [bp-8], dx
    mov word ptr [bp-0ah], ax
    or ax, dx
    jne loc_2287
    jmp near ptr loc_230b
loc_2287:
    mov ax, word ptr [bp-8]
    mov dx, word ptr [bp-0ah]
    mov word ptr [bp-4], ax
    mov word ptr [bp-6], dx
    xor si, si
    jmp short loc_22f1
loc_2297:
    mov bx, si
    shl bx, 1
    lea ax, [bp-34ah]
    add bx, ax
    mov ax, word ptr [bx]
    mov cl, 8
    sar ax, cl
    and al, 0fh
    shl al, 1
    shl al, 1
    les bx, dword ptr [bp-6]
    mov byte ptr es:[bx], al
    inc word ptr [bp-6]
    mov bx, si
    shl bx, 1
    lea ax, [bp-34ah]
    add bx, ax
    mov ax, word ptr [bx]
    mov cl, 4
    sar ax, cl
    and al, 0fh
    shl al, 1
    shl al, 1
    les bx, dword ptr [bp-6]
    mov byte ptr es:[bx], al
    inc word ptr [bp-6]
    mov bx, si
    shl bx, 1
    lea ax, [bp-34ah]
    add bx, ax
    mov al, byte ptr [bx]
    and al, 0fh
    shl al, 1
    shl al, 1
    les bx, dword ptr [bp-6]
    mov byte ptr es:[bx], al
    inc word ptr [bp-6]
    inc si
loc_22f1:
    cmp si, 20h
    jl loc_2297
    xor si, si
    jmp short loc_2305
loc_22fa:
    les bx, dword ptr [bp-6]
    mov byte ptr es:[bx], 0
    inc word ptr [bp-6]
    inc si
loc_2305:
    cmp si, 2a0h
    jl loc_22fa
loc_230b:
    cmp word ptr [bp-2], 0
    je loc_231c
    push word ptr [bp+6]
    call _close_bank
    add sp, 2
loc_231c:
    mov bx, di
    shl bx, 1
    shl bx, 1
    mov ax, word ptr [bp-8]
    mov dx, word ptr [bp-0ah]
    mov word ptr [bx+v_ds_46f0], ax
    mov word ptr [bx+v_ds_46ee], dx
    mov dx, word ptr [bp-8]
    mov ax, word ptr [bp-0ah]
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

; 233C
_set_palette:
    push bp
    mov bp, sp
    mov al, byte ptr ds:[v_video_mode]
    cbw
    shl ax, 1
    mov bx, ax
    mov ax, word ptr [bx+v_ds_5126]
    mov word ptr ds:[v_ds_5124], ax
    mov ax, word ptr ds:[v_ds_46ee]
    or ax, word ptr ds:[v_ds_46f0]
    jne loc_2379
    cmp word ptr ds:[v_ds_5124], 0
    je loc_2379
    xor ax, ax
    push ax
    push ax
    mov ax, word ptr ds:[v_ds_5124]
    shl ax, 1
    cwd
    push dx
    push ax
    call _alloc_pixels
    add sp, 8
    mov word ptr ds:[v_ds_46f0], dx
    mov word ptr ds:[v_ds_46ee], ax
loc_2379:
    mov ax, word ptr [bp+6]
    or ax, word ptr [bp+8]
    jne loc_238a
    mov dx, word ptr ds:[v_ds_5188]
    mov ax, word ptr ds:[v_ds_5186]
    pop bp
    retf
loc_238a:
    mov ax, word ptr [bp+8]
    mov dx, word ptr [bp+6]
    mov word ptr ds:[v_ds_5188], ax
    mov word ptr ds:[v_ds_5186], dx
    push ax
    push dx
    call dword ptr ds:[v_drv_palette]
    add sp, 4
    mov dx, word ptr [bp+8]
    mov ax, word ptr [bp+6]
    pop bp
    retf

; 23A8
_free_palette:
    push bp
    mov bp, sp
    push si
    mov ax, word ptr [bp+6]
    or ax, word ptr [bp+8]
    je loc_23f3
    mov si, 1
    jmp short loc_23ee
loc_23b9:
    mov bx, si
    shl bx, 1
    shl bx, 1
    mov ax, word ptr [bx+v_ds_46f0]
    mov dx, word ptr [bx+v_ds_46ee]
    cmp ax, word ptr [bp+8]
    jne loc_23ed
    cmp dx, word ptr [bp+6]
    jne loc_23ed
    push ax
    push dx
    call _free_pixels
    add sp, 4
    mov bx, si
    shl bx, 1
    shl bx, 1
    mov word ptr [bx+v_ds_46f0], 0
    mov word ptr [bx+v_ds_46ee], 0
loc_23ed:
    inc si
loc_23ee:
    cmp si, 0ah
    jl loc_23b9
loc_23f3:
    pop si
    pop bp
    retf

; 23F6
palette_entry:
    push bp
    mov bp, sp
    push si
    push di
    mov si, word ptr [bp+0ah]
    mov di, word ptr [bp+0ch]
    mov word ptr ds:[v_ds_5120], di
    mov word ptr ds:[v_ds_5122], si
    push di
    push si
    push word ptr [bp+8]
    push word ptr [bp+6]
    call dword ptr ds:[v_ds_508e]
    add sp, 8
    pop di
    pop si
    pop bp
    retf

; 241C
palette_range:
    push bp
    mov bp, sp
    push si
    push di
    mov si, word ptr [bp+6]
    mov di, word ptr [bp+8]
    mov cx, word ptr [bp+0ah]
    or si, si
    jge loc_2435
    xor ax, ax
    mov di, ax
    mov word ptr ds:[v_ds_511e], ax
loc_2435:
    mov al, byte ptr ds:[v_ds_456f]
    cbw
    or ax, ax
    je loc_2449
    cmp word ptr ds:[v_ds_511e], 9
    jge loc_2449
    cmp di, 1
    jg loc_244f
loc_2449:
    xor ax, ax
    pop di
    pop si
    pop bp
    retf
loc_244f:
    mov ax, si
    shl ax, 1
    add ax, si
    mov bx, word ptr ds:[v_ds_511e]
    shl bx, 1
    mov word ptr [bx+v_ds_825e], ax
    mov ax, si
    add ax, di
    mov dx, ax
    shl dx, 1
    add dx, ax
    mov bx, word ptr ds:[v_ds_511e]
    shl bx, 1
    mov word ptr [bx+v_ds_824a], dx
    or cx, cx
    jge loc_247d
    mov ax, di
    add ax, cx
    mov cx, ax
loc_247d:
    mov ax, cx
    shl ax, 1
    add ax, cx
    mov bx, word ptr ds:[v_ds_511e]
    shl bx, 1
    mov word ptr [bx+v_ds_8236], ax
    inc word ptr ds:[v_ds_511e]
    mov ax, word ptr ds:[v_ds_511e]
    pop di
    pop si
    pop bp
    retf

; 2498
fade_palette:
    push bp
    mov bp, sp
    sub sp, 0ch
    push si
    push di
    mov al, byte ptr ds:[v_ds_456f]
    cbw
    or ax, ax
    jne loc_24ab
    jmp near ptr loc_2568
loc_24ab:
    mov ax, word ptr ds:[v_ds_46f0]
    mov dx, word ptr ds:[v_ds_46ee]
    mov word ptr [bp-0ah], ax
    mov word ptr [bp-0ch], dx
    mov word ptr [bp-6], ax
    mov word ptr [bp-8], dx
    add word ptr [bp-0ch], 300h
    mov ax, 300h
    push ax
    push word ptr [bp-6]
    push dx
    push word ptr [bp-0ah]
    push word ptr [bp-0ch]
    nop
    push cs
    call scale_color
    add sp, 0ah
    xor si, si
    jmp short loc_2545
loc_24dd:
    mov bx, si
    shl bx, 1
    mov di, word ptr [bx+v_ds_825e]
    mov bx, si
    shl bx, 1
    mov ax, word ptr [bx+v_ds_824a]
    mov word ptr [bp-2], ax
    mov bx, si
    shl bx, 1
    mov ax, word ptr [bx+v_ds_8236]
    mov word ptr [bp-4], ax
    mov ax, word ptr [bp-2]
    sub ax, di
    sub ax, word ptr [bp-4]
    push ax
    mov ax, di
    add ax, word ptr [bp-4]
    add ax, word ptr [bp-0ch]
    push word ptr [bp-0ah]
    push ax
    mov ax, word ptr [bp-8]
    add ax, di
    push word ptr [bp-6]
    push ax
    nop
    push cs
    call scale_color
    add sp, 0ah
    push word ptr [bp-4]
    mov ax, word ptr [bp-0ch]
    add ax, di
    push word ptr [bp-0ah]
    push ax
    mov ax, word ptr [bp-2]
    sub ax, word ptr [bp-4]
    mov dx, word ptr [bp-8]
    add dx, ax
    push word ptr [bp-6]
    push dx
    nop
    push cs
    call scale_color
    add sp, 0ah
    inc si
loc_2545:
    cmp si, word ptr ds:[v_ds_511e]
    jl loc_24dd
    cmp word ptr ds:[v_ds_511e], 0
    je loc_2568
    push word ptr ds:[v_ds_5120]
    push word ptr ds:[v_ds_5122]
    mov ax, 100h
    push ax
    xor ax, ax
    push ax
    call dword ptr ds:[v_ds_508e]
    add sp, 8
loc_2568:
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

; 256E
scale_color:
    push bp
    mov bp, sp
    mov dx, word ptr [bp+0eh]
    jmp short loc_2588
loc_2576:
    les bx, dword ptr [bp+6]
    mov al, byte ptr es:[bx]
    les bx, dword ptr [bp+0ah]
    mov byte ptr es:[bx], al
    inc word ptr [bp+6]
    inc word ptr [bp+0ah]
loc_2588:
    mov ax, dx
    dec dx
    or ax, ax
    jne loc_2576
    pop bp
    retf

; 2591
span_vector:
    push bp
    mov bp, sp
    push si
    push di
    mov si, word ptr [bp+6]
    mov es, word ptr [bp+8]
    call dword ptr ds:[v_ds_5072]
    pop di
    pop si
    pop bp
    retf

; 25A4
draw_vector:
    push bp
    mov bp, sp
    push si
    push di
    mov si, word ptr [bp+6]
    mov es, word ptr [bp+8]
    call dword ptr ds:[v_ds_5062]
    pop di
    pop si
    pop bp
    retf

VIDEO_TEXT ends
end
