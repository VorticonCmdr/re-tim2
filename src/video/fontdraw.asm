; 0ADD:4D1B. Font selection, glyph measurement and text drawing.
.286
include video.inc

extrn _video_line:far
extrn _put_pixel:far

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

public _present_page
public _use_font
public _font_slot_height
public font_loaded
public _measure_near_text
public _measure_text
public _draw_near_text
public _draw_text
public _measure_char

; 4D1B
page_read:
    jmp dword ptr ds:[v_drv_page_read]

; 4D1F
page_write:
    jmp dword ptr ds:[v_drv_page_write]

; 4D23
_present_page:
    jmp dword ptr ds:[v_drv_present_page]

; 4D27
_use_font:
    push bp
    mov bp, sp
    sub sp, 6
    push si
    push di
    mov si, word ptr [bp+6]
    xor di, di
    or si, si
    jne loc_4d81
    mov ax, word ptr ds:[v_font_data_seg]
    mov dx, word ptr ds:[v_font_data]
    mov word ptr [bp-4], ax
    mov word ptr [bp-6], dx
    or dx, ax
    je loc_4d7b
    mov ax, 1
    mov di, ax
    shl ax, 1
    shl ax, 1
    add ax, v_font_data
    mov word ptr [bp-2], ax
    jmp short loc_4d74
loc_4d5a:
    mov bx, word ptr [bp-2]
    mov ax, word ptr [bx+2]
    mov dx, word ptr [bx]
    cmp ax, word ptr [bp-4]
    jne loc_4d6f
    cmp dx, word ptr [bp-6]
    jne loc_4d6f
    jmp near ptr loc_4df9
loc_4d6f:
    inc di
    add word ptr [bp-2], 4
loc_4d74:
    cmp di, 14h
    jl loc_4d5a
    jmp short loc_4df9
loc_4d7b:
    xor di, di
    jmp short loc_4df9
    jmp short loc_4df9
loc_4d81:
    push si
    nop
    push cs
    call font_loaded
    add sp, 2
    or ax, ax
    je loc_4df9
    mov di, si
    mov al, byte ptr [si+v_ds_8a92]
    mov byte ptr ds:[v_ds_8a92], al
    mov al, byte ptr [si+v_font_width]
    mov byte ptr ds:[v_font_width], al
    mov al, byte ptr [si+v_font_height]
    mov byte ptr ds:[v_font_height], al
    mov al, byte ptr [si+v_ds_8b96]
    mov byte ptr ds:[v_ds_8b96], al
    mov al, byte ptr [si+v_ds_45ac]
    mov byte ptr ds:[v_ds_45ac], al
    mov al, byte ptr [si+v_ds_45c0]
    mov byte ptr ds:[v_ds_45c0], al
    mov bx, si
    shl bx, 1
    shl bx, 1
    mov ax, word ptr [bx+v_font_data_seg]
    mov dx, word ptr [bx+v_font_data]
    mov word ptr ds:[v_font_data_seg], ax
    mov word ptr ds:[v_font_data], dx
    mov bx, si
    shl bx, 1
    shl bx, 1
    mov ax, word ptr [bx+v_glyph_widths_seg]
    mov dx, word ptr [bx+v_glyph_widths]
    mov word ptr ds:[v_glyph_widths_seg], ax
    mov word ptr ds:[v_glyph_widths], dx
    mov bx, si
    shl bx, 1
    shl bx, 1
    mov ax, word ptr [bx+v_glyph_offsets_seg]
    mov dx, word ptr [bx+v_glyph_offsets]
    mov word ptr ds:[v_glyph_offsets_seg], ax
    mov word ptr ds:[v_glyph_offsets], dx
loc_4df9:
    mov ax, di
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

; 4E01
font_slot_width:
    push bp
    mov bp, sp
    sub sp, 2
    push si
    mov si, word ptr [bp+6]
    push si
    nop
    push cs
    call font_loaded
    add sp, 2
    or ax, ax
    jne loc_4e1c
    or si, si
    jne loc_4e25
