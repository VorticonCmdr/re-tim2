; 0ADD:25B7. Edge stepping and scan conversion.
.286
include video.inc

extrn _video_line:far
extrn clip_edges:far

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

public _draw_polygon

; 25B7. Copy the coordinate lists before clipping. Two vertices form one line.
_draw_polygon:
    push bp
    mov bp, sp
    push si
    push di
    push es
    sub ax, ax
    mov word ptr ds:[v_ds_51a6], ax
    mov byte ptr ds:[v_ds_51ad], al
    mov ax, ds
    mov es, ax
    mov ax, word ptr [bp+6]
    or ax, ax
    js loc_25e7
    mov word ptr ds:[v_vertices], ax
    mov cx, ax
    mov si, word ptr [bp+8]
    mov di, v_polygon_x
    rep movsw
    mov cx, ax
    mov si, word ptr [bp+0ah]
    mov di, v_polygon_y
    rep movsw
loc_25e7:
    cmp ax, 2
    jg loc_25fd
    jl loc_25fa
loc_25ee:
    mov si, v_polygon_x
    mov di, v_polygon_y
    mov bp, 1
    call draw_edge
loc_25fa:
    jmp near ptr loc_29b3
loc_25fd:
    mov al, byte ptr ds:[v_fill_style]
    or al, al
    jne loc_2621
    mov ax, word ptr ds:[v_vertices]
    mov bx, ax
    mov bp, ax
    shl bx, 1
    mov si, v_polygon_x
    mov di, v_polygon_y
    mov ax, word ptr [si]
    mov word ptr [bx+si], ax
    mov ax, word ptr [di]
    mov word ptr [bx+di], ax
    call draw_edge
    jmp near ptr loc_29b3
loc_2621:
    mov al, byte ptr ds:[v_pen_color]
    cmp al, byte ptr ds:[v_fill_color]
    je loc_264d
    mov ax, word ptr ds:[v_vertices]
    mov word ptr ds:[v_ds_51a8], ax
    mov bx, ax
    dec bx
    mov si, v_polygon_x
    mov di, 469ch
    lodsw
    stosw
    mov cx, bx
    rep movsw
    stosw
    mov si, v_polygon_y
    mov di, 46c4h
    lodsw
    stosw
    mov cx, bx
    rep movsw
    stosw
loc_264d:
    mov al, byte ptr ds:[v_port_enabled]
    or al, al
    je loc_2659
    call clip_edges
loc_2659:
    mov ax, word ptr ds:[v_vertices]
    cmp ax, 2
    je loc_25ee
    jl loc_25fa
    dec ax
    shl ax, 1
    mov si, ax
    mov ax, word ptr ds:[v_polygon_y]
    mov word ptr ds:[v_ds_51a4], ax
    mov dx, 7fffh
    mov bx, 8001h
    mov ax, word ptr ds:[v_polygon_x]
    mov word ptr ds:[v_ds_51a2], ax
    mov bp, dx
    mov cx, bx
    sub di, di
    sub ax, ax
    mov word ptr ds:[v_ds_5194], ax
    mov word ptr ds:[v_ds_5196], ax
loc_2688:
    mov ax, word ptr [si+v_polygon_y]
    cmp ax, word ptr ds:[v_ds_51a4]
    jne loc_26a0
    mov ax, word ptr [si+v_polygon_x]
    cmp ax, word ptr ds:[v_ds_51a2]
    je loc_26e1
    mov ax, word ptr [si+v_polygon_y]
loc_26a0:
    mov word ptr ds:[v_ds_51a4], ax
    mov word ptr [di+v_clip_y], ax
    cmp ax, dx
    jg loc_26bd
    jl loc_26b3
    cmp word ptr [si+v_polygon_x], cx
    jle loc_26bd
loc_26b3:
    mov word ptr ds:[v_ds_5194], di
    mov dx, ax
    mov cx, word ptr [si+v_polygon_x]
loc_26bd:
    cmp ax, bx
    jl loc_26d3
    jg loc_26c9
    cmp word ptr [si+v_polygon_x], bp
    jg loc_26d3
loc_26c9:
    mov word ptr ds:[v_ds_5196], di
    mov bx, ax
    mov bp, word ptr [si+v_polygon_x]
