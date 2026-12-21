; 0ADD:40A5. Video page vectors and planar tiles.
.286
include video.inc

extrn _setup_vga:far
extrn ldiv@:far
extrn lxmul@:far
extrn lxrsh@:far

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

public screen_plane
public screen_chunky
public clip_tile
public _tile_planar

; 40A5
screen_plane:
    jmp dword ptr ds:[v_drv_screen_plane]

; 40A9
screen_chunky:
    jmp dword ptr ds:[v_drv_screen_chunky]

; 40AD
clip_tile:
    push bp
    mov bp, sp
    sub sp, 2
    push si
    push di
    mov si, word ptr [bp+6]
    mov di, word ptr [bp+8]
    mov byte ptr [bp-1], 0
    or di, di
    jg loc_40d7
    mov word ptr [si+6], 0
    mov word ptr [si+4], 0
    xor ax, ax
    mov word ptr [si], ax
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
loc_40d7:
    mov word ptr [si], 0
    mov word ptr [si+4], 0
    mov ax, word ptr [si+2]
    mov dx, word ptr [si]
    sub word ptr [si+4], dx
    sbb word ptr [si+6], ax
    mov ax, di
    cwd
    push dx
    push ax
    push word ptr [si+6]
    push word ptr [si+4]
    call ldiv@
    mov word ptr [si+6], dx
    mov word ptr [si+4], ax
    cmp word ptr [si+6], 0
    jg loc_4126
    jl loc_410f
    cmp word ptr [si+4], 0
    jae loc_4126
loc_410f:
    mov ax, word ptr [si+6]
    mov dx, word ptr [si+4]
    neg ax
    neg dx
    sbb ax, 0
    mov word ptr [si+6], ax
    mov word ptr [si+4], dx
    mov byte ptr [bp-1], 1
loc_4126:
    mov ax, word ptr [si+6]
    mov dx, word ptr [si+4]
    and dx, 8000h
    and ax, 0ffffh
    or dx, ax
    jne loc_413d
    mov word ptr [si], 8000h
    jmp short loc_4142
loc_413d:
    mov ax, word ptr [si+4]
    mov word ptr [si], ax
loc_4142:
    cmp byte ptr [bp-1], 0
    je loc_415b
    mov ax, word ptr [si+6]
    mov dx, word ptr [si+4]
    neg ax
    neg dx
    sbb ax, 0
    mov word ptr [si+6], ax
    mov word ptr [si+4], dx
loc_415b:
    mov ax, 1
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

; 4164
_tile_planar:
    push bp
    mov bp, sp
    sub sp, 20h
    push si
    push di
    cmp word ptr [bp+0eh], 0
    jge loc_4181
    mov ax, word ptr [bp+0eh]
    cwd
    db 31h, 0d0h       ; xor ax, dx
    db 29h, 0d0h       ; sub ax, dx
    mov word ptr [bp+0eh], ax
    or word ptr [bp+0ch], 2
loc_4181:
    cmp word ptr [bp+10h], 0
    jge loc_4196
    mov ax, word ptr [bp+10h]
    cwd
    db 31h, 0d0h       ; xor ax, dx
    db 29h, 0d0h       ; sub ax, dx
    mov word ptr [bp+10h], ax
    or word ptr [bp+0ch], 1
loc_4196:
    cmp word ptr [bp+0eh], 280h
    jge loc_41a2
    mov ax, word ptr [bp+0eh]
    jmp short loc_41a5
loc_41a2:
    mov ax, 280h
loc_41a5:
    mov word ptr [bp-0eh], ax
    cmp word ptr [bp+10h], 190h
    jge loc_41b4
    mov ax, word ptr [bp+10h]
    jmp short loc_41b7
loc_41b4:
    mov ax, 190h
loc_41b7:
    mov word ptr [bp-10h], ax
    test word ptr [bp+0ch], 2
    je loc_41d2
    mov bx, word ptr [bp+6]
    mov ax, word ptr [bx+6]
    dec ax
    mov word ptr [bp-1eh], ax
    mov word ptr [bp-1ah], 0
    jmp short loc_41e1