loc_4e1c:
    mov al, byte ptr [si+v_font_width]
    mov byte ptr [bp-1], al
    jmp short loc_4e29
loc_4e25:
    mov byte ptr [bp-1], 0
loc_4e29:
    mov al, byte ptr [bp-1]
    mov ah, 0
    pop si
    mov sp, bp
    pop bp
    retf

; 4E33
_font_slot_height:
    push bp
    mov bp, sp
    sub sp, 2
    push si
    mov si, word ptr [bp+6]
    push si
    nop
    push cs
    call font_loaded
    add sp, 2
    or ax, ax
    jne loc_4e4e
    or si, si
    jne loc_4e57
loc_4e4e:
    mov al, byte ptr [si+v_font_height]
    mov byte ptr [bp-1], al
    jmp short loc_4e5b
loc_4e57:
    mov byte ptr [bp-1], 0
loc_4e5b:
    mov al, byte ptr [bp-1]
    mov ah, 0
    pop si
    mov sp, bp
    pop bp
    retf

; 4E65. Font handles 1 through 19 have their own slots. Zero selects the current font.
font_loaded:
    push bp
    mov bp, sp
    mov dx, word ptr [bp+6]
    or dx, dx
    jle loc_4e89
    cmp dx, 14h
    jge loc_4e89
    mov bx, dx
    shl bx, 1
    shl bx, 1
    mov ax, word ptr [bx+v_font_data]
    or ax, word ptr [bx+v_font_data_seg]
    je loc_4e89
    mov ax, 1
    jmp short loc_4e8b
loc_4e89:
    xor ax, ax
loc_4e8b:
    pop bp
    retf

; 4E8D
_measure_near_text:
    push bp
    mov bp, sp
    push ds
    push word ptr [bp+6]
    nop
    push cs
    call _measure_text
    add sp, 4
    pop bp
    retf

; 4E9E
_measure_text:
    push bp
    mov bp, sp
    push si
    push di
    xor si, si
    mov ax, word ptr ds:[v_glyph_widths]
    or ax, word ptr ds:[v_glyph_widths_seg]
    je loc_4eb3
    mov ax, 1
    jmp short loc_4eb5
loc_4eb3:
    xor ax, ax
loc_4eb5:
    mov di, ax
    jmp short loc_4ef1
loc_4eb9:
    les bx, dword ptr [bp+6]
    mov al, byte ptr es:[bx]
    mov ah, 0
    mov dl, byte ptr ds:[v_ds_45ac]
    mov dh, 0
    sub ax, dx
    mov cx, ax
    inc word ptr [bp+6]
    or cx, cx
    jl loc_4ef1
    mov al, byte ptr ds:[v_ds_45c0]
    mov ah, 0
    cmp ax, cx
    jle loc_4ef1
    or di, di
    je loc_4eea
    les bx, dword ptr ds:[v_glyph_offsets]
    add bx, cx
    mov al, byte ptr es:[bx]
    jmp short loc_4eed
loc_4eea:
    mov al, byte ptr ds:[v_font_width]
loc_4eed:
    mov ah, 0
    add si, ax
loc_4ef1:
    les bx, dword ptr [bp+6]
    cmp byte ptr es:[bx], 0
    jne loc_4eb9
    mov ax, si
    pop di
    pop si
    pop bp
    retf

; 4F00
render_glyph:
    push bp
    mov bp, sp
    sub sp, 18h
    push si
    push di
    mov si, word ptr [bp+0ah]
    mov al, byte ptr ds:[v_text_color]
    mov byte ptr [bp-5], al
    mov al, byte ptr [bp+6]
    mov ah, 0
    mov dl, byte ptr ds:[v_ds_45ac]
    mov dh, 0
    sub ax, dx
    mov word ptr [bp-14h], ax
    cmp word ptr [bp-14h], 0
    jl loc_4f31
    mov al, byte ptr ds:[v_ds_45c0]
    mov ah, 0
    cmp ax, word ptr [bp-14h]
    jg loc_4f39