loc_26d3:
    mov ax, word ptr [si+v_polygon_x]
    mov word ptr ds:[v_ds_51a2], ax
    mov word ptr [di+v_clip_x], ax
    add di, 2
loc_26e1:
    sub si, 2
    jge loc_2688
    cmp dx, bx
    jne loc_2729
loc_26ea:
    mov ax, word ptr ds:[v_ds_5004]
    mov es, ax
    xor di, di
    mov si, di
    mov al, byte ptr ds:[v_fill_color]
    cmp al, byte ptr ds:[v_pen_color]
    jne loc_271a
    cmp bx, dx
    jne loc_271a
    mov ax, dx
    stosw
    mov ax, 1
    stosw
    cmp bp, cx
    jle loc_270d
    xchg bp, cx
loc_270d:
    mov ax, bp
    stosw
    mov ax, cx
    stosw
    call dword ptr ds:[v_ds_5072]
    jmp near ptr loc_29b3
loc_271a:
    push dx
    push cx
    push bx
    push bp
    call _video_line
    add sp, 8
loc_2726:
    jmp near ptr loc_29b3
loc_2729:
    mov ax, di
    shr ax, 1
    cmp ax, 2
    je loc_26ea
    jl loc_2726
    mov cx, di
    mov word ptr ds:[v_vertices], ax
    mov ax, ds
    mov es, ax
    mov ax, word ptr ds:[v_ds_5194]
    mov si, ax
    mov di, si
    add di, 2
    cmp di, cx
    sbb ax, ax
    and di, ax
    mov dx, word ptr [di+v_clip_x]
    sub dx, word ptr [si+v_clip_x]
    mov bp, word ptr [di+v_clip_y]
    sub bp, word ptr [si+v_clip_y]
    jne loc_2769
    inc bp
    or dx, dx
    mov dx, 7fffh
    jns loc_2769
    neg dx
loc_2769:
    mov di, si
    sub di, 2
    jge loc_2772
    add di, cx
loc_2772:
    mov ax, word ptr [di+v_clip_x]
    sub ax, word ptr [si+v_clip_x]
    mov bx, word ptr [di+v_clip_y]
    sub bx, word ptr [si+v_clip_y]
    jne loc_278e
    inc bx
    or ax, ax
    mov ax, 8001h
    js loc_2798
    neg ax
loc_278e:
    or ax, ax
    js loc_2798
    or dx, dx
    jle loc_280a
    jmp short loc_27a3
loc_2798:
    or dx, dx
    jge loc_27ed
    neg dx
    neg ax
    xchg dx, ax
    xchg bp, bx
loc_27a3:
    mov si, ax
    mov di, dx
    sub dx, dx
    div bx
    xchg di, ax
    mov si, dx
    sub dx, dx
    div bp
    cmp ax, di
    ja loc_27ed
    jb loc_280a
    sub ax, ax
    div bp
    mov di, ax
    sub ax, ax
    mov dx, si
    div bx
    cmp di, ax
    jb loc_280a
    ja loc_27ed
    mov byte ptr ds:[v_ds_51ad], 1
    mov word ptr ds:[v_ds_51aa], cx
    mov dx, cx
    mov si, v_clip_x
    mov di, 469ch
    shr cx, 1
    rep movsw
    mov cx, dx
    mov si, v_clip_y
    mov di, 46c4h
    shr cx, 1
    rep movsw
    mov cx, dx
loc_27ed:
    mov si, v_clip_x
    mov di, v_polygon_x
    mov dx, cx
    shr cx, 1
    rep movsw
    mov si, v_clip_y
    mov di, v_polygon_y
    mov cx, dx
    shr cx, 1
    rep movsw
    mov cx, dx
    jmp short loc_2847
    nop
loc_280a:
    mov dx, cx
    mov si, v_clip_x
    mov di, v_polygon_x
    add di, dx
    shr cx, 1
loc_2816:
    lodsw
    dec di
    dec di
    mov word ptr [di], ax
    loop loc_2816
    mov si, v_clip_y
    mov di, v_polygon_y
    add di, dx
    mov cx, dx
    shr cx, 1
