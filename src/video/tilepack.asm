; 0ADD:60EA. Scaled row lookup and packed tiles.
.286
include video.inc

extrn clip_tile:far

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

public _tile_packed

; 60EA
scaled_delta:
    push bp
    mov bp, sp
    mov bx, word ptr ds:[v_scale_origin]
    add bx, word ptr [bp+6]
    shl bx, 1
    mov ax, word ptr [bx+v_scaled_rows]
    mov bx, word ptr ds:[v_scale_origin]
    shl bx, 1
    sub ax, word ptr [bx+v_scaled_rows]
    pop bp
    retf

; 6106
_tile_packed:
    push bp
    mov bp, sp
    sub sp, 172h
    push si
    push di
    cmp word ptr [bp+0eh], 0
    jne loc_6118
    jmp near ptr loc_687a
loc_6118:
    cmp word ptr [bp+10h], 0
    jne loc_6121
    jmp near ptr loc_687a
loc_6121:
    cmp word ptr [bp+0eh], 0
    jge loc_6139
    mov ax, word ptr [bp+0eh]
    cwd
    xor ax, dx
    sub ax, dx
    mov word ptr [bp+0eh], ax
    sub word ptr [bp+8], ax
    xor word ptr [bp+0ch], 2
loc_6139:
    cmp word ptr [bp+10h], 0
    jge loc_6151
    mov ax, word ptr [bp+10h]
    cwd
    xor ax, dx
    sub ax, dx
    mov word ptr [bp+10h], ax
    sub word ptr [bp+0ah], ax
    xor word ptr [bp+0ch], 1
loc_6151:
    mov ax, word ptr ds:[v_draw_page]
    mov word ptr [bp-1eh], ax
    mov al, byte ptr ds:[v_port_enabled]
    mov byte ptr [bp-1ah], al
    or al, al
    je loc_6189
    mov ax, word ptr [bp+8]
    cmp ax, word ptr ds:[v_port_left]
    jl loc_6189
    add ax, word ptr [bp+0eh]
    cmp ax, word ptr ds:[v_port_right]
    jg loc_6189
    mov ax, word ptr [bp+0ah]
    cmp ax, word ptr ds:[v_port_top]
    jl loc_6189
    add ax, word ptr [bp+10h]
    cmp ax, word ptr ds:[v_port_bottom]
    jg loc_6189
    mov byte ptr [bp-1ah], 0
loc_6189:
    test word ptr [bp+0ch], 2
    je loc_6197
    mov ax, word ptr [bp+0eh]
    dec ax
    add word ptr [bp+8], ax
loc_6197:
    mov word ptr [bp-28h], 0
    mov ax, word ptr [bp+0eh]
    mov word ptr [bp-24h], ax
    mov bx, word ptr [bp+6]
    push word ptr [bx+6]
    lea ax, [bp-2ah]
    push ax
    call clip_tile
    add sp, 4
    xor ax, ax
    mov word ptr [bp-14h], ax
    mov word ptr [bp-10h], ax
    jmp short loc_6200
loc_61be:
    mov ax, word ptr [bp-28h]
    cmp ax, word ptr [bp+0eh]
    jge loc_61c8
    jmp short loc_61cb
loc_61c8:
    mov ax, word ptr [bp+0eh]
loc_61cb:
    mov word ptr [bp-20h], ax
    mov bx, word ptr [bp-14h]
    shl bx, 1
    mov word ptr [bx+v_scaled_rows], ax
    mov ax, word ptr [bp-24h]
    mov dx, word ptr [bp-26h]
    add word ptr [bp-2ah], dx
    adc word ptr [bp-28h], ax
    jmp short loc_61f5
loc_61e5:
    mov ax, word ptr [bp-14h]
    dec ax
    mov bx, word ptr [bp-10h]
    shl bx, 1
    mov word ptr [bx+v_ds_8272], ax
    inc word ptr [bp-10h]
loc_61f5:
    mov ax, word ptr [bp-10h]
    cmp ax, word ptr [bp-20h]
    jb loc_61e5
    inc word ptr [bp-14h]
loc_6200:
    mov bx, word ptr [bp+6]
    mov ax, word ptr [bx+6]
    cmp ax, word ptr [bp-14h]
    jge loc_61be
    mov word ptr [bp-2ch], 0
    test byte ptr [bp+0ch], 1
    je loc_6224
    mov word ptr [bp-12h], 0ffffh
    mov ax, word ptr [bp+10h]
    dec ax
    add word ptr [bp+0ah], ax
    jmp short loc_6229