loc_4f31:
    xor ax, ax
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
loc_4f39:
    test byte ptr ds:[v_ds_8a92], 1
    je loc_4f74
    les bx, dword ptr ds:[v_glyph_offsets]
    add bx, word ptr [bp-14h]
    mov al, byte ptr es:[bx]
    mov ah, 0
    mov word ptr [bp-10h], ax
    mov al, byte ptr ds:[v_font_height]
    mov ah, 0
    mov word ptr [bp-12h], ax
    mov ax, word ptr [bp-14h]
    shl ax, 1
    les bx, dword ptr ds:[v_glyph_widths]
    add bx, ax
    mov ax, word ptr ds:[v_font_data_seg]
    mov dx, word ptr ds:[v_font_data]
    add dx, word ptr es:[bx]
    mov word ptr [bp-2], ax
    mov word ptr [bp-4], dx
    jmp short loc_4fd8
loc_4f74:
    cmp byte ptr ds:[v_ds_8a92], 2
    jne loc_4fa6
    mov al, byte ptr ds:[v_font_width]
    mov ah, 0
    mov word ptr [bp-10h], ax
    mov al, byte ptr ds:[v_font_height]
    mov ah, 0
    mov word ptr [bp-12h], ax
    mov ax, word ptr [bp-14h]
    imul word ptr [bp-10h]
    imul word ptr [bp-12h]
    mov dx, word ptr ds:[v_font_data_seg]
    mov bx, word ptr ds:[v_font_data]
    add bx, ax
    mov word ptr [bp-2], dx
    mov word ptr [bp-4], bx
    jmp short loc_4fd8
loc_4fa6:
    mov al, byte ptr ds:[v_font_width]
    mov ah, 0
    mov word ptr [bp-10h], ax
    mov al, byte ptr ds:[v_font_height]
    mov ah, 0
    mov word ptr [bp-12h], ax
    mov ax, word ptr [bp-10h]
    add ax, 7
    shr ax, 1
    shr ax, 1
    shr ax, 1
    imul word ptr [bp-14h]
    imul word ptr [bp-12h]
    mov dx, word ptr ds:[v_font_data_seg]
    mov bx, word ptr ds:[v_font_data]
    add bx, ax
    mov word ptr [bp-2], dx
    mov word ptr [bp-4], bx
loc_4fd8:
    mov ax, word ptr [bp+8]
    cmp ax, word ptr ds:[v_port_left]
    jl loc_4ffb
    cmp si, word ptr ds:[v_port_top]
    jl loc_4ffb
    add ax, word ptr [bp-10h]
    cmp ax, word ptr ds:[v_port_right]
    ja loc_4ffb
    mov ax, si
    add ax, word ptr [bp-12h]
    cmp ax, word ptr ds:[v_port_bottom]
    jbe loc_5007
loc_4ffb:
    mov word ptr [bp-16h], VIDEO_TEXT
    mov word ptr [bp-18h], offset _put_pixel
    jmp short loc_5014
loc_5007:
    mov ax, word ptr ds:[v_drv_put_pixel+2]
    mov dx, word ptr ds:[v_drv_put_pixel]
    mov word ptr [bp-16h], ax
    mov word ptr [bp-18h], dx
loc_5014:
    cmp byte ptr ds:[v_ds_8a92], 1
    ja loc_5021
    mov byte ptr [bp-0ch], 1
    jmp short loc_5025
loc_5021:
    mov byte ptr [bp-0ch], 0
loc_5025:
    test byte ptr ds:[v_text_mode], 4
    je loc_5039
    mov ax, word ptr [bp-12h]
    shr ax, 1
    mov dx, word ptr [bp+8]
    add dx, ax
    mov word ptr [bp+8], dx
