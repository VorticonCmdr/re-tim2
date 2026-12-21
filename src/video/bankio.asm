; 0ADD:6880. Tagged resource banks and nested chunk search.
.286
include video.inc

extrn _close_output:far
extrn _open_output:far
extrn _resource_read:far
extrn _resource_rewind:far
extrn _resource_seek:far
extrn _resource_tell:far

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

public _save_bank
public _restore_bank
public _open_bank
public _find_chunk
public _bank_size
public _close_bank
public _is_bank

; 6880. Search five 67-byte bank records by file handle.
bank_by_handle:
    push bp
    mov bp, sp
    push si
    mov si, word ptr [bp+6]
    mov cx, 4
    jmp short loc_68a8
loc_688c:
    mov ax, cx
    mov dx, 43h
    imul dx
    mov bx, ax
    cmp word ptr [bx+v_bank_slots], si
    jne loc_68a8
    mov ax, cx
    mov dx, 43h
    imul dx
    add ax, v_bank_slots
    pop si
    pop bp
    retf
loc_68a8:
    dec cx
    jge loc_688c
    xor ax, ax
    pop si
    pop bp
    retf

; 68B0
free_bank_slot:
    push bp
    mov bp, sp
    sub sp, 6
    push si
    push di
    mov si, word ptr [bp+6]
    mov di, 43h
    mov bx, word ptr [bp+6]
    mov ax, word ptr [bx]
    mov word ptr [bp-2], ax
    mov ax, word ptr [bx+1dh]
    mov dx, word ptr [bx+1bh]
    mov word ptr [bp-4], ax
    mov word ptr [bp-6], dx
    jmp short loc_68d8
loc_68d4:
    mov byte ptr [si], 0
    inc si
loc_68d8:
    dec di
    jge loc_68d4
    mov bx, word ptr [bp+6]
    mov ax, word ptr [bp-4]
    mov dx, word ptr [bp-6]
    mov word ptr [bx+1dh], ax
    mov word ptr [bx+1bh], dx
    mov ax, word ptr [bp-2]
    mov word ptr [bx], ax
    push ax
    call _resource_rewind
    add sp, 2
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

; 68FE
rewind_bank:
    push bp
    mov bp, sp
    push si
    push di
    mov si, word ptr [bp+6]
    mov di, word ptr [bp+8]
    mov dx, word ptr [bp+0ah]
    jmp short loc_6920
loc_690e:
    mov bx, si
    inc si
    mov al, byte ptr [bx]
    mov bx, di
    inc di
    cmp al, byte ptr [bx]
    je loc_6920
    xor ax, ax
    pop di
    pop si
    pop bp
    retf
loc_6920:
    cmp byte ptr [si], 0
    jne loc_692a
    cmp byte ptr [di], 0
    je loc_6931
loc_692a:
    mov ax, dx
    dec dx
    or ax, ax
    jne loc_690e
loc_6931:
    mov ax, 1
    pop di
    pop si
    pop bp
    retf

; 6938
_save_bank:
    push bp
    mov bp, sp
    sub sp, 2
    push si
    push di
    cmp word ptr [bp+8], 0
    je loc_695d
    cmp word ptr [bp+6], 0
    je loc_695d
    push word ptr [bp+8]
    push cs
    call bank_by_handle
    add sp, 2
    mov word ptr [bp-2], ax
    or ax, ax
    jne loc_6965
loc_695d:
    xor ax, ax
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
loc_6965:
    mov si, word ptr [bp-2]
    mov ax, ds
    mov di, word ptr [bp+6]
    push ds
    pop es
    push ax
    mov ds, ax
    mov cx, 21h
    rep movsw
    movsb
    pop ds
    mov ax, word ptr [bp+6]
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

; 6982
_restore_bank:
    push bp
    mov bp, sp
    sub sp, 2
    push si
    push di
    cmp word ptr [bp+6], 0
    je loc_69a8
    mov bx, word ptr [bp+6]
    cmp word ptr [bx], 0
    je loc_69a8
    push word ptr [bx]
    push cs
    call bank_by_handle
    add sp, 2
    mov word ptr [bp-2], ax
    or ax, ax
    jne loc_69b0
loc_69a8:
    xor ax, ax
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
loc_69b0:
    mov si, word ptr [bp+6]
    mov ax, ds
    mov di, word ptr [bp-2]
    push ds
    pop es
    push ax
    mov ds, ax
    mov cx, 21h
    rep movsw
    movsb
    pop ds
    xor ax, ax
    push ax
    mov bx, word ptr [bp-2]
    push word ptr [bx+3dh]
    push word ptr [bx+3bh]
    push word ptr [bx]
    call _resource_seek
    add sp, 8
    mov ax, 1
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