loc_2829:
    lodsw
    dec di
    dec di
    mov word ptr [di], ax
    loop loc_2829
    mov cx, dx
    sub dx, 2
    mov ax, dx
    sub ax, word ptr ds:[v_ds_5194]
    mov word ptr ds:[v_ds_5194], ax
    mov ax, dx
    sub ax, word ptr ds:[v_ds_5196]
    mov word ptr ds:[v_ds_5196], ax
loc_2847:
    mov ax, word ptr ds:[v_ds_5196]
    mov bx, ax
    mov dx, word ptr [bx+v_polygon_y]
    mov ax, word ptr ds:[v_ds_5194]
    mov si, ax
    sub di, di
    jmp short loc_2863
    nop
loc_285a:
    add si, 2
    cmp si, cx
    sbb ax, ax
    and si, ax
loc_2863:
    mov ax, word ptr [si+v_polygon_x]
    mov word ptr [di+v_clip_x], ax
    mov ax, word ptr [si+v_polygon_y]
    mov word ptr [di+v_clip_y], ax
    add di, 2
    cmp ax, dx
    jl loc_285a
    mov ax, di
    shr ax, 1
    mov word ptr ds:[v_ds_5198], ax
    mov ax, word ptr ds:[v_ds_5194]
    mov bx, ax
    mov dx, word ptr [bx+v_polygon_y]
    mov ax, word ptr ds:[v_ds_5196]
    mov si, ax
    jmp short loc_289b
    nop
loc_2892:
    add si, 2
    cmp si, cx
    sbb ax, ax
    and si, ax
loc_289b:
    mov ax, word ptr [si+v_polygon_x]
    mov word ptr [di+v_clip_x], ax
    mov ax, word ptr [si+v_polygon_y]
    mov word ptr [di+v_clip_y], ax
    add di, 2
    cmp ax, dx
    jg loc_2892
    mov ax, di
    shr ax, 1
    sub ax, word ptr ds:[v_ds_5198]
    mov word ptr ds:[v_ds_519a], ax
    mov ax, word ptr ds:[v_ds_5004]
    mov es, ax
    mov word ptr ds:[v_span_base], 2
    mov word ptr ds:[v_ds_519e], 0
    mov ax, word ptr ds:[v_ds_5198]
    jmp short loc_28d6
loc_28d3:
    mov ax, word ptr ds:[v_ds_519c]
loc_28d6:
    dec ax
    je loc_2951
    mov word ptr ds:[v_ds_519c], ax
    mov ax, word ptr ds:[v_ds_519e]
    mov si, ax
    add ax, 2
    mov word ptr ds:[v_ds_519e], ax
    mov ax, word ptr [si+v_clip_x]
    mov bx, ax
    mov bp, word ptr [si+v_clip_x_second]
    mov cx, word ptr [si+v_clip_y]
    mov si, word ptr [si+v_clip_y_second]
    sub ax, bp
    cwd
    xor ax, dx
    sub ax, dx
    je loc_291a
    mov di, ax
    mov ax, cx
    sub ax, si
    cwd
    xor ax, dx
    sub ax, dx
    je loc_291f
    cmp di, ax
    jl loc_294c
    jg loc_293b
    call step_up
    jmp short loc_28d3
loc_291a:
    call step_left
    jmp short loc_28d3
loc_291f:
    cmp bx, bp
    jl loc_2925
    xchg bx, bp
loc_2925:
    mov di, cx
    shl di, 1
    shl di, 1
    mov ax, word ptr ds:[v_span_base]
    add di, ax
    or ax, ax
    mov ax, bx
    je loc_2938
    mov ax, bp
loc_2938:
    stosw
    jmp short loc_28d3
loc_293b:
    cmp word ptr ds:[v_span_base], 0
    jne loc_2947
    call step_span
    jmp short loc_28d3
loc_2947:
    call step_down
    jmp short loc_28d3
loc_294c:
    call step_right
    jmp short loc_28d3
loc_2951:
    mov ax, word ptr ds:[v_span_base]
    or ax, ax
    je loc_2968
    add word ptr ds:[v_ds_519e], 2
    sub ax, ax
    mov word ptr ds:[v_span_base], ax
    mov ax, word ptr ds:[v_ds_519a]
    jmp near ptr loc_28d6
