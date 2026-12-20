; 2F91:0D2A. A bit in a plane represents one pixel, leftmost pixel first.
BITMAP_TEXT segment byte public 'CODE'
assume cs:BITMAP_TEXT
public _pixel_mask, _decode_planar
_pixel_mask db 80h,40h,20h,10h,08h,04h,02h,01h

; Write one plane, then move to the same position in the next plane.
plane macro color_bit
    local clear_bit
    test al,color_bit
    jz clear_bit
    or es:[di],bl
clear_bit:
    add di,dx
endm

; Toggle the mask bit for an opaque pixel. Wrap BL at byte boundaries
; and move back four planes to the first color bit.
advance macro finish
    local same_byte
    xor es:[di],bl
    inc x_pos
    dec cx
    jz finish
    shr bl,1
    jnz same_byte
    mov bl,80h
    inc di
same_byte:
    rept 4
        sub di,dx
    endm
endm

; 2F91:0D32. DS:SI reads packed data, ES:DI tracks the scanline.
; BL selects the pixel, DX is the distance between planes.
destination equ dword ptr [bp+6]
source      equ dword ptr [bp+10]
row_width   equ word ptr [bp+14]
height      equ word ptr [bp+16]
x_pos       equ word ptr [bp-2]
plane_size  equ word ptr [bp-4]
color_bias  equ byte ptr [bp-6]

_decode_planar proc far
    push bp
    mov bp,sp
    sub sp,6
    push ds
    push es
    push si
    push di

    ; Convert width to bytes and fill the mask after the four color planes.
    xor ax,ax
    mov x_pos,ax
    mov ax,row_width
    shr ax,1
    shr ax,1
    shr ax,1
    mov row_width,ax
    mul height
    mov plane_size,ax
    shr ax,1
    mov cx,ax
    mov ax,plane_size
    shl ax,1
    shl ax,1
    les di,destination
    add di,ax
    mov ax,0ffffh
    rep stosw
    test plane_size,1
    jz start_data
    stosb
start_data:
    les di,destination
    lds si,source
    lodsb
    mov ah,al
    rept 4
        shl al,1
    endm
    add al,ah
    mov color_bias,al

    ; Low six bits give the count. The two high bits select the command.
command:
    lodsb
    mov ah,al
    and al,3fh
    xor ch,ch
    mov cl,al
    test ah,80h
    jnz draw_run
    jmp control
draw_run:
    mov bx,x_pos
    mov dx,bx
    and bx,7
    mov bl,cs:_pixel_mask[bx]
    shr dx,1
    shr dx,1
    shr dx,1
    push di
    add di,dx
    mov dx,plane_size
    test ah,40h
    jnz literal
    jmp solid

    ; 11xxxxxx gives literal colors, high nibble first.
literal:
    lodsb
    add al,color_bias
    plane 10h
    plane 20h
    plane 40h
    plane 80h
    advance end_pair
    plane 1
    plane 2
    plane 4
    plane 8
    advance end_pair
    jmp short literal
end_pair:
    pop di
    jmp command

    ; 10xxxxxx repeats one color.
solid:
    lodsb
    add al,color_bias
repeat_color:
    plane 1
    plane 2
    plane 4
    plane 8
    advance end_solid
    jmp short repeat_color
end_solid:
    pop di
    jmp command

    ; 01xxxxxx skips transparent pixels. A zero skip ends the image.
control:
    test ah,40h
    jz newline
    or cx,cx
    jz done
    add x_pos,cx
    jmp command

    ; 00xxxxxx advances one row and rewinds x by a six- or twelve-bit count.
newline:
    add di,row_width
    sub x_pos,cx
    mov al,[si]
    test al,0c0h
    jnz next_line
    or al,al
    jz next_line
    inc si
    xor ah,ah
    rept 6
        shl ax,1
    endm
    sub x_pos,ax
next_line:
    jmp command
done:
    pop di
    pop si
    pop es
    pop ds
    add sp,6
    pop bp
    retf
_decode_planar endp
BITMAP_TEXT ends
end