loc_6224:
    mov word ptr [bp-12h], 1
loc_6229:
    cmp byte ptr [bp-1ah], 0
    je loc_624c
    mov ax, word ptr [bp+0ah]
    cmp ax, word ptr ds:[v_port_bottom]
    jg loc_6243
    cmp ax, word ptr ds:[v_port_top]
    jl loc_6243
    mov ax, 1
    jmp short loc_6245
loc_6243:
    xor ax, ax
loc_6245:
    mov byte ptr [bp-19h], al
    or al, al
    je loc_6258
loc_624c:
    mov bx, word ptr [bp+0ah]
    shl bx, 1
    mov ax, word ptr [bx+v_screen_rows]
    mov word ptr [bp-1ch], ax
loc_6258:
    mov bx, word ptr [bp+6]
    mov ax, word ptr [bx]
    xor dx, dx
    or dx, word ptr [bx+2]
    push dx
    cwd
    mov word ptr [bp-8], ax
    pop ax
    mov word ptr [bp-0ah], ax
    les bx, dword ptr [bp-0ah]
    mov al, byte ptr es:[bx]
    mov byte ptr [bp-21h], al
    inc word ptr [bp-0ah]
    mov ax, word ptr [bp+8]
    mov word ptr [bp-30h], ax
    mov word ptr [bp-2eh], ax
    xor ax, ax
    mov word ptr ds:[v_scale_origin], ax
    mov word ptr [bp-32h], ax
    mov bx, word ptr ds:[v_scale_origin]
    shl bx, 1
    mov ax, word ptr [bx+v_scaled_rows]
    mov word ptr ds:[v_ds_8baa], ax
    mov ax, word ptr [bp-8]
    mov dx, word ptr [bp-0ah]
    mov word ptr [bp-0ch], ax
    mov word ptr [bp-0eh], dx
    mov word ptr [bp-28h], 0
    mov bx, word ptr [bp+6]
    mov ax, word ptr [bx+8]
    dec ax
    mov word ptr [bp-24h], ax
    mov ax, word ptr [bp+10h]
    dec ax
    push ax
    lea ax, [bp-2ah]
    push ax
    call clip_tile
    add sp, 4
loc_62c1:
    les bx, dword ptr [bp-0ah]
    mov al, byte ptr es:[bx]
    mov ah, 0
    mov word ptr [bp-2], ax
    inc word ptr [bp-0ah]
    test word ptr [bp-2], 80h
    jne loc_62d9
    jmp near ptr loc_65f0
loc_62d9:
    test word ptr [bp-2], 40h
    jne loc_62e3
    jmp near ptr loc_64af
loc_62e3:
    and word ptr [bp-2], 3fh
    mov ax, word ptr [bp-2]
    mov word ptr [bp-4], ax
    push ax
    push cs
    call scaled_delta
    add sp, 2
    mov word ptr [bp-4], ax
    cmp word ptr [bp-2], 0
    jne loc_6301
    jmp short loc_6376
    nop
loc_6301:
    mov bx, word ptr ds:[v_scale_origin]
    shl bx, 1
    mov ax, word ptr [bx+v_scaled_rows]
    mov word ptr [bp-20h], ax
    mov bx, word ptr [bp-20h]
    shl bx, 1
    mov ax, word ptr [bx+v_ds_8272]
    mov word ptr [bp-10h], ax
    push di
    push si
    lea di, [bp-172h]
    mov bx, word ptr [bp-20h]
    shl bx, 1
    mov cx, word ptr [bp-4]
    or cx, cx
    jle loc_636b
    mov dl, byte ptr [bp-21h]
loc_632f:
    les si, dword ptr [bp-0ah]
    mov ax, word ptr [bx+v_ds_8272]
    sub ax, word ptr [bp-10h]
    shr ax, 1
    jae loc_6352
    add si, ax
    mov al, byte ptr es:[si]
    mov si, ds
    mov es, si
    and al, 0fh
    add al, dl
    stosb
    add bx, 2
    loop loc_632f
    jmp short loc_636b
loc_6352:
    add si, ax
    mov al, byte ptr es:[si]
    mov si, ds
    mov es, si
    shr al, 1
    shr al, 1
    shr al, 1
    shr al, 1
    add al, dl
    stosb
    add bx, 2
    loop loc_632f
loc_636b:
    pop si
    pop di
    mov ax, word ptr [bp-2]
    inc ax
    sar ax, 1
    add word ptr [bp-0ah], ax
