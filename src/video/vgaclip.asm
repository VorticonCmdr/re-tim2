; 0ADD:4437. Display hardware checks and viewport clipping.
.286
include video.inc

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

public check_video_rom
public clip_edges

; 4437
check_video_rom:
    push es
    push bx
    mov bx, 0f000h
    mov es, bx
    mov bx, 0fffeh
    mov al, byte ptr es:[bx]
    cmp al, 0ffh
    jne loc_4457
    mov bx, 0c000h
    mov al, byte ptr es:[bx]
    cmp al, 21h
    jne loc_4457
    mov byte ptr ds:[v_rom_detected], 1
loc_4457:
    mov al, byte ptr ds:[v_rom_detected]
    cbw
    pop bx
    pop es
    retf

; 445E
clip_edges:
    xor di, di
    mov ax, word ptr ds:[v_vertices]
    cmp ax, 1
    jg loc_446b
    jmp near ptr loc_48e9
loc_446b:
    dec ax
    mov bx, ax
    shl bx, 1
    xor cl, cl
    mov ax, word ptr [bx+v_polygon_x]
    cmp ax, word ptr ds:[v_port_left]
    jge loc_447f
    or cl, 1
loc_447f:
    cmp ax, word ptr ds:[v_port_right]
    jle loc_4488
    or cl, 2
loc_4488:
    xor si, si
loc_448a:
    shl si, 1
    xor ch, ch
    mov ax, word ptr [si+v_polygon_x]
    cmp ax, word ptr ds:[v_port_left]
    jge loc_449b
    or ch, 1
loc_449b:
    cmp ax, word ptr ds:[v_port_right]
    jle loc_44a4
    or ch, 2
loc_44a4:
    mov al, cl
    or al, ch
    jne loc_44c0
    mov ax, word ptr [si+v_polygon_x]
    mov word ptr [di+v_clip_x], ax
    mov ax, word ptr [si+v_polygon_y]
    mov word ptr [di+v_clip_y], ax
    add di, 2
    jmp near ptr loc_4681
loc_44c0:
    mov al, cl
    and al, ch
    je loc_44c9
    jmp near ptr loc_4681
loc_44c9:
    or cl, cl
    jne loc_4535
    test ch, 1
    je loc_4501
    mov ax, word ptr ds:[v_port_left]
    mov word ptr [di+v_clip_x], ax
    sub ax, word ptr [si+v_polygon_x]
    mov bp, ax
    mov ax, word ptr [bx+v_polygon_y]
    sub ax, word ptr [si+v_polygon_y]
    imul bp
    mov bp, word ptr [bx+v_polygon_x]
    sub bp, word ptr [si+v_polygon_x]
    idiv bp
    add ax, word ptr [si+v_polygon_y]
    mov word ptr [di+v_clip_y], ax
    add di, 2
    jmp short loc_4532
    nop
loc_4501:
    test ch, 2
    je loc_4532
    mov ax, word ptr ds:[v_port_right]
    mov word ptr [di+v_clip_x], ax
    sub ax, word ptr [si+v_polygon_x]
    mov bp, ax
    mov ax, word ptr [bx+v_polygon_y]
    sub ax, word ptr [si+v_polygon_y]
    imul bp
    mov bp, word ptr [bx+v_polygon_x]
    sub bp, word ptr [si+v_polygon_x]
    idiv bp
    add ax, word ptr [si+v_polygon_y]
    mov word ptr [di+v_clip_y], ax
    add di, 2
loc_4532:
    jmp near ptr loc_4681
loc_4535:
    or ch, ch
    je loc_453c
    jmp short loc_45b7
    nop
