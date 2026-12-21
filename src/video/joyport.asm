; 0ADD:5426. Joystick timing, calibration and line drawing.
.286
include video.inc

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

public _video_line

; 5426
time_axis:
    mov dx, 201h
    pushf
    push bp
    cli
    mov bp, word ptr ds:[v_axis_delay]
    mov cx, 190h
loc_5433:
    mov ax, cx
    mov cx, bp
loc_5437:
    loop loc_5437
    mov cx, ax
    in al, dx
    test al, bl
    loopne loc_5433
    jcxz loc_5442
loc_5442:
    mov cx, 190h
    xor al, al
    out dx, al
    xor si, si
    mov di, si
    test bl, 3
    je loc_546d
loc_5451:
    mov ax, cx
    mov cx, bp
loc_5455:
    loop loc_5455
    mov cx, ax
    in al, dx
    and al, bl
    je loc_546a
    shr al, 1
    adc si, 0
    shr al, 1
    adc di, 0
    loop loc_5451
loc_546a:
    pop bp
    popf
    ret
loc_546d:
    mov ax, cx
    mov cx, bp
loc_5471:
    loop loc_5471
    mov cx, ax
    in al, dx
    and al, bl
    je loc_546a
    shr al, 1
    shr al, 1
    shr al, 1
    adc si, 0
    shr al, 1
    adc di, 0
    loop loc_546d
    pop bp
    popf
    ret

; 548D
sample_axis:
    push di
    sub ax, bx
    or ax, ax
    jge loc_549c
    mov di, 1
    neg ax
    jmp short loc_549f
    nop
loc_549c:
    mov di, 0
loc_549f:
    or cx, cx
    je loc_54ab
    xor dx, dx
    mul cx
    mov al, ah
    mov ah, dl
loc_54ab:
    cmp ax, 7fh
    jbe loc_54b3
    mov ax, 7fh
loc_54b3:
    cmp al, 8
    jae loc_54b9
    xor al, al
loc_54b9:
    xor ah, ah
    test di, 1
    je loc_54c3
    neg ax
loc_54c3:
    pop di
    ret

; 54C5
calibrate_joystick:
    push si
    push di
    cli
    mov al, 36h
    out 43h, al
    xor al, al
    out 40h, al
    out 40h, al
    mov dx, 201h
    mov cx, 3e8h
    out 43h, al
    in al, 40h
    mov ah, al
    in al, 40h
    xchg al, ah
    mov si, ax
loc_54e4:
    mov ax, ax
    mov ax, ax
    nop
    nop
    nop
    nop
    mov ax, ax
    in al, dx
    test al, al
    loop loc_54e4
    mov al, 6
    out 43h, al
    in al, 40h
    mov ah, al
    in al, 40h
    xchg al, ah
    mov di, ax
    mov bx, word ptr ds:[v_pit_reload]
    mov al, 36h
    out 43h, al
    mov al, bl
    out 40h, al
    mov al, bh
    out 40h, al
    sti
    sub si, di
    xor dx, dx
    mov ax, 6fcch
    div si
    cmp ax, 0
    jne loc_5523
    mov ax, 1
loc_5523:
    mov word ptr ds:[v_axis_delay], ax
    mov bx, 3
    call time_axis
    mov ax, si
    mov word ptr ds:[v_ds_53ef], ax
    cmp ax, 190h
    rcr byte ptr ds:[v_ds_53ee], 1
    mov ax, di
    mov word ptr ds:[v_ds_53f1], ax
    cmp ax, 190h
    rcr byte ptr ds:[v_ds_53ee], 1
    mov al, byte ptr ds:[v_ds_53ee]
    and al, 0c0h
    cmp al, 0c0h
    jne loc_5555
    mov byte ptr ds:[v_ds_53ec], 1
    jmp short loc_555a
    nop
loc_5555:
    mov byte ptr ds:[v_ds_53ec], 0
loc_555a:
    or si, si
    je loc_556a
    mov cx, si
    mov ax, 7f00h
    xor dx, dx
    div cx
    mov word ptr ds:[v_ds_53f7], ax
loc_556a:
    or di, di
    je loc_557a
    mov cx, di
    mov ax, 7f00h
    xor dx, dx
    div cx
    mov word ptr ds:[v_ds_53f9], ax