loc_6376:
    mov ax, word ptr [bp-2]
    add word ptr ds:[v_scale_origin], ax
    cmp word ptr [bp-4], 0
    jne loc_6386
    jmp near ptr loc_62c1
loc_6386:
    lea ax, [bp-172h]
    mov word ptr [bp-18h], ax
    test byte ptr [bp+0ch], 2
    jne loc_6396
    jmp near ptr loc_6423
loc_6396:
    mov ax, word ptr [bp+8]
    sub ax, word ptr [bp-4]
    mov word ptr [bp-14h], ax
    mov al, byte ptr [bp-1ah]
    cbw
    or ax, ax
    je loc_63c2
    cmp byte ptr [bp-19h], 0
    jne loc_63b0
    jmp near ptr loc_64a6
loc_63b0:
    mov ax, word ptr [bp-14h]
    cmp ax, word ptr ds:[v_port_left]
    jl loc_63e4
    mov ax, word ptr [bp+8]
    cmp ax, word ptr ds:[v_port_right]
    jge loc_63e4
loc_63c2:
    push si
    push di
    mov cl, byte ptr [bp-4]
    xor ah, ah
    mov ch, ah
    mov si, word ptr [bp-18h]
    mov di, word ptr [bp-1ch]
    mov bx, word ptr [bp+8]
    mov es, word ptr [bp-1eh]
    stc
    mov dx, word ptr [bp+0ah]
    call dword ptr ds:[v_ds_509e]
    pop di
    pop si
    jmp near ptr loc_64a6
loc_63e4:
    mov ax, word ptr [bp-14h]
    cmp ax, word ptr ds:[v_port_left]
    jge loc_6403
    mov ax, word ptr ds:[v_port_left]
    sub ax, word ptr [bp-14h]
    mov word ptr [bp-16h], ax
    sub word ptr [bp-4], ax
    jg loc_63fe
    jmp near ptr loc_64a6
loc_63fe:
    jmp short loc_63c2
    jmp near ptr loc_64a6
loc_6403:
    mov ax, word ptr [bp+8]
    add ax, word ptr ds:[v_port_right]
    mov word ptr [bp-16h], ax
    sub word ptr [bp-4], ax
    jg loc_6415
    jmp near ptr loc_64a6
loc_6415:
    add word ptr [bp-18h], ax
    mov ax, word ptr ds:[v_port_right]
    mov word ptr [bp+8], ax
    jmp short loc_63c2
    jmp near ptr loc_64a6
loc_6423:
    mov ax, word ptr [bp+8]
    add ax, word ptr [bp-4]
    mov word ptr [bp-14h], ax
    mov al, byte ptr [bp-1ah]
    cbw
    or ax, ax
    je loc_644f
    cmp byte ptr [bp-19h], 0
    jne loc_643d
    jmp short loc_64a6
    nop
loc_643d:
    mov ax, word ptr [bp+8]
    cmp ax, word ptr ds:[v_port_left]
    jl loc_6470
    mov ax, word ptr [bp-14h]
    cmp ax, word ptr ds:[v_port_right]
    jg loc_6470
loc_644f:
    push si
    push di
    mov cl, byte ptr [bp-4]
    xor ah, ah
    mov ch, ah
    mov si, word ptr [bp-18h]
    mov di, word ptr [bp-1ch]
    mov bx, word ptr [bp+8]
    mov es, word ptr [bp-1eh]
    clc
    mov dx, word ptr [bp+0ah]
    call dword ptr ds:[v_ds_509e]
    pop di
    pop si
    jmp short loc_64a6
loc_6470:
    mov ax, word ptr [bp+8]
    cmp ax, word ptr ds:[v_port_left]
    jge loc_6494
    mov ax, word ptr ds:[v_port_left]
    sub ax, word ptr [bp+8]
    mov word ptr [bp-16h], ax
    sub word ptr [bp-4], ax
    jle loc_64a6
    add word ptr [bp-18h], ax
    mov ax, word ptr ds:[v_port_left]
    mov word ptr [bp+8], ax
    jmp short loc_644f
    jmp short loc_64a6
loc_6494:
    mov ax, word ptr [bp-14h]
    sub ax, word ptr ds:[v_port_right]
    dec ax
    mov word ptr [bp-16h], ax
    sub word ptr [bp-4], ax
    jle loc_64a6
    jmp short loc_644f