loc_453c:
    test cl, 1
    je loc_4570
    mov ax, word ptr ds:[v_port_left]
    mov word ptr [di+v_clip_x], ax
    sub ax, word ptr [bx+v_polygon_x]
    mov bp, ax
    mov ax, word ptr [si+v_polygon_y]
    sub ax, word ptr [bx+v_polygon_y]
    imul bp
    mov bp, word ptr [si+v_polygon_x]
    sub bp, word ptr [bx+v_polygon_x]
    idiv bp
    add ax, word ptr [bx+v_polygon_y]
    mov word ptr [di+v_clip_y], ax
    add di, 2
    jmp short loc_45a1
    nop
loc_4570:
    test cl, 2
    je loc_45a1
    mov ax, word ptr ds:[v_port_right]
    mov word ptr [di+v_clip_x], ax
    sub ax, word ptr [bx+v_polygon_x]
    mov bp, ax
    mov ax, word ptr [si+v_polygon_y]
    sub ax, word ptr [bx+v_polygon_y]
    imul bp
    mov bp, word ptr [si+v_polygon_x]
    sub bp, word ptr [bx+v_polygon_x]
    idiv bp
    add ax, word ptr [bx+v_polygon_y]
    mov word ptr [di+v_clip_y], ax
    add di, 2
loc_45a1:
    mov ax, word ptr [si+v_polygon_x]
    mov word ptr [di+v_clip_x], ax
    mov ax, word ptr [si+v_polygon_y]
    mov word ptr [di+v_clip_y], ax
    add di, 2
    jmp near ptr loc_4681
loc_45b7:
    test cl, 1
    je loc_45eb
    mov ax, word ptr ds:[v_port_left]
    mov word ptr [di+v_clip_x], ax
    sub ax, word ptr [bx+v_polygon_x]
    mov bp, ax
    mov ax, word ptr [si+v_polygon_y]
    sub ax, word ptr [bx+v_polygon_y]
    imul bp
    mov bp, word ptr [si+v_polygon_x]
    sub bp, word ptr [bx+v_polygon_x]
    idiv bp
    add ax, word ptr [bx+v_polygon_y]
    mov word ptr [di+v_clip_y], ax
    add di, 2
    jmp short loc_461c
    nop
loc_45eb:
    test cl, 2
    je loc_461c
    mov ax, word ptr ds:[v_port_right]
    mov word ptr [di+v_clip_x], ax
    sub ax, word ptr [bx+v_polygon_x]
    mov bp, ax
    mov ax, word ptr [si+v_polygon_y]
    sub ax, word ptr [bx+v_polygon_y]
    imul bp
    mov bp, word ptr [si+v_polygon_x]
    sub bp, word ptr [bx+v_polygon_x]
    idiv bp
    add ax, word ptr [bx+v_polygon_y]
    mov word ptr [di+v_clip_y], ax
    add di, 2
loc_461c:
    test ch, 1
    je loc_4650
    mov ax, word ptr ds:[v_port_left]
    mov word ptr [di+v_clip_x], ax
    sub ax, word ptr [si+v_polygon_x]
    mov bp, ax
    mov ax, word ptr [bx+v_polygon_y]
    sub ax, word ptr [si+v_polygon_y]
    imul bp
    mov bp, word ptr [bx+v_polygon_x]
    sub bp, word ptr [si+v_polygon_x]
    idiv bp
    add ax, word ptr [si+v_polygon_y]
    mov word ptr [di+v_clip_y], ax
    add di, 2
    jmp short loc_4681
    nop
loc_4650:
    test ch, 2
    je loc_4681
    mov ax, word ptr ds:[v_port_right]
    mov word ptr [di+v_clip_x], ax
    sub ax, word ptr [si+v_polygon_x]
    mov bp, ax
    mov ax, word ptr [bx+v_polygon_y]
    sub ax, word ptr [si+v_polygon_y]
    imul bp
    mov bp, word ptr [bx+v_polygon_x]
    sub bp, word ptr [si+v_polygon_x]
    idiv bp
    add ax, word ptr [si+v_polygon_y]
    mov word ptr [di+v_clip_y], ax
    add di, 2