loc_5039:
    mov word ptr [bp-0ah], 0
    jmp near ptr loc_517c
loc_5041:
    mov al, byte ptr ds:[v_text_mode]
    cbw
    test ax, 1
    jne loc_5064
    mov al, byte ptr ds:[v_text_background]
    mov byte ptr ds:[v_pen_color], al
    push si
    mov ax, word ptr [bp+8]
    add ax, word ptr [bp-10h]
    push ax
    push si
    push word ptr [bp+8]
    call _video_line
    add sp, 8
loc_5064:
    mov byte ptr [bp-0bh], 80h
    mov word ptr [bp-8], 0
    jmp near ptr loc_5159
loc_5070:
    cmp byte ptr [bp-0ch], 0
    je loc_5097
    mov al, byte ptr [bp-0bh]
    mov ah, 0
    or ax, ax
    jne loc_5086
    mov byte ptr [bp-0bh], 80h
    inc word ptr [bp-4]
loc_5086:
    les bx, dword ptr [bp-4]
    mov al, byte ptr es:[bx]
    and al, byte ptr [bp-0bh]
    mov byte ptr [bp-0dh], al
    shr byte ptr [bp-0bh], 1
    jmp short loc_50c9
loc_5097:
    les bx, dword ptr [bp-4]
    mov al, byte ptr es:[bx]
    mov byte ptr [bp-0dh], al
    or al, al
    je loc_50bd
    cmp byte ptr [bp-0dh], 5
    jae loc_50b7
    mov ah, 0
    mov bx, ax
    mov al, byte ptr [bx+v_ds_53e6]
    mov byte ptr ds:[v_text_color], al
    jmp short loc_50bd
loc_50b7:
    mov al, byte ptr [bp-0dh]
    mov byte ptr ds:[v_text_color], al
loc_50bd:
    mov ax, word ptr [bp-10h]
    dec ax
    cmp ax, word ptr [bp-8]
    jbe loc_50c9
    inc word ptr [bp-4]
loc_50c9:
    mov ax, word ptr [bp+8]
    add ax, word ptr [bp-8]
    mov di, ax
    cmp byte ptr [bp-0dh], 0
    je loc_5137
    test byte ptr ds:[v_text_mode], 10h
    je loc_510f
    add ax, si
    test ax, 1
    je loc_50f4
    mov al, byte ptr ds:[v_text_color]
    cbw
    push ax
    push si
    push di
    call dword ptr [bp-18h]
    add sp, 6
    jmp short loc_5156
loc_50f4:
    test byte ptr ds:[v_text_mode], 2
    je loc_5156
    mov al, byte ptr ds:[v_text_color]
    cbw
    push ax
    push si
    mov ax, di
    inc ax
    push ax
    call dword ptr [bp-18h]
    add sp, 6
    jmp short loc_5156
    jmp short loc_5156
loc_510f:
    mov al, byte ptr ds:[v_text_color]
    cbw
    push ax
    push si
    push di
    call dword ptr [bp-18h]
    add sp, 6
    test byte ptr ds:[v_text_mode], 2
    je loc_5156
    mov al, byte ptr ds:[v_text_color]
    cbw
    push ax
    push si
    mov ax, di
    inc ax
    push ax
    call dword ptr [bp-18h]
    add sp, 6
    jmp short loc_5156
    jmp short loc_5156
loc_5137:
    test byte ptr ds:[v_text_mode], 8
    je loc_5156
    mov al, byte ptr ds:[v_ds_8b96]
    mov ah, 0
    cmp ax, word ptr [bp-0ah]
    jne loc_5156
    mov al, byte ptr [bp-5]
    mov ah, 0
    push ax
    push si
    push di
    call dword ptr [bp-18h]
    add sp, 6
loc_5156:
    inc word ptr [bp-8]