; 69E3
_open_bank:
    push bp
    mov bp, sp
    push si
    xor ax, ax
    push ax
    push cs
    call bank_by_handle
    add sp, 2
    mov si, ax
    or ax, ax
    jne loc_69fc
    xor ax, ax
    pop si
    pop bp
    retf
loc_69fc:
    mov ax, v_bank_read_mode
    push ax
    push word ptr [bp+6]
    call _open_output
    add sp, 4
    mov word ptr [si], ax
    or ax, ax
    jne loc_6a16
    xor ax, ax
    pop si
    pop bp
    retf
loc_6a16:
    mov ax, 2
    push ax
    xor ax, ax
    push ax
    push ax
    push word ptr [si]
    call _resource_seek
    add sp, 8
    push word ptr [si]
    call _resource_tell
    add sp, 2
    or ax, 0
    or dx, 8000h
    mov word ptr [si+1dh], dx
    mov word ptr [si+1bh], ax
    push si
    push cs
    call free_bank_slot
    add sp, 2
    mov ax, word ptr [si]
    pop si
    pop bp
    retf

; 6A4C
save_chunk_state:
    push bp
    mov bp, sp
    push si
    push di
    mov si, v_current_bank
    mov di, word ptr [bp+6]
    push ds
    pop es
    mov cx, 21h
    rep movsw
    movsb
    xor ax, ax
    push ax
    mov bx, word ptr [bp+6]
    push word ptr [bx+3dh]
    push word ptr [bx+3bh]
    push word ptr [bx]
    call _resource_seek
    add sp, 8
    mov dx, 0ffffh
    mov ax, 0ffffh
    pop di
    pop si
    pop bp
    retf

; 6A7F
_find_chunk:
    push bp
    mov bp, sp
    sub sp, 6
    push si
    push di
    cmp word ptr [bp+6], 0
    je loc_6a9e
    push word ptr [bp+6]
    push cs
    call bank_by_handle
    add sp, 2
    mov word ptr [bp-2], ax
    or ax, ax
    jne loc_6aaa
loc_6a9e:
    mov dx, 0ffffh
    mov ax, 0ffffh
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
loc_6aaa:
    mov word ptr [bp-4], 0ffffh
loc_6aaf:
    inc word ptr [bp-4]
    mov ax, word ptr [bp-4]
    mov bx, word ptr [bp+8]
    add bx, ax
    cmp byte ptr [bx], 0
    jne loc_6aaf
    cmp word ptr [bp-4], 0
    je loc_6acc
    test word ptr [bp-4], 3
    je loc_6ad8
loc_6acc:
    mov dx, 0ffffh
    mov ax, 0ffffh
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
loc_6ad8:
    mov si, word ptr [bp-2]
    mov ax, ds
    mov di, v_current_bank
    push ds
    pop es
    push ax
    mov ds, ax
    mov cx, 21h
    rep movsw
    movsb
    pop ds
    mov ax, 19h
    push ax
    mov ax, word ptr [bp-2]
    add ax, 2
    push ax
    push word ptr [bp+8]
    push cs
    call rewind_bank
    add sp, 6
    or ax, ax
    jne loc_6b08
    jmp near ptr loc_6bf2
loc_6b08:
    cmp word ptr [bp+0ah], 0
    jne loc_6b34
    mov bx, word ptr [bp-2]
    push word ptr [bx]
    call _resource_tell
    add sp, 2
    mov bx, word ptr [bp-2]
    cmp dx, word ptr [bx+3dh]
    jne loc_6b34
    cmp ax, word ptr [bx+3bh]
    jne loc_6b34
    mov dx, word ptr [bx+3dh]
    mov ax, word ptr [bx+3bh]
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
loc_6b34:
    cmp word ptr [bp+0ah], -1
    jne loc_6b5f
    xor ax, ax
    push ax
    mov bx, word ptr [bp-2]
    push word ptr [bx+3dh]
    push word ptr [bx+3bh]
    push word ptr [bx]
    call _resource_seek
    add sp, 8
    mov bx, word ptr [bp-2]
    mov dx, word ptr [bx+3dh]
    mov ax, word ptr [bx+3bh]
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
loc_6b5f:
    mov bx, word ptr [bp-2]
    cmp word ptr [bx+39h], 0
    je loc_6bd3
    cmp word ptr [bp+0ah], 0
    je loc_6bbe
    mov ax, word ptr [bp+0ah]
    mov word ptr [bp-6], ax
    mov ax, word ptr [bx+39h]
    cmp ax, word ptr [bp+0ah]
    jge loc_6b82
    sub word ptr [bp+0ah], ax
    jmp near ptr loc_6c14
loc_6b82:
    mov bx, word ptr [bp-2]
    mov ax, word ptr [bx+39h]
    cmp ax, word ptr [bp+0ah]
    jle loc_6b97
    push bx
    push cs
    call free_bank_slot
    add sp, 2
    jmp short loc_6c14