loc_557a:
    mov bx, 0ch
    call time_axis
    mov ax, si
    cmp ax, 190h
    mov word ptr ds:[v_ds_53f3], ax
    rcr byte ptr ds:[v_ds_53ee], 1
    mov ax, di
    mov word ptr ds:[v_ds_53f5], ax
    cmp ax, 190h
    rcr byte ptr ds:[v_ds_53ee], 1
    mov al, byte ptr ds:[v_ds_53ee]
    and al, 0c0h
    cmp al, 0c0h
    jne loc_55a9
    mov byte ptr ds:[v_ds_53ed], 1
    jmp short loc_55ae
    nop
loc_55a9:
    mov byte ptr ds:[v_ds_53ed], 0
loc_55ae:
    or si, si
    je loc_55be
    mov cx, si
    mov ax, 7f00h
    xor dx, dx
    div cx
    mov word ptr ds:[v_ds_53fb], ax
loc_55be:
    or di, di
    je loc_55ce
    mov cx, di
    mov ax, 7f00h
    xor dx, dx
    div cx
    mov word ptr ds:[v_ds_53fd], ax
loc_55ce:
    mov dx, 201h
    out dx, al
    mov cx, 14h
loc_55d5:
    loop loc_55d5
    in al, dx
    test al, 3
    jne loc_55e1
    mov byte ptr ds:[v_ds_53ec], 0
loc_55e1:
    test al, 0ch
    jne loc_55ea
    mov byte ptr ds:[v_ds_53ed], 0
loc_55ea:
    mov cl, 4
    shr byte ptr ds:[v_ds_53ee], cl
    xor ax, ax
    mov al, byte ptr ds:[v_ds_53ed]
    shl al, 1
    or al, byte ptr ds:[v_ds_53ec]
    pop di
    pop si
    retf

; 55FE
read_joystick:
    push bp
    mov bp, sp
    push si
    push di
    mov bx, word ptr [bp+6]
    cmp bx, 0
    jne loc_563a
    xor ah, ah
    mov al, byte ptr ds:[v_ds_53ec]
    or al, al
    je loc_5673
    mov bx, 3
    call time_axis
    mov bx, word ptr ds:[v_ds_53ef]
    mov cx, word ptr ds:[v_ds_53f7]
    mov ax, si
    call sample_axis
    mov word ptr ds:[v_ds_53ff], ax
    mov bx, word ptr ds:[v_ds_53f1]
    mov cx, word ptr ds:[v_ds_53f9]
    mov ax, di
    call sample_axis
    jmp short loc_5666
    nop
loc_563a:
    xor ah, ah
    mov al, byte ptr ds:[v_ds_53ed]
    or al, al
    je loc_5673
    mov bx, 0ch
    call time_axis
    mov bx, word ptr ds:[v_ds_53f3]
    mov cx, word ptr ds:[v_ds_53fb]
    mov ax, si
    call sample_axis
    mov word ptr ds:[v_ds_53ff], ax
    mov bx, word ptr ds:[v_ds_53f5]
    mov cx, word ptr ds:[v_ds_53fd]
    mov ax, di
    call sample_axis
loc_5666:
    mov si, word ptr [bp+0ah]
    mov di, word ptr [bp+8]
    mov word ptr [si], ax
    mov ax, word ptr ds:[v_ds_53ff]
    mov word ptr [di], ax
loc_5673:
    pop di
    pop si
    pop bp
    retf

; 5677
joystick_buttons:
    push bp
    mov bp, sp
    mov ax, word ptr [bp+6]
    or ax, ax
    je loc_5687
    mov al, byte ptr ds:[v_ds_53ed]
    jmp short loc_568a
    nop
loc_5687:
    mov al, byte ptr ds:[v_ds_53ec]
loc_568a:
    or al, al
    je loc_56d0
    mov ax, v_ds_5405
    push ax
    mov ax, v_ds_5403
    push ax
    mov ax, word ptr [bp+6]
    push ax
    push cs
    call read_joystick
    add sp, 6
    xor ax, ax
    mov bx, word ptr ds:[v_ds_5403]
    cmp bx, -1eh
    jge loc_56b1
    or ax, 4
    jmp short loc_56b9
loc_56b1:
    cmp bx, 1eh
    jl loc_56b9
    or ax, 8
loc_56b9:
    mov bx, word ptr ds:[v_ds_5405]
    cmp bx, -1eh
    jge loc_56c8
    or ax, 1
    jmp short loc_56d0
    nop