loc_5159:
    mov ax, word ptr [bp-8]
    cmp ax, word ptr [bp-10h]
    jae loc_5164
    jmp near ptr loc_5070
loc_5164:
    test byte ptr ds:[v_text_mode], 4
    je loc_5175
    test word ptr [bp-0ah], 1
    je loc_5175
    dec word ptr [bp+8]
loc_5175:
    inc word ptr [bp-0ah]
    inc si
    inc word ptr [bp-4]
loc_517c:
    mov ax, word ptr [bp-0ah]
    cmp ax, word ptr [bp-12h]
    jae loc_5187
    jmp near ptr loc_5041
loc_5187:
    mov al, byte ptr [bp-5]
    mov byte ptr ds:[v_text_color], al
    mov ax, word ptr [bp-10h]
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

; 5196
_draw_near_text:
    push bp
    mov bp, sp
    push word ptr [bp+0ah]
    push word ptr [bp+8]
    push ds
    push word ptr [bp+6]
    nop
    push cs
    call _draw_text
    add sp, 8
    pop bp
    retf

; 51AD
_draw_text:
    push bp
    mov bp, sp
    sub sp, 0ch
    push si
    push di
    mov word ptr [bp-8], 0
    mov al, byte ptr ds:[v_font_width]
    mov ah, 0
    mov word ptr [bp-2], ax
    mov ax, word ptr [bp+6]
    or ax, word ptr [bp+8]
    jne loc_51cd
    jmp near ptr loc_5314
loc_51cd:
    cmp byte ptr ds:[v_text_mode], 1
    jle loc_51d7
    jmp near ptr loc_530b
loc_51d7:
    mov al, byte ptr ds:[v_port_enabled]
    cbw
    or ax, ax
    je loc_51e2
    jmp near ptr loc_530b
loc_51e2:
    cmp byte ptr ds:[v_ds_8a92], 1
    jbe loc_51ec
    jmp near ptr loc_530b
loc_51ec:
    jmp near ptr loc_52ca
loc_51ef:
    cmp word ptr [bp-2], 8
    jbe loc_5214
    push word ptr [bp+0ch]
    push word ptr [bp+0ah]
    les bx, dword ptr [bp+6]
    mov al, byte ptr es:[bx]
    push ax
    push cs
    call render_glyph
    add sp, 6
    mov dx, word ptr [bp+0ah]
    add dx, ax
    mov word ptr [bp+0ah], dx
    jmp near ptr loc_52c7
loc_5214:
    les bx, dword ptr [bp+6]
    mov al, byte ptr es:[bx]
    mov ah, 0
    mov dl, byte ptr ds:[v_ds_45ac]
    mov dh, 0
    sub ax, dx
    mov word ptr [bp-6], ax
    mov ax, word ptr ds:[v_glyph_widths]
    or ax, word ptr ds:[v_glyph_widths_seg]
    je loc_5264
    les bx, dword ptr ds:[v_glyph_offsets]
    add bx, word ptr [bp-6]
    mov al, byte ptr es:[bx]
    mov ah, 0
    mov word ptr [bp-2], ax
    mov al, byte ptr ds:[v_font_height]
    mov ah, 0
    mov word ptr [bp-4], ax
    mov ax, word ptr [bp-6]
    shl ax, 1
    les bx, dword ptr ds:[v_glyph_widths]
    add bx, ax
    mov ax, word ptr ds:[v_font_data_seg]
    mov dx, word ptr ds:[v_font_data]
    add dx, word ptr es:[bx]
    mov word ptr [bp-0ah], ax
    mov word ptr [bp-0ch], dx
    jmp short loc_52a2