loc_4681:
    mov bx, si
    mov cl, ch
    shr si, 1
    inc si
    cmp si, word ptr ds:[v_vertices]
    je loc_4691
    jmp near ptr loc_448a
loc_4691:
    shr di, 1
    mov ax, di
    mov word ptr ds:[v_vertices], ax
    cmp ax, 1
    jg loc_46a0
    jmp near ptr loc_48d2
loc_46a0:
    dec ax
    mov bx, ax
    shl bx, 1
    xor cl, cl
    mov ax, word ptr [bx+v_clip_y]
    cmp ax, word ptr ds:[v_port_bottom]
    jle loc_46b4
    or cl, 4
loc_46b4:
    cmp ax, word ptr ds:[v_port_top]
    jge loc_46bd
    or cl, 8
loc_46bd:
    xor di, di
    mov si, di
loc_46c1:
    shl si, 1
    xor ch, ch
    mov ax, word ptr [si+v_clip_y]
    cmp ax, word ptr ds:[v_port_bottom]
    jle loc_46d2
    or ch, 4
loc_46d2:
    cmp ax, word ptr ds:[v_port_top]
    jge loc_46db
    or ch, 8
loc_46db:
    mov al, cl
    or al, ch
    jne loc_46f7
    mov ax, word ptr [si+v_clip_x]
    mov word ptr [di+v_polygon_x], ax
    mov ax, word ptr [si+v_clip_y]
    mov word ptr [di+v_polygon_y], ax
    add di, 2
    jmp near ptr loc_48b8
loc_46f7:
    mov al, cl
    and al, ch
    je loc_4700
    jmp near ptr loc_48b8
loc_4700:
    or cl, cl
    jne loc_476c
    test ch, 8
    je loc_4738
    mov ax, word ptr ds:[v_port_top]
    mov word ptr [di+v_polygon_y], ax
    sub ax, word ptr [si+v_clip_y]
    mov bp, ax
    mov ax, word ptr [bx+v_clip_x]
    sub ax, word ptr [si+v_clip_x]
    imul bp
    mov bp, word ptr [bx+v_clip_y]
    sub bp, word ptr [si+v_clip_y]
    idiv bp
    add ax, word ptr [si+v_clip_x]
    mov word ptr [di+v_polygon_x], ax
    add di, 2
    jmp short loc_4769
    nop
loc_4738:
    test ch, 4
    je loc_4769
    mov ax, word ptr ds:[v_port_bottom]
    mov word ptr [di+v_polygon_y], ax
    sub ax, word ptr [si+v_clip_y]
    mov bp, ax
    mov ax, word ptr [bx+v_clip_x]
    sub ax, word ptr [si+v_clip_x]
    imul bp
    mov bp, word ptr [bx+v_clip_y]
    sub bp, word ptr [si+v_clip_y]
    idiv bp
    add ax, word ptr [si+v_clip_x]
    mov word ptr [di+v_polygon_x], ax
    add di, 2
loc_4769:
    jmp near ptr loc_48b8
loc_476c:
    or ch, ch
    je loc_4773
    jmp short loc_47ee
    nop
loc_4773:
    test cl, 8
    je loc_47a7
    mov ax, word ptr ds:[v_port_top]
    mov word ptr [di+v_polygon_y], ax
    sub ax, word ptr [bx+v_clip_y]
    mov bp, ax
    mov ax, word ptr [si+v_clip_x]
    sub ax, word ptr [bx+v_clip_x]
    imul bp
    mov bp, word ptr [si+v_clip_y]
    sub bp, word ptr [bx+v_clip_y]
    idiv bp
    add ax, word ptr [bx+v_clip_x]
    mov word ptr [di+v_polygon_x], ax
    add di, 2
    jmp short loc_47d8
    nop
