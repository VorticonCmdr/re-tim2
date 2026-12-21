; 0ADD:538E. Framebuffer allocation and release.
.286
include video.inc

extrn _far_fill:far

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

public _capture_box
public _pixel_bytes
public _alloc_pixels
public _free_pixels

; 538E
_capture_box:
    jmp dword ptr ds:[v_drv_capture_box]

; 5392
_pixel_bytes:
    jmp dword ptr ds:[v_drv_pixel_bytes]

; 5396
_alloc_pixels:
    push bp
    mov bp, sp
    mov ax, word ptr [bp+8]
    mov bx, word ptr [bp+6]
    cmp ax, bx
    jne loc_53a8
    cmp ax, 0ffffh
    je loc_53f3
loc_53a8:
    mov dx, bx
    shr ax, 1
    rcr bx, 1
    shr ax, 1
    rcr bx, 1
    shr ax, 1
    rcr bx, 1
    shr ax, 1
    rcr bx, 1
    and dx, 0fh
    je loc_53c0
    inc bx
loc_53c0:
    mov ah, 48h
    int 21h
    jae loc_53cd
    xor ax, ax
    xor dx, dx
    jmp short loc_540d
    nop
loc_53cd:
    mov dx, ax
    mov ax, word ptr [bp+0ch]
    and ax, 1
    je loc_540d
    push dx
    mov ax, word ptr [bp+8]
    push ax
    mov ax, word ptr [bp+6]
    push ax
    xor ax, ax
    push ax
    push dx
    push ax
    call _far_fill
    add sp, 0ah
    pop dx
    xor ax, ax
    jmp short loc_540d
    nop
loc_53f3:
    mov ah, 48h
    int 21h
    mov ax, bx
    xor bx, bx
    shl ax, 1
    rcl bx, 1
    shl ax, 1
    rcl bx, 1
    shl ax, 1
    rcl bx, 1
    shl ax, 1
    rcl bx, 1
    mov dx, bx
loc_540d:
    pop bp
    retf

; 540F
_free_pixels:
    push bp
    mov bp, sp
    push es
    mov ax, word ptr [bp+8]
    mov dx, word ptr [bp+6]
    or dx, ax
    je loc_5423
    mov es, ax
    mov ah, 49h
    int 21h
loc_5423:
    pop es
    pop bp
    retf

VIDEO_TEXT ends
end