loc_2968:
    mov ax, word ptr ds:[v_ds_5194]
    mov bx, ax
    mov ax, word ptr [bx+v_polygon_y]
    mov dx, ax
    shl ax, 1
    shl ax, 1
    mov si, ax
    mov word ptr ds:[v_ds_51a6], es
    mov ax, word ptr ds:[v_ds_5196]
    mov bx, ax
    mov ax, word ptr [bx+v_polygon_y]
    sub ax, dx
    inc ax
    mov cx, es
    dec cx
    mov es, cx
    add si, 0ch
    mov word ptr es:[si], dx
    mov word ptr es:[si+2], ax
    call dword ptr ds:[v_ds_5072]
    mov al, byte ptr ds:[v_pen_color]
    cmp al, byte ptr ds:[v_fill_color]
    je loc_29b3
    mov ax, word ptr ds:[v_ds_51a8]
    mov bp, ax
    mov si, 469ch
    mov di, 46c4h
    call draw_edge
loc_29b3:
    mov al, byte ptr ds:[v_ds_51ad]
    or al, al
    je loc_29e4
    mov byte ptr ds:[v_ds_51ad], 0
    mov ax, ds
    mov es, ax
    mov cx, word ptr ds:[v_ds_51aa]
    mov dx, cx
    mov si, 469ch
    mov di, v_clip_x
    shr cx, 1
    rep movsw
    mov cx, dx
    mov si, 46c4h
    mov di, v_clip_y
    shr cx, 1
    rep movsw
    mov cx, dx
    jmp near ptr loc_280a
loc_29e4:
    mov ax, word ptr ds:[v_ds_51a6]
    pop es
    pop di
    pop si
    pop bp
    retf

; 29EC
draw_edge:
    cmp byte ptr ds:[v_ds_4c38], 0
    jne loc_2a0a
loc_29f3:
    push word ptr [di]
    lodsw
    push ax
    add di, 2
    push word ptr [di]
    push word ptr [si]
    call _video_line
    add sp, 8
    dec bp
    jne loc_29f3
    ret
loc_2a0a:
    shr word ptr ds:[v_port_top], 1
    shr word ptr ds:[v_port_bottom], 1
loc_2a12:
    mov ax, word ptr [di]
    add di, 2
    sar ax, 1
    push ax
    lodsw
    push ax
    mov ax, word ptr [di]
    sar ax, 1
    push ax
    mov ax, word ptr [si]
    push ax
    call _video_line
    add sp, 8
    dec bp
    jne loc_2a12
    shl word ptr ds:[v_port_top], 1
    shl word ptr ds:[v_port_bottom], 1
    ret

; 2A38
step_left:
    cmp cx, si
    jg loc_2a3e
    xchg cx, si
loc_2a3e:
    mov di, si
    sub cx, si
    inc cx
    mov byte ptr ds:[v_span_stride], 2
    mov ax, bp
    sub bx, bx
    mov si, bx
    mov bp, bx
    jmp near ptr loc_2d37
    ret

; 2A54
step_right:
    cmp bx, bp
    jl loc_2a5c
    xchg bx, bp
    xchg cx, si
loc_2a5c:
    mov di, cx
    shl di, 1
    shl di, 1
    mov ax, word ptr ds:[v_span_base]
    add di, ax
    mov ax, cx
    sub ax, si
    cwd
    xor ax, dx
    sub ax, dx
    mov cx, ax
    mov ax, bp
    sub ax, bx
    mov si, ax
    shl si, 1
    mov bp, ax
    mov ax, bx
    mov bx, si
    sub bx, cx
    sub bp, cx
    shl bp, 1
    xor bp, si
    inc cx
    or dx, dx
    je loc_2b02