loc_47a7:
    test cl, 4
    je loc_47d8
    mov ax, word ptr ds:[v_port_bottom]
    mov word ptr [di+v_polygon_y], ax
    sub ax, word ptr [bx+v_clip_y]
    mov bp, ax
    mov ax, word ptr [si+v_clip_x]
    sub ax, word ptr [bx+v_clip_x]
    imul bp
    mov bp, word ptr [si+v_clip_y]
    sub bp, word ptr [bx+v_clip_y]
    idiv bp
    add ax, word ptr [bx+v_clip_x]
    mov word ptr [di+v_polygon_x], ax
    add di, 2
loc_47d8:
    mov ax, word ptr [si+v_clip_x]
    mov word ptr [di+v_polygon_x], ax
    mov ax, word ptr [si+v_clip_y]
    mov word ptr [di+v_polygon_y], ax
    add di, 2
    jmp near ptr loc_48b8
loc_47ee:
    test cl, 8
    je loc_4822
    mov ax, word ptr ds:[v_port_top]
    mov word ptr [di+v_polygon_y], ax
    sub ax, word ptr [bx+v_clip_y]
    mov bp, ax
    mov ax, word ptr [si+v_clip_x]
    sub ax, word ptr [bx+v_clip_x]
    imul bp
    mov bp, word ptr [si+v_clip_y]
    sub bp, word ptr [bx+v_clip_y]
    idiv bp
    add ax, word ptr [bx+v_clip_x]
    mov word ptr [di+v_polygon_x], ax
    add di, 2
    jmp short loc_4853
    nop
loc_4822:
    test cl, 4
    je loc_4853
    mov ax, word ptr ds:[v_port_bottom]
    mov word ptr [di+v_polygon_y], ax
    sub ax, word ptr [bx+v_clip_y]
    mov bp, ax
    mov ax, word ptr [si+v_clip_x]
    sub ax, word ptr [bx+v_clip_x]
    imul bp
    mov bp, word ptr [si+v_clip_y]
    sub bp, word ptr [bx+v_clip_y]
    idiv bp
    add ax, word ptr [bx+v_clip_x]
    mov word ptr [di+v_polygon_x], ax
    add di, 2
loc_4853:
    test ch, 8
    je loc_4887
    mov ax, word ptr ds:[v_port_top]
    mov word ptr [di+v_polygon_y], ax
    sub ax, word ptr [si+v_clip_y]
    mov bp, ax
    mov ax, word ptr [bx+v_clip_x]
    sub ax, word ptr [si+v_clip_x]
    imul bp
    mov bp, word ptr [bx+v_clip_y]
    sub bp, word ptr [si+v_clip_y]
    idiv bp
    add ax, word ptr [si+v_clip_x]
    mov word ptr [di+v_polygon_x], ax
    add di, 2
    jmp short loc_48b8
    nop
loc_4887:
    test ch, 4
    je loc_48b8
    mov ax, word ptr ds:[v_port_bottom]
    mov word ptr [di+v_polygon_y], ax
    sub ax, word ptr [si+v_clip_y]
    mov bp, ax
    mov ax, word ptr [bx+v_clip_x]
    sub ax, word ptr [si+v_clip_x]
    imul bp
    mov bp, word ptr [bx+v_clip_y]
    sub bp, word ptr [si+v_clip_y]
    idiv bp
    add ax, word ptr [si+v_clip_x]
    mov word ptr [di+v_polygon_x], ax
    add di, 2
loc_48b8:
    mov bx, si
    mov cl, ch
    shr si, 1
    inc si
    cmp si, word ptr ds:[v_vertices]
    je loc_48c8
    jmp near ptr loc_46c1
loc_48c8:
    shr di, 1
    mov ax, di
    mov word ptr ds:[v_vertices], ax
    jmp short loc_48e9
    nop
loc_48d2:
    mov ax, word ptr ds:[v_vertices]
    mov cx, ax
    mov si, v_clip_x
    mov di, v_polygon_x
    rep movsw
    mov cx, ax
    mov si, v_clip_y
    mov di, v_polygon_y
    rep movsw
loc_48e9:
    retf

VIDEO_TEXT ends
end