loc_64a6:
    mov ax, word ptr [bp-14h]
    mov word ptr [bp+8], ax
    jmp near ptr loc_62c1
loc_64af:
    and word ptr [bp-2], 3fh
    push word ptr [bp-2]
    push cs
    call scaled_delta
    add sp, 2
    mov word ptr [bp-4], ax
    mov ax, word ptr [bp-2]
    add word ptr ds:[v_scale_origin], ax
    les bx, dword ptr [bp-0ah]
    mov al, byte ptr es:[bx]
    mov byte ptr [bp-22h], al
    inc word ptr [bp-0ah]
    test byte ptr [bp+0ch], 2
    jne loc_64dc
    jmp near ptr loc_6569
loc_64dc:
    mov ax, word ptr [bp+8]
    sub ax, word ptr [bp-4]
    mov word ptr [bp-14h], ax
    mov al, byte ptr [bp-1ah]
    cbw
    or ax, ax
    je loc_6508
    cmp byte ptr [bp-19h], 0
    jne loc_64f6
    jmp near ptr loc_65e4
loc_64f6:
    mov ax, word ptr [bp-14h]
    cmp ax, word ptr ds:[v_port_left]
    jl loc_652d
    mov ax, word ptr [bp+8]
    cmp ax, word ptr ds:[v_port_right]
    jge loc_652d
loc_6508:
    push di
    mov al, byte ptr [bp-21h]
    add al, byte ptr [bp-22h]
    xor ah, ah
    mov ch, ah
    mov bx, word ptr [bp+8]
    mov cl, byte ptr [bp-4]
    sub bx, cx
    inc bx
    mov di, word ptr [bp-1ch]
    mov es, word ptr [bp-1eh]
    mov dx, word ptr [bp+0ah]
    call dword ptr ds:[v_solid_span]
    pop di
    jmp near ptr loc_65e4
loc_652d:
    mov ax, word ptr [bp-14h]
    cmp ax, word ptr ds:[v_port_left]
    jge loc_654c
    mov ax, word ptr ds:[v_port_left]
    sub ax, word ptr [bp-14h]
    mov word ptr [bp-16h], ax
    sub word ptr [bp-4], ax
    jg loc_6547
    jmp near ptr loc_65e4
loc_6547:
    jmp short loc_6508
    jmp near ptr loc_65e4
loc_654c:
    mov ax, word ptr [bp+8]
    sub ax, word ptr ds:[v_port_right]
    mov word ptr [bp-16h], ax
    sub word ptr [bp-4], ax
    jg loc_655e
    jmp near ptr loc_65e4
loc_655e:
    mov ax, word ptr ds:[v_port_right]
    mov word ptr [bp+8], ax
    jmp short loc_6508
    jmp short loc_65e4
    nop
loc_6569:
    mov ax, word ptr [bp+8]
    add ax, word ptr [bp-4]
    mov word ptr [bp-14h], ax
    mov al, byte ptr [bp-1ah]
    cbw
    or ax, ax
    je loc_6595
    cmp byte ptr [bp-19h], 0
    jne loc_6583
    jmp short loc_65e4
    nop
loc_6583:
    mov ax, word ptr [bp+8]
    cmp ax, word ptr ds:[v_port_left]
    jl loc_65b6
    mov ax, word ptr [bp-14h]
    cmp ax, word ptr ds:[v_port_right]
    jg loc_65b6
loc_6595:
    push di
    mov al, byte ptr [bp-22h]
    add al, byte ptr [bp-21h]
    xor ah, ah
    mov ch, ah
    mov bx, word ptr [bp+8]
    mov cl, byte ptr [bp-4]
    mov di, word ptr [bp-1ch]
    mov es, word ptr [bp-1eh]
    mov dx, word ptr [bp+0ah]
    call dword ptr ds:[v_solid_span]
    pop di
    jmp short loc_65e4
loc_65b6:
    mov ax, word ptr [bp+8]
    cmp ax, word ptr ds:[v_port_left]
    jge loc_65d4
    mov ax, word ptr ds:[v_port_left]
    sub ax, word ptr [bp+8]
    mov word ptr [bp-16h], ax
    sub word ptr [bp-4], ax
    jle loc_65e4
    add word ptr [bp+8], ax
    jmp short loc_6595
    jmp short loc_65e4
loc_65d4:
    mov ax, word ptr [bp-14h]
    sub ax, word ptr ds:[v_port_right]
    dec ax
    mov word ptr [bp-16h], ax
    sub word ptr [bp-4], ax
    jg loc_6595
