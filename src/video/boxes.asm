; 0ADD:384E. Rectangle fill and border clipping.
.286
include video.inc

extrn _video_line:far

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

public _fill_box

; 384E
_fill_box:
    push bp
    mov bp, sp
    sub sp, 6
    push di
    push si
    mov ax, word ptr [bp+0ah]
    add ax, word ptr [bp+6]
    dec ax
    mov word ptr [bp-4], ax
    mov ax, word ptr [bp+0ch]
    add ax, word ptr [bp+8]
    dec ax
    mov word ptr [bp-6], ax
    cmp byte ptr ds:[v_fill_style], 0
    jne loc_3874
    jmp near ptr loc_3904
loc_3874:
    push word ptr [bp+6]
    push word ptr [bp+8]
    cmp byte ptr ds:[v_port_enabled], 0
    je loc_38c9
    mov ax, word ptr [bp+6]
    sub ax, word ptr ds:[v_port_left]
    mov word ptr [bp-2], ax
    or ax, ax
    jge loc_3895
    sub word ptr [bp+6], ax
    add word ptr [bp+0ah], ax
loc_3895:
    mov ax, word ptr [bp+8]
    sub ax, word ptr ds:[v_port_top]
    mov word ptr [bp-2], ax
    or ax, ax
    jge loc_38a9
    sub word ptr [bp+8], ax
    add word ptr [bp+0ch], ax
loc_38a9:
    mov ax, word ptr ds:[v_port_right]
    sub ax, word ptr [bp-4]
    mov word ptr [bp-2], ax
    or ax, ax
    jge loc_38b9
    add word ptr [bp+0ah], ax
loc_38b9:
    mov ax, word ptr ds:[v_port_bottom]
    sub ax, word ptr [bp-6]
    mov word ptr [bp-2], ax
    or ax, ax
    jge loc_38c9
    add word ptr [bp+0ch], ax
loc_38c9:
    cmp word ptr [bp+0ah], 0
    jle loc_38fe
    cmp word ptr [bp+0ch], 0
    jle loc_38fe
    mov es, word ptr ds:[v_ds_5004]
    xor di, di
    mov ax, word ptr [bp+8]
    stosw
    mov ax, word ptr [bp+0ch]
    mov cx, ax
    stosw
    mov bx, word ptr [bp+6]
    mov dx, bx
    add dx, word ptr [bp+0ah]
    dec dx
loc_38ee:
    mov ax, bx
    stosw
    mov ax, dx
    stosw
    loop loc_38ee
    xor si, si
    push bp
    call dword ptr ds:[v_ds_5072]
    pop bp
loc_38fe:
    pop word ptr [bp+8]
    pop word ptr [bp+6]
loc_3904:
    cmp byte ptr ds:[v_fill_style], 0
    je loc_3914
    mov al, byte ptr ds:[v_pen_color]
    cmp byte ptr ds:[v_fill_color], al
    je loc_3953
loc_3914:
    mov si, word ptr [bp+6]
    mov di, word ptr [bp+8]
    mov ax, word ptr [bp-6]
    push ax
    mov ax, word ptr [bp-4]
    push ax
    push di
    push ax
    call _video_line
    add sp, 4
    mov ax, word ptr [bp-6]
    push ax
    push si
    call _video_line
    add sp, 6
    push si
    push di
    push si
    call _video_line
    add sp, 8
    push di
    mov ax, word ptr [bp-4]
    push ax
    push di
    push si
    call _video_line
    add sp, 8
loc_3953:
    pop si
    pop di
    mov sp, bp
    pop bp
    retf
    nop

VIDEO_TEXT ends
end