loc_6b97:
    xor ax, ax
    push ax
    mov bx, word ptr [bp-2]
    push word ptr [bx+3dh]
    push word ptr [bx+3bh]
    push word ptr [bx]
    call _resource_seek
    add sp, 8
    mov bx, word ptr [bp-2]
    mov dx, word ptr [bx+3dh]
    mov ax, word ptr [bx+3bh]
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
    jmp short loc_6c14
loc_6bbe:
    mov bx, word ptr [bp-2]
    mov ax, word ptr [bx+39h]
    mov dx, 1
    mov word ptr [bp+0ah], dx
    add ax, dx
    mov word ptr [bp-6], ax
    jmp short loc_6c14
    jmp short loc_6c14
loc_6bd3:
    mov ax, word ptr [bp+0ah]
    mov word ptr [bp-6], ax
    or ax, ax
    je loc_6be9
    push word ptr [bp-2]
    push cs
    call free_bank_slot
    add sp, 2
    jmp short loc_6c14
loc_6be9:
    mov word ptr [bp+0ah], 1
    jmp short loc_6c14
    jmp short loc_6c14
loc_6bf2:
    cmp word ptr [bp+0ah], 0
    jle loc_6c0a
    push word ptr [bp-2]
    push cs
    call free_bank_slot
    add sp, 2
    mov ax, word ptr [bp+0ah]
    mov word ptr [bp-6], ax
    jmp short loc_6c14
loc_6c0a:
    mov word ptr [bp+0ah], 1
    mov word ptr [bp-6], 0
loc_6c14:
    mov bx, word ptr [bp-2]
    mov ax, word ptr [bx+37h]
    sar ax, 1
    sar ax, 1
    shl ax, 1
    shl ax, 1
    add bx, ax
    mov ax, word ptr [bx+1dh]
    xor dx, dx
    and ax, 8000h
    or dx, ax
    jne loc_6c3f
    mov bx, word ptr [bp-2]
    mov ax, word ptr [bx+41h]
    mov dx, word ptr [bx+3fh]
    add word ptr [bx+3bh], dx
    adc word ptr [bx+3dh], ax
loc_6c3f:
    xor ax, ax
    push ax
    mov bx, word ptr [bp-2]
    push word ptr [bx+3dh]
    push word ptr [bx+3bh]
    push word ptr [bx]
    call _resource_seek
    add sp, 8
    jmp near ptr loc_6e15
loc_6c58:
    mov bx, word ptr [bp-2]
    mov ax, word ptr [bx+37h]
    sar ax, 1
    sar ax, 1
    shl ax, 1
    shl ax, 1
    add bx, ax
    mov ax, word ptr [bx+1dh]
    mov dx, word ptr [bx+1bh]
    and dx, 0ffffh
    and ax, 7fffh
    mov bx, word ptr [bp-2]
    cmp ax, word ptr [bx+3dh]
    jne loc_6ca0
    cmp dx, word ptr [bx+3bh]
    jne loc_6ca0
    cmp word ptr [bx+37h], 0
    jne loc_6c95
    push bx
    push cs
    call save_chunk_state
    add sp, 2
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
loc_6c95:
    mov bx, word ptr [bp-2]
    sub word ptr [bx+37h], 4
    jmp short loc_6c58
    jmp short loc_6c58
loc_6ca0:
    mov bx, word ptr [bp-2]
    mov ax, word ptr [bx+37h]
    sar ax, 1
    sar ax, 1
    shl ax, 1
    shl ax, 1
    add bx, ax
    mov ax, word ptr [bx+1dh]
    xor dx, dx
    and ax, 8000h
    or dx, ax
    jne loc_6ce1
    mov bx, word ptr [bp-2]
    mov ax, word ptr [bx+41h]
    mov dx, word ptr [bx+3fh]
    add word ptr [bx+3bh], dx
    adc word ptr [bx+3dh], ax
    xor ax, ax
    push ax
    push word ptr [bx+3dh]
    push word ptr [bx+3bh]
    push word ptr [bx]
    call _resource_seek
    add sp, 8
    jmp near ptr loc_6c58