loc_65e4:
    mov ax, word ptr [bp-14h]
    mov word ptr [bp+8], ax
    jmp near ptr loc_62c1
    jmp near ptr loc_62c1
loc_65f0:
    test word ptr [bp-2], 40h
    je loc_6638
    and word ptr [bp-2], 3fh
    jne loc_6600
    jmp near ptr loc_687a
loc_6600:
    push word ptr [bp-2]
    push cs
    call scaled_delta
    add sp, 2
    mov word ptr [bp-4], ax
    mov ax, word ptr [bp-2]
    add word ptr ds:[v_scale_origin], ax
    test byte ptr [bp+0ch], 2
    je loc_6623
    mov ax, word ptr [bp-4]
    sub word ptr [bp+8], ax
    jmp near ptr loc_62c1
loc_6623:
    mov ax, word ptr [bp-4]
    add word ptr [bp+8], ax
    jmp near ptr loc_62c1
    jmp near ptr loc_62c1
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
    jmp near ptr loc_62c1
loc_6638:
    and word ptr [bp-2], 3fh
    mov ax, word ptr [bp-2]
    neg ax
    push ax
    push cs
    call scaled_delta
    add sp, 2
    cwd
    xor ax, dx
    sub ax, dx
    mov word ptr [bp-4], ax
    mov ax, word ptr [bp-2]
    sub word ptr ds:[v_scale_origin], ax
    test byte ptr [bp+0ch], 2
    je loc_6666
    mov ax, word ptr [bp-4]
    add word ptr [bp+8], ax
    jmp short loc_666c
loc_6666:
    mov ax, word ptr [bp-4]
    sub word ptr [bp+8], ax
loc_666c:
    les bx, dword ptr [bp-0ah]
    mov al, byte ptr es:[bx]
    mov ah, 0
    mov word ptr [bp-2], ax
    test ax, 0c0h
    jne loc_66b8
    and ax, 3fh
    mov word ptr [bp-10h], ax
    or ax, ax
    je loc_66b8
    inc word ptr [bp-0ah]
    mov cl, 6
    shl word ptr [bp-10h], cl
    push word ptr [bp-10h]
    push cs
    call scaled_delta
    add sp, 2
    mov word ptr [bp-4], ax
    mov ax, word ptr ds:[v_scale_origin]
    sub ax, word ptr [bp-10h]
    mov word ptr ds:[v_scale_origin], ax
    test byte ptr [bp+0ch], 2
    je loc_66b2
    mov ax, word ptr [bp-4]
    add word ptr [bp+8], ax
    jmp short loc_66b8
loc_66b2:
    mov ax, word ptr [bp-4]
    sub word ptr [bp+8], ax
loc_66b8:
    mov ax, word ptr [bp-24h]
    mov dx, word ptr [bp-26h]
    add word ptr [bp-2ah], dx
    adc word ptr [bp-28h], ax
    mov ax, word ptr [bp-28h]
    cwd
    mov word ptr [bp-20h], ax
    mov ax, word ptr [bp-2ch]
    cmp ax, word ptr [bp-20h]
    jne loc_66ee
    mov ax, word ptr [bp-0ch]
    mov dx, word ptr [bp-0eh]
    mov word ptr [bp-8], ax
    mov word ptr [bp-0ah], dx
    mov ax, word ptr [bp-2eh]
    mov word ptr [bp+8], ax
    mov ax, word ptr [bp-32h]
    mov word ptr ds:[v_scale_origin], ax
    jmp near ptr loc_67f3
loc_66ee:
    mov ax, word ptr [bp-20h]
    sub ax, word ptr [bp-2ch]
    cwd
    xor ax, dx
    sub ax, dx
    dec ax
    mov word ptr [bp-16h], ax
    or ax, ax
    jne loc_6704
    jmp near ptr loc_67f3
loc_6704:
    jmp near ptr loc_67ea
loc_6707:
    les bx, dword ptr [bp-0ah]
    mov al, byte ptr es:[bx]
    mov ah, 0
    mov word ptr [bp-2], ax
    inc word ptr [bp-0ah]
    and ax, 3fh
    mov word ptr [bp-4], ax
    push ax
    push cs
    call scaled_delta
    add sp, 2
    mov word ptr [bp-6], ax
    test byte ptr [bp+0ch], 2
    je loc_6731
    neg ax
    mov word ptr [bp-6], ax