loc_41d2:
    mov word ptr [bp-1eh], 0
    mov bx, word ptr [bp+6]
    mov ax, word ptr [bx+6]
    dec ax
    mov word ptr [bp-1ah], ax
loc_41e1:
    mov ax, word ptr [bp+0eh]
    dec ax
    push ax
    lea ax, [bp-20h]
    push ax
    push cs
    call clip_tile
    add sp, 4
    mov word ptr [bp-6], 0
    jmp short loc_4213
loc_41f8:
    mov bx, word ptr [bp-6]
    shl bx, 1
    mov ax, word ptr [bp-1eh]
    mov word ptr [bx+v_scaled_rows], ax
    mov ax, word ptr [bp-1ah]
    mov dx, word ptr [bp-1ch]
    add word ptr [bp-20h], dx
    adc word ptr [bp-1eh], ax
    inc word ptr [bp-6]
loc_4213:
    mov ax, word ptr [bp-6]
    cmp ax, word ptr [bp-0eh]
    jl loc_41f8
    mov bx, word ptr [bp-6]
    shl bx, 1
    inc word ptr [bx+v_scaled_rows]
    mov word ptr [bp-1eh], 0
    mov bx, word ptr [bp+6]
    mov ax, word ptr [bx+8]
    dec ax
    mov word ptr [bp-1ah], ax
    mov ax, word ptr [bp+10h]
    dec ax
    push ax
    lea ax, [bp-20h]
    push ax
    push cs
    call clip_tile
    add sp, 4
    mov al, byte ptr ds:[v_video_mode]
    cbw
    mov bx, ax
    mov cl, byte ptr [bx+v_ds_523e]
    mov bx, word ptr [bp+6]
    mov ax, word ptr [bx+6]
    sar ax, cl
    mov word ptr [bp-0ah], ax
    mov ax, word ptr [bx+8]
    imul word ptr [bp-0ah]
    mov word ptr [bp-0ch], ax
    xor ax, ax
    mov word ptr [bp-16h], ax
    mov word ptr [bp-14h], ax
    mov word ptr [bp-8], ax
    jmp short loc_42ba
loc_426e:
    mov ax, word ptr [bp-1eh]
    mov word ptr [bp-12h], ax
    mov ax, word ptr [bp-1ah]
    mov dx, word ptr [bp-1ch]
    add word ptr [bp-20h], dx
    adc word ptr [bp-1eh], ax
    jmp short loc_428b
loc_4282:
    inc word ptr [bp-14h]
    mov ax, word ptr [bp-0ah]
    add word ptr [bp-16h], ax
loc_428b:
    mov ax, word ptr [bp-12h]
    cmp ax, word ptr [bp-14h]
    jg loc_4282
    test word ptr [bp+0ch], 1
    je loc_42ab
    mov bx, word ptr [bp-10h]
    sub bx, word ptr [bp-8]
    shl bx, 1
    mov ax, word ptr [bp-16h]
    mov word ptr [bx+v_ds_8270], ax
    jmp short loc_42b7
loc_42ab:
    mov bx, word ptr [bp-8]
    shl bx, 1
    mov ax, word ptr [bp-16h]
    mov word ptr [bx+v_ds_8272], ax
loc_42b7:
    inc word ptr [bp-8]
loc_42ba:
    mov ax, word ptr [bp-8]
    cmp ax, word ptr [bp-10h]
    jl loc_426e
    mov ax, word ptr [bp+0ah]
    add word ptr [bp-10h], ax
    mov ax, word ptr [bp+8]
    add word ptr [bp-0eh], ax
    mov ax, word ptr [bp+0ah]
    mov word ptr [bp-16h], ax
    mov ax, word ptr [bp+8]
    mov word ptr [bp-18h], ax
    mov word ptr [bp-14h], 0
    cmp byte ptr ds:[v_port_enabled], 0
    je loc_432f
    mov ax, word ptr [bp-0eh]
    cmp ax, word ptr ds:[v_port_right]
    jle loc_42f7
    sub ax, word ptr ds:[v_port_right]
    dec ax
    sub word ptr [bp-0eh], ax