loc_6ce1:
    mov bx, word ptr [bp-2]
    push word ptr [bx]
    mov ax, 4
    push ax
    mov ax, 1
    push ax
    mov ax, word ptr [bp-2]
    add ax, word ptr [bx+37h]
    add ax, 2
    push ax
    call _resource_read
    add sp, 8
    cmp ax, 4
    je loc_6d15
    push word ptr [bp-2]
    push cs
    call save_chunk_state
    add sp, 2
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
loc_6d15:
    mov bx, word ptr [bp-2]
    add word ptr [bx+37h], 4
    mov ax, word ptr [bx+37h]
    cmp ax, 18h
    jl loc_6d32
    push bx
    push cs
    call save_chunk_state
    add sp, 2
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
loc_6d32:
    mov bx, word ptr [bp-2]
    mov ax, word ptr [bp-2]
    add ax, word ptr [bx+37h]
    mov bx, ax
    mov byte ptr [bx+2], 0
    mov bx, word ptr [bp-2]
    add word ptr [bx+3bh], 8
    adc word ptr [bx+3dh], 0
    push word ptr [bx]
    mov ax, 1
    push ax
    mov ax, 4
    push ax
    mov ax, word ptr [bp-2]
    add ax, 3fh
    push ax
    call _resource_read
    add sp, 8
    cmp ax, 1
    je loc_6d7a
    push word ptr [bp-2]
    push cs
    call save_chunk_state
    add sp, 2
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
loc_6d7a:
    mov bx, word ptr [bp-2]
    mov ax, word ptr [bx+3dh]
    mov dx, word ptr [bx+3bh]
    add dx, word ptr [bx+3fh]
    adc ax, word ptr [bx+41h]
    mov bx, word ptr [bx+37h]
    sar bx, 1
    sar bx, 1
    shl bx, 1
    shl bx, 1
    mov si, word ptr [bp-2]
    add si, bx
    mov word ptr [si+1dh], ax
    mov word ptr [si+1bh], dx
    mov bx, word ptr [bp-2]
    and word ptr [bx+3fh], 0ffffh
    and word ptr [bx+41h], 7fffh
    cmp word ptr [bx+41h], 0
    jl loc_6dd7
    jne loc_6db9
    cmp word ptr [bx+3fh], 0
    jb loc_6dd7
loc_6db9:
    mov bx, word ptr [bp-2]
    mov si, word ptr [bp-2]
    mov ax, word ptr [si+1dh]
    mov dx, word ptr [si+1bh]
    and dx, 0ffffh
    and ax, 7fffh
    cmp word ptr [bx+41h], ax
    jb loc_6de7
    jne loc_6dd7
    cmp word ptr [bx+3fh], dx
    jb loc_6de7
loc_6dd7:
    push word ptr [bp-2]
    push cs
    call save_chunk_state
    add sp, 2
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
loc_6de7:
    mov bx, word ptr [bp-2]
    mov ax, word ptr [bx+37h]
    cmp ax, word ptr [bp-4]
    je loc_6df5
    jmp near ptr loc_6c58
loc_6df5:
    push word ptr [bp-4]
    push word ptr [bp+8]
    mov ax, word ptr [bp-2]
    add ax, 2
    push ax
    push cs
    call rewind_bank
    add sp, 6
    or ax, ax
    jne loc_6e10
    jmp near ptr loc_6c58
loc_6e10:
    jmp short loc_6e15
    jmp near ptr loc_6c58
loc_6e15:
    mov ax, word ptr [bp+0ah]
    dec word ptr [bp+0ah]
    or ax, ax
    je loc_6e22
    jmp near ptr loc_6c58
loc_6e22:
    mov bx, word ptr [bp-2]
    mov ax, word ptr [bp-6]
    mov word ptr [bx+39h], ax
    mov dx, word ptr [bx+3dh]
    mov ax, word ptr [bx+3bh]
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

; 6E37
_bank_size:
    push bp
    mov bp, sp
    sub sp, 2
    push si
    mov si, word ptr [bp+6]
    or si, si
    je loc_6e54
    push si
    push cs
    call bank_by_handle
    add sp, 2
    mov word ptr [bp-2], ax
    or ax, ax
    jne loc_6e5f
loc_6e54:
    mov dx, 0ffffh
    mov ax, 0ffffh
    pop si
    mov sp, bp
    pop bp
    retf
loc_6e5f:
    mov bx, word ptr [bp-2]
    mov dx, word ptr [bx+41h]
    mov ax, word ptr [bx+3fh]
    pop si
    mov sp, bp
    pop bp
    retf

; 6E6D
_close_bank:
    push bp
    mov bp, sp
    push si
    push di
    mov di, word ptr [bp+6]
    or di, di
    je loc_6e87
    push di
    push cs
    call bank_by_handle
    add sp, 2
    mov si, ax
    or ax, ax
    jne loc_6e8d
loc_6e87:
    xor ax, ax
    pop di
    pop si
    pop bp
    retf
loc_6e8d:
    mov word ptr [si], 0
    push di
    call _close_output
    add sp, 2
    mov ax, 1
    pop di
    pop si
    pop bp
    retf

; 6EA1
_is_bank:
    push bp
    mov bp, sp
    push word ptr [bp+6]
    push cs
    call bank_by_handle
    add sp, 2
    or ax, ax
    je loc_6eb7
    mov ax, 1
    jmp short loc_6eb9
loc_6eb7:
    xor ax, ax
loc_6eb9:
    pop bp
    retf

VIDEO_TEXT ends
end