loc_6731:
    test word ptr [bp-2], 80h
    je loc_6767
    mov ax, word ptr [bp-4]
    add word ptr ds:[v_scale_origin], ax
    test word ptr [bp-2], 40h
    je loc_6758
    mov ax, word ptr [bp-6]
    add word ptr [bp+8], ax
    mov ax, word ptr [bp-4]
    inc ax
    sar ax, 1
    add word ptr [bp-0ah], ax
    jmp near ptr loc_67ea
loc_6758:
    mov ax, word ptr [bp-6]
    add word ptr [bp+8], ax
    inc word ptr [bp-0ah]
    jmp near ptr loc_67ea
    jmp near ptr loc_67ea
loc_6767:
    test word ptr [bp-2], 40h
    je loc_678e
    cmp word ptr [bp-4], 0
    jne loc_6777
    jmp near ptr loc_687a
loc_6777:
    mov ax, word ptr [bp-4]
    add word ptr ds:[v_scale_origin], ax
    mov ax, word ptr [bp-6]
    add word ptr [bp+8], ax
    jmp short loc_67ea
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
    jmp short loc_67ea
loc_678e:
    mov ax, word ptr [bp-4]
    sub word ptr ds:[v_scale_origin], ax
    mov ax, word ptr [bp-6]
    sub word ptr [bp+8], ax
    les bx, dword ptr [bp-0ah]
    mov al, byte ptr es:[bx]
    mov ah, 0
    mov word ptr [bp-2], ax
    test ax, 0c0h
    jne loc_67e7
    and ax, 3fh
    mov word ptr [bp-10h], ax
    or ax, ax
    je loc_67e7
    inc word ptr [bp-0ah]
    mov cl, 6
    shl word ptr [bp-10h], cl
    push word ptr [bp-10h]
    push cs
    call scaled_delta
    add sp, 2
    mov word ptr [bp-4], ax
    mov ax, word ptr ds:[v_scale_origin]
    sub ax, word ptr [bp-10h]
    mov word ptr ds:[v_scale_origin], ax
    test byte ptr [bp+0ch], 2
    je loc_67e1
    mov ax, word ptr [bp-4]
    add word ptr [bp+8], ax
    jmp short loc_67e7
loc_67e1:
    mov ax, word ptr [bp-4]
    sub word ptr [bp+8], ax
loc_67e7:
    dec word ptr [bp-16h]
loc_67ea:
    cmp word ptr [bp-16h], 0
    je loc_67f3
    jmp near ptr loc_6707
loc_67f3:
    mov ax, word ptr [bp-8]
    mov dx, word ptr [bp-0ah]
    mov word ptr [bp-0ch], ax
    mov word ptr [bp-0eh], dx
    mov ax, word ptr [bp-20h]
    mov word ptr [bp-2ch], ax
    mov ax, word ptr [bp+8]
    mov word ptr [bp-2eh], ax
    mov ax, word ptr ds:[v_scale_origin]
    mov word ptr [bp-32h], ax
    dec word ptr [bp+10h]
    je loc_687a
    test byte ptr [bp+0ch], 2
    je loc_682a
    mov bx, word ptr ds:[v_scale_origin]
    shl bx, 1
    mov ax, word ptr [bx+v_scaled_rows]
    neg ax
    jmp short loc_6834
loc_682a:
    mov bx, word ptr ds:[v_scale_origin]
    shl bx, 1
    mov ax, word ptr [bx+v_scaled_rows]
loc_6834:
    mov dx, word ptr [bp-30h]
    add dx, ax
    mov word ptr [bp+8], dx
    mov ax, word ptr [bp-12h]
    add word ptr [bp+0ah], ax
    cmp byte ptr [bp-1ah], 0
    je loc_6868
    mov ax, word ptr [bp+0ah]
    cmp ax, word ptr ds:[v_port_bottom]
    jg loc_685c
    cmp ax, word ptr ds:[v_port_top]
    jl loc_685c
    mov ax, 1
    jmp short loc_685e
loc_685c:
    xor ax, ax
loc_685e:
    mov byte ptr [bp-19h], al
    or al, al
    jne loc_6868
    jmp near ptr loc_62c1
loc_6868:
    mov bx, word ptr [bp+0ah]
    shl bx, 1
    mov ax, word ptr [bx+v_screen_rows]
    mov word ptr [bp-1ch], ax
    jmp near ptr loc_62c1
    jmp near ptr loc_62c1
loc_687a:
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

VIDEO_TEXT ends
end
