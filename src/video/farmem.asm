; 0ADD:5A9F. Normalized far addresses, overlap-safe copies and fills.
.286
include video.inc

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

public move_far
public copy_far_bytes
public _far_fill
public normalize_pointer

; 5A9F. Move whole paragraphs from AX into DX, leaving the low nibble in AX.
normalize_dx_ax:
    push cx
    mov cx, ax
    and ax, 0fh
    shr cx, 1
    shr cx, 1
    shr cx, 1
    shr cx, 1
    add dx, cx
    pop cx
    ret

; 5AB1
normalize_back:
    call normalize_dx_ax
    test dh, 0f0h
    je far_adjust
    add ax, 0fff0h
    sub dx, 0fffh
    ret

far_adjust:
    shl dx, 1
    shl dx, 1
    shl dx, 1
    shl dx, 1
    add ax, dx
    sub dx, dx
    ret

; 5ACE
add_far_offset:
    add ax, bx
    sbb bx, bx
    and bx, 1000h
    add dx, bx
    mov bx, cx
    mov cl, 5
    clc
    rcr bx, cl
    add dx, bx
    ret

; 5AE2
subtract_far_offset:
    neg bx
    add ax, bx
    sbb bx, bx
    not bx
    and bx, 1000h
    sub dx, bx
    call normalize_dx_ax
    mov bx, cx
    mov cl, 5
    clc
    rcr bx, cl
    sub dx, bx
    ret

; 5AFD
move_backward:
    jcxz loc_5b11
    test di, 1
    jne loc_5b07
    movsb
    dec cx
loc_5b07:
    dec si
    dec di
    shr cx, 1
    rep movsw
    rcl cx, 1
    inc si
    inc di
loc_5b11:
    rep movsb
    ret

; 5B14
move_forward:
    jcxz loc_5b26
    test di, 1
    je loc_5b1e
    movsb
    dec cx
loc_5b1e:
    shr cx, 1
    rep movsw
    rcl cx, 1
    rep movsb
loc_5b26:
    ret
normalize_proc dw 0
move_proc dw 0

; 5B2B. Choose copy direction and pointer normalization according to overlap.
move_far:
    push bp
    mov bp, sp
    sub sp, 4
    push si
    push di
    push ds
    mov word ptr cs:[normalize_proc], offset normalize_dx_ax
    mov word ptr cs:[move_proc], offset move_forward
    mov ax, word ptr [bp+6]
    mov dx, word ptr [bp+8]
    mov word ptr [bp-4], ax
    mov word ptr [bp-2], dx
    call normalize_dx_ax
    mov word ptr [bp+6], ax
    mov word ptr [bp+8], dx
    mov ax, word ptr [bp+0ah]
    mov dx, word ptr [bp+0ch]
    call normalize_dx_ax
    cmp dx, word ptr [bp+8]
    ja loc_5baa
    jb loc_5b71
    cmp ax, word ptr [bp+6]
    ja loc_5baa
    jb loc_5b71
    jmp near ptr loc_5bf6
loc_5b71:
    std
    mov word ptr cs:[normalize_proc], offset normalize_back
    mov word ptr cs:[move_proc], offset move_backward
    mov ax, word ptr [bp+6]
    mov dx, word ptr [bp+8]
    mov bx, word ptr [bp+0eh]
    mov cx, word ptr [bp+10h]
    sub bx, 1
    sbb cx, 0
    js loc_5bf6
    push cx
    push bx
    call add_far_offset
    mov word ptr [bp+6], ax
    mov word ptr [bp+8], dx
    mov ax, word ptr [bp+0ah]
    mov dx, word ptr [bp+0ch]
    pop bx
    pop cx
    call add_far_offset
loc_5baa:
    mov ds, dx
    mov si, ax
    mov es, word ptr [bp+8]
    mov di, word ptr [bp+6]
loc_5bb4:
    sub cx, cx
    mov bx, 7d00h
    cmp word ptr [bp+10h], cx
    jne loc_5bcb
    mov ax, word ptr [bp+0eh]
    cmp ax, cx
    je loc_5bf6
    cmp ax, bx
    jg loc_5bcb
    mov bx, ax
loc_5bcb:
    mov cx, bx
    mov ax, si
    mov dx, ds
    call word ptr cs:[normalize_proc]
    mov si, ax
    mov ds, dx
    mov ax, di
    mov dx, es
    call word ptr cs:[normalize_proc]
    mov di, ax
    mov es, dx
    call word ptr cs:[move_proc]
    sub ax, ax
    sub word ptr [bp+0eh], bx
    sbb word ptr [bp+10h], ax
    jmp short loc_5bb4
loc_5bf6:
    mov dx, word ptr [bp-2]
    mov ax, word ptr [bp-4]
    cld
    pop ds
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

; 5C04
copy_far_bytes:
    push bp
    mov bp, sp
    mov cx, word ptr [bp+0eh]
    jcxz loc_5c3c
    push si
    push di
    push ds
    mov ax, word ptr [bp+0ah]
    mov dx, word ptr [bp+0ch]
    call normalize_dx_ax
    mov ds, dx
    mov si, ax
    mov ax, word ptr [bp+6]
    mov dx, word ptr [bp+8]
    call normalize_dx_ax
    mov es, dx
    mov di, ax
    test di, 1
    jae loc_5c31
    movsb
    dec cx
loc_5c31:
    shr cx, 1
    rep movsw
    rcl cx, 1
    rep movsb
    pop ds
    pop di
    pop si
loc_5c3c:
    pop bp
    retf

; 5C3E
_far_fill:
    push bp
    mov bp, sp
    push si
    push di
    cld
    mov di, word ptr [bp+6]
    mov ax, word ptr [bp+8]
    mov es, ax
    mov ax, word ptr [bp+0ah]
    mov ah, al
    mov si, ax
loc_5c53:
    sub bx, bx
    mov cx, 7d00h
    cmp word ptr [bp+0eh], bx
    jne loc_5c6a
    mov ax, word ptr [bp+0ch]
    cmp ax, bx
    je loc_5c94
    cmp ax, cx
    jg loc_5c6a
    mov cx, ax
loc_5c6a:
    mov bx, cx
    mov ax, di
    mov dx, es
    call normalize_dx_ax
    mov di, ax
    mov es, dx
    mov ax, si
    cmp cx, 0ah
    jl loc_5c8a
    or di, di
    jp loc_5c84
    stosb
    dec cx
loc_5c84:
    shr cx, 1
    rep stosw
    rcl cl, 1
loc_5c8a:
    rep stosb
    sub word ptr [bp+0ch], bx
    sbb word ptr [bp+0eh], cx
    jmp short loc_5c53
loc_5c94:
    pop di
    pop si
    pop bp
    retf

; 5C98
compare_far_ptr:
    push bp
    mov bp, sp
    mov ax, word ptr [bp+6]
    mov dx, word ptr [bp+8]
    call normalize_dx_ax
    mov bx, ax
    mov cx, dx
    mov ax, word ptr [bp+0ah]
    mov dx, word ptr [bp+0ch]
    call normalize_dx_ax
    cmp cx, dx
    jb loc_5cbb
    ja loc_5cbf
    cmp bx, ax
    ja loc_5cbf
loc_5cbb:
    sbb ax, ax
    pop bp
    retf
loc_5cbf:
    mov ax, 1
    pop bp
    retf

; 5CC4
normalize_pointer:
    push bp
    mov bp, sp
    mov ax, word ptr [bp+6]
    mov dx, word ptr [bp+8]
    call normalize_dx_ax
    pop bp
    retf

VIDEO_TEXT ends
end