loc_56c8:
    cmp bx, 1eh
    jl loc_56d0
    or ax, 2
loc_56d0:
    pop bp
    retf

; 56D2
line_state:
    push bp
    mov bp, sp
    mov cx, word ptr [bp+6]
    and cx, 3
    mov dx, 201h
    in al, dx
    add cl, 4
    shr al, cl
    and al, 1
    xor ah, ah
    xor al, 1
    pop bp
    retf

; 56EC
line_clip:
    push bp
    mov bp, sp
    push si
    push di
    mov bx, 1
    mov cx, word ptr [bp+6]
    shl bx, cl
    call time_axis
    mov cx, word ptr [bp+6]
    test cl, 1
    je loc_5706
    mov si, di
loc_5706:
    mov di, cx
    shl di, 1
    mov bx, word ptr [di+v_ds_53ef]
    mov cx, word ptr [di+v_ds_53f7]
    mov ax, si
    call sample_axis
    sti
    pop di
    pop si
    pop bp
    retf

; 571C
_video_line:
    push bp
    mov bp, sp
    push si
    push di
    push es
    mov ax, word ptr ds:[v_draw_page]
    mov es, ax
    mov bx, word ptr [bp+6]
    mov cx, word ptr [bp+8]
    mov si, word ptr [bp+0ah]
    mov di, word ptr [bp+0ch]
    mov al, byte ptr ds:[v_port_enabled]
    or al, al
    jne loc_573d
    jmp near ptr loc_57f4
loc_573d:
    mov ax, word ptr ds:[v_port_top]
    cmp cx, ax
    jl loc_574f
    cmp di, ax
    jge loc_576a
    xchg bx, si
    xchg cx, di
    jmp short loc_5753
    nop
loc_574f:
    cmp di, ax
    jl loc_5780
loc_5753:
    mov bp, di
    sub bp, cx
    sub ax, cx
    mov cx, ax
    mov ax, si
    sub ax, bx
    imul cx
    idiv bp
    add bx, ax
    mov ax, word ptr ds:[v_port_top]
    mov cx, ax
loc_576a:
    mov ax, word ptr ds:[v_port_left]
    cmp bx, ax
    jl loc_577c
    cmp si, ax
    jge loc_579a
    xchg bx, si
    xchg cx, di
    jmp short loc_5783
    nop
loc_577c:
    cmp si, ax
    jge loc_5783
loc_5780:
    jmp near ptr loc_5804
loc_5783:
    mov bp, si
    sub bp, bx
    sub ax, bx
    mov bx, ax
    mov ax, di
    sub ax, cx
    imul bx
    idiv bp
    add cx, ax
    mov ax, word ptr ds:[v_port_left]
    mov bx, ax
loc_579a:
    mov ax, word ptr ds:[v_port_bottom]
    cmp cx, ax
    ja loc_57ac
    cmp di, ax
    jbe loc_57c7
    xchg bx, si
    xchg cx, di
    jmp short loc_57b0
    nop
loc_57ac:
    cmp di, ax
    ja loc_5780
loc_57b0:
    mov bp, di
    sub bp, cx
    sub ax, cx
    mov cx, ax
    mov ax, si
    sub ax, bx
    imul cx
    idiv bp
    add bx, ax
    mov ax, word ptr ds:[v_port_bottom]
    mov cx, ax
loc_57c7:
    mov ax, word ptr ds:[v_port_right]
    cmp bx, ax
    ja loc_57d9
    cmp si, ax
    jbe loc_57f4
    xchg bx, si
    xchg cx, di
    jmp short loc_57dd
    nop
loc_57d9:
    cmp si, ax
    ja loc_5780
loc_57dd:
    mov bp, si
    sub bp, bx
    sub ax, bx
    mov bx, ax
    mov ax, di
    sub ax, cx
    imul bx
    idiv bp
    add cx, ax
    mov ax, word ptr ds:[v_port_right]
    mov bx, ax
loc_57f4:
    mov dx, si
    mov si, di
    cmp bx, dx
    jbe loc_5800
    xchg bx, dx
    xchg cx, si
loc_5800:
    call dword ptr ds:[v_drv_500e]
loc_5804:
    pop es
    pop di
    pop si
    pop bp
    retf

VIDEO_TEXT ends
end