loc_42f7:
    mov ax, word ptr [bp-10h]
    cmp ax, word ptr ds:[v_port_bottom]
    jle loc_4308
    sub ax, word ptr ds:[v_port_bottom]
    dec ax
    sub word ptr [bp-10h], ax
loc_4308:
    mov ax, word ptr [bp-16h]
    cmp ax, word ptr ds:[v_port_top]
    jge loc_4317
    mov ax, word ptr ds:[v_port_top]
    mov word ptr [bp-16h], ax
loc_4317:
    mov ax, word ptr [bp-18h]
    cmp ax, word ptr ds:[v_port_left]
    jge loc_432f
    mov ax, word ptr ds:[v_port_left]
    sub ax, word ptr [bp-18h]
    mov word ptr [bp-14h], ax
    mov ax, word ptr ds:[v_port_left]
    mov word ptr [bp-18h], ax
loc_432f:
    mov bx, word ptr [bp+6]
    mov ax, word ptr [bx]
    xor dx, dx
    or dx, word ptr [bx+2]
    push dx
    cwd
    mov word ptr [bp-2], ax
    pop ax
    mov word ptr [bp-4], ax
    mov ax, word ptr [bp-10h]
    sub ax, word ptr [bp-16h]
    jle loc_43c7
    mov ax, word ptr [bp-0eh]
    sub ax, word ptr [bp-18h]
    cmp ax, 1
    jle loc_43c7
    cmp byte ptr ds:[v_color_mask], 10h
    jne loc_436a
    mov dx, 3ceh
    mov ax, 1
    out dx, ax
    mov ax, 5
    out dx, ax
    mov al, 8
    out dx, al
loc_436a:
    mov ax, word ptr ds:[v_draw_page]
    mov es, ax
    mov ax, word ptr [bp-16h]
    mov word ptr [bp-8], ax
loc_4375:
    mov ax, ss
    mov ds, ax
    mov bx, word ptr [bp-8]
    db 89h, 0d9h       ; mov cx, bx
    shl bx, 1
    mov di, word ptr [bx+v_screen_rows]
    mov ax, word ptr [bp+0ah]
    shl ax, 1
    db 29h, 0c3h       ; sub bx, ax
    mov ax, word ptr [bp-0ch]
    mov si, word ptr [bx+v_ds_8272]
    db 89h, 0cbh       ; mov bx, cx
    add si, word ptr [bp-4]
    mov ds, word ptr [bp-2]
    mov dx, word ptr [bp-18h]
    mov cx, word ptr [bp-0eh]
    db 29h, 0d1h       ; sub cx, dx
    push bp
    mov bp, word ptr [bp-14h]
    shl bp, 1
    lea bp, [bp-7a6eh]
    call dword ptr ss:[v_drv_sprite]
    pop bp
    mov ax, word ptr [bp-8]
    inc ax
    cmp ax, word ptr [bp-10h]
    mov word ptr [bp-8], ax
    jl loc_4375
    mov ax, ss
    mov ds, ax
    call _setup_vga
loc_43c7:
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

; 43CD
tile_region:
    push bp
    mov bp, sp
    sub sp, 4
    push si
    push di
    mov si, word ptr [bp+6]
    mov di, word ptr [bp+0eh]
    mov ax, word ptr [si+6]
    cwd
    push ax
    mov ax, di
    push dx
    cwd
    pop cx
    pop bx
    call lxmul@
    mov cl, 0ah
    call lxrsh@
    mov word ptr [bp-2], ax
    mov ax, word ptr [si+8]
    cwd
    push ax
    mov ax, di
    push dx
    cwd
    pop cx
    pop bx
    call lxmul@
    mov cl, 0ah
    call lxrsh@
    mov word ptr [bp-4], ax
    push ax
    push word ptr [bp-2]
    push word ptr [bp+0ch]
    sar ax, 1
    mov dx, word ptr [bp+0ah]
    sub dx, ax
    push dx
    mov ax, word ptr [bp-2]
    sar ax, 1
    mov dx, word ptr [bp+8]
    sub dx, ax
    push dx
    push si
    push cs
    call _tile_planar
    add sp, 0ch
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

VIDEO_TEXT ends
end