loc_2a8d:
    stosw
    inc di
    inc di
    cmp bh, 80h
    sbb dx, dx
    sub ax, dx
    and dx, bp
    xor dx, si
    add bx, dx
    dec cx
    je loc_2b01
    stosw
    inc di
    inc di
    cmp bh, 80h
    sbb dx, dx
    sub ax, dx
    and dx, bp
    xor dx, si
    add bx, dx
    dec cx
    je loc_2b01
    stosw
    inc di
    inc di
    cmp bh, 80h
    sbb dx, dx
    sub ax, dx
    and dx, bp
    xor dx, si
    add bx, dx
    dec cx
    je loc_2b01
    stosw
    inc di
    inc di
    cmp bh, 80h
    sbb dx, dx
    sub ax, dx
    and dx, bp
    xor dx, si
    add bx, dx
    dec cx
    je loc_2b01
    stosw
    inc di
    inc di
    cmp bh, 80h
    sbb dx, dx
    sub ax, dx
    and dx, bp
    xor dx, si
    add bx, dx
    dec cx
    je loc_2b01
    stosw
    inc di
    inc di
    cmp bh, 80h
    sbb dx, dx
    sub ax, dx
    and dx, bp
    xor dx, si
    add bx, dx
    dec cx
    je loc_2b01
    jmp short loc_2a8d
loc_2b01:
    ret
loc_2b02:
    stosw
    add di, -6
    cmp bh, 80h
    sbb dx, dx
    sub ax, dx
    and dx, bp
    xor dx, si
    add bx, dx
    dec cx
    je loc_2b91
    stosw
    add di, -6
    cmp bh, 80h
    sbb dx, dx
    sub ax, dx
    and dx, bp
    xor dx, si
    add bx, dx
    dec cx
    je loc_2b91
    stosw
    add di, -6
    cmp bh, 80h
    sbb dx, dx
    sub ax, dx
    and dx, bp
    xor dx, si
    add bx, dx
    dec cx
    je loc_2b91
    stosw
    add di, -6
    cmp bh, 80h
    sbb dx, dx
    sub ax, dx
    and dx, bp
    xor dx, si
    add bx, dx
    dec cx
    je loc_2b91
    stosw
    add di, -6
    cmp bh, 80h
    sbb dx, dx
    sub ax, dx
    and dx, bp
    xor dx, si
    add bx, dx
    dec cx
    je loc_2b91
    stosw
    add di, -6
    cmp bh, 80h
    sbb dx, dx
    sub ax, dx
    and dx, bp
    xor dx, si
    add bx, dx
    dec cx
    je loc_2b91
    stosw
    add di, -6
    cmp bh, 80h
    sbb dx, dx
    sub ax, dx
    and dx, bp
    xor dx, si
    add bx, dx
    dec cx
    je loc_2b91
    jmp near ptr loc_2b02
loc_2b91:
    ret

; 2B92
step_up:
    cmp cx, si
    jl loc_2b9a
    xchg bx, bp
    xchg cx, si
loc_2b9a:
    mov di, cx
    sub cx, si
    neg cx
    inc cx
    mov si, 1
    cmp bx, bp
    jl loc_2baa
    neg si
loc_2baa:
    mov ax, bx
    sub bx, bx
    mov bp, bx
    mov byte ptr ds:[v_span_stride], 2
    jmp near ptr loc_2d37
    ret

; 2BB9
step_down:
    cmp bx, bp
    jg loc_2bc1
    xchg bx, bp
    xchg cx, si
loc_2bc1:
    mov di, cx
    shl di, 1
    inc di
    shl di, 1
    mov dx, 2
    sub si, cx
    jge loc_2bd4
    neg si
    mov dx, 0fffah
loc_2bd4:
    mov cx, si
    sub bp, bx
    jle loc_2bdc
    neg bp
loc_2bdc:
    mov ax, bp
    add bp, si
    shl bp, 1
    shl si, 1
    add ax, si
    xchg bx, ax
    stosw
    add di, dx
    dec ax
    or bx, bx
    jl loc_2bf2
    jmp short loc_2c20
    nop
loc_2bf2:
    dec ax
    add bx, si
    jge loc_2c20
    dec ax
    add bx, si
    jge loc_2c20
    dec ax
    add bx, si
    jge loc_2c20
    dec ax
    add bx, si
    jge loc_2c20
    dec ax
    add bx, si
    jge loc_2c20
    dec ax
    add bx, si
    jge loc_2c20
    dec ax
    add bx, si
    jge loc_2c20
    dec ax
    add bx, si
    jge loc_2c20
    jmp short loc_2bf2
loc_2c1c:
    add bx, bp
    jl loc_2bf2