loc_5264:
    cmp word ptr [bp-8], 0
    jne loc_528c
    mov al, byte ptr ds:[v_font_width]
    mov ah, 0
    mov word ptr [bp-2], ax
    mov al, byte ptr ds:[v_font_height]
    mov ah, 0
    mov word ptr [bp-4], ax
    mov ax, word ptr [bp-2]
    add ax, 7
    shr ax, 1
    shr ax, 1
    shr ax, 1
    imul word ptr [bp-4]
    mov word ptr [bp-8], ax
loc_528c:
    mov ax, word ptr [bp-6]
    imul word ptr [bp-8]
    mov dx, word ptr ds:[v_font_data_seg]
    mov bx, word ptr ds:[v_font_data]
    add bx, ax
    mov word ptr [bp-0ah], dx
    mov word ptr [bp-0ch], bx
loc_52a2:
    push bp
    push si
    push di
    mov es, word ptr [bp-0ah]
    mov si, word ptr [bp-0ch]
    mov bx, word ptr [bp-2]
    mov cx, word ptr [bp-4]
    mov dx, word ptr [bp+0ah]
    mov bp, word ptr [bp+0ch]
    call dword ptr ds:[v_drv_500a]
    pop di
    pop si
    pop bp
    mov ax, word ptr [bp+0ah]
    add ax, word ptr [bp-2]
    mov word ptr [bp+0ah], ax
loc_52c7:
    inc word ptr [bp+6]
loc_52ca:
    les bx, dword ptr [bp+6]
    cmp byte ptr es:[bx], 0
    je loc_52d6
    jmp near ptr loc_51ef
loc_52d6:
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
    jmp short loc_530b
loc_52de:
    push word ptr [bp+0ch]
    push word ptr [bp+0ah]
    les bx, dword ptr [bp+6]
    mov al, byte ptr es:[bx]
    push ax
    push cs
    call render_glyph
    add sp, 6
    mov word ptr [bp-2], ax
    mov ax, word ptr [bp+0ah]
    add ax, word ptr [bp-2]
    mov word ptr [bp+0ah], ax
    test byte ptr ds:[v_text_mode], 2
    je loc_5308
    inc word ptr [bp+0ah]
loc_5308:
    inc word ptr [bp+6]
loc_530b:
    les bx, dword ptr [bp+6]
    cmp byte ptr es:[bx], 0
    jne loc_52de
loc_5314:
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

; 531A
_measure_char:
    push bp
    mov bp, sp
    sub sp, 2
    push si
    push di
    mov dx, word ptr [bp+6]
    mov si, word ptr [bp+8]
    mov di, word ptr [bp+0ah]
    mov al, byte ptr ds:[v_ds_45ac]
    mov ah, 0
    sub dx, ax
    or dx, dx
    jl loc_533f
    mov al, byte ptr ds:[v_ds_45c0]
    mov ah, 0
    cmp ax, dx
    jg loc_5347
loc_533f:
    xor ax, ax
    pop di
    pop si
    mov sp, bp
    pop bp
    retf
loc_5347:
    mov ax, word ptr ds:[v_glyph_widths]
    or ax, word ptr ds:[v_glyph_widths_seg]
    je loc_5367
    les bx, dword ptr ds:[v_glyph_offsets]
    add bx, dx
    mov al, byte ptr es:[bx]
    mov ah, 0
    mov cx, ax
    mov al, byte ptr ds:[v_font_height]
    mov ah, 0
    mov word ptr [bp-2], ax
    jmp short loc_5376
loc_5367:
    mov al, byte ptr ds:[v_font_width]
    mov ah, 0
    mov cx, ax
    mov al, byte ptr ds:[v_font_height]
    mov ah, 0
    mov word ptr [bp-2], ax
loc_5376:
    or si, si
    je loc_537c
    mov word ptr [si], cx
loc_537c:
    or di, di
    je loc_5385
    mov ax, word ptr [bp-2]
    mov word ptr [di], ax
loc_5385:
    mov ax, 1
    pop di
    pop si
    mov sp, bp
    pop bp
    retf

VIDEO_TEXT ends
end