loc_2c20:
    stosw
    add di, dx
    dec ax
    dec cx
    je loc_2c74
    add bx, bp
    jl loc_2bf2
    stosw
    add di, dx
    dec ax
    dec cx
    je loc_2c74
    add bx, bp
    jl loc_2bf2
    stosw
    add di, dx
    dec ax
    dec cx
    je loc_2c74
    add bx, bp
    jl loc_2bf2
    stosw
    add di, dx
    dec ax
    dec cx
    je loc_2c74
    add bx, bp
    jl loc_2bf2
    stosw
    add di, dx
    dec ax
    dec cx
    je loc_2c74
    add bx, bp
    jl loc_2bf2
    stosw
    add di, dx
    dec ax
    dec cx
    je loc_2c74
    add bx, bp
    jl loc_2bf2
    stosw
    add di, dx
    dec ax
    dec cx
    je loc_2c74
    add bx, bp
    jl loc_2bf2
    stosw
    add di, dx
    dec ax
    dec cx
    jne loc_2c1c
loc_2c74:
    ret

; 2C75
step_span:
    cmp bx, bp
    jl loc_2c7d
    xchg bx, bp
    xchg cx, si
loc_2c7d:
    mov di, cx
    shl di, 1
    shl di, 1
    mov dx, 2
    sub si, cx
    jge loc_2c8f
    neg si
    mov dx, 0fffah
loc_2c8f:
    mov cx, si
    sub bp, bx
    jle loc_2c97
    neg bp
loc_2c97:
    mov ax, bp
    add bp, si
    shl bp, 1
    shl si, 1
    add ax, si
    xchg bx, ax
    stosw
    add di, dx
    inc ax
    or bx, bx
    jl loc_2cad
    jmp short loc_2cdb
    nop
loc_2cad:
    inc ax
    add bx, si
    jge loc_2cdb
    inc ax
    add bx, si
    jge loc_2cdb
    inc ax
    add bx, si
    jge loc_2cdb
    inc ax
    add bx, si
    jge loc_2cdb
    inc ax
    add bx, si
    jge loc_2cdb
    inc ax
    add bx, si
    jge loc_2cdb
    inc ax
    add bx, si
    jge loc_2cdb
    inc ax
    add bx, si
    jge loc_2cdb
    jmp short loc_2cad
loc_2cd7:
    add bx, bp
    jl loc_2cad
loc_2cdb:
    stosw
    add di, dx
    inc ax
    dec cx
    je loc_2d2f
    add bx, bp
    jl loc_2cad
    stosw
    add di, dx
    inc ax
    dec cx
    je loc_2d2f
    add bx, bp
    jl loc_2cad
    stosw
    add di, dx
    inc ax
    dec cx
    je loc_2d2f
    add bx, bp
    jl loc_2cad
    stosw
    add di, dx
    inc ax
    dec cx
    je loc_2d2f
    add bx, bp
    jl loc_2cad
    stosw
    add di, dx
    inc ax
    dec cx
    je loc_2d2f
    add bx, bp
    jl loc_2cad
    stosw
    add di, dx
    inc ax
    dec cx
    je loc_2d2f
    add bx, bp
    jl loc_2cad
    stosw
    add di, dx
    inc ax
    dec cx
    je loc_2d2f
    add bx, bp
    jl loc_2cad
    stosw
    add di, dx
    inc ax
    dec cx
    jne loc_2cd7
loc_2d2f:
    ret
    stosw
    add di, cx
    add bp, bx
    adc ax, si
loc_2d37:
    push ax
    shl di, 1
    shl di, 1
    mov ax, word ptr ds:[v_span_base]
    add di, ax
    mov dx, cx
    xor ax, ax
    add ax, dx
    shl dx, 1
    add ax, dx
    shl dx, 1
    add ax, dx
    mov dx, offset span_end
    sub dx, ax
    mov al, byte ptr ds:[v_span_stride]
    cbw
    mov cx, ax
    pop ax
    jmp dx
    ; Jump into the tail of 400 seven-byte steps.
    rept 400
        stosw
        add di, cx
        add bp, bx
        adc ax, si
    endm

span_end:
    ret

VIDEO_TEXT ends
end
