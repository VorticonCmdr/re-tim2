; 30FC:1765. Read and write VGA DAC entries in RGB triples.
MOUSE_TEXT segment byte public 'CODE'
assume cs:MOUSE_TEXT
public _read_dac, _write_dac, _pixels_to_planes, _planes_to_pixels

wait_retrace macro
    local wait_start
    mov cx,[bp+12]
    mov ax,cx
    shl ax,1
    add cx,ax
    mov bx,[bp+10]
    mov dx,3dah
wait_start:
    in al,dx
    and al,8
    jz wait_start
    mov dx,3c7h
    in al,dx
    and al,3
endm

_read_dac proc far
    push bp
    mov bp,sp
    push di
    mov di,[bp+6]
    mov ax,[bp+8]
    mov es,ax
    or ax,di
    jz read_done
    wait_retrace
    or al,al
    jz read_index
    mov dx,3c9h
    in al,dx
    mov dx,3c7h
read_index:
    mov ax,bx
    out dx,al
    mov dx,3c9h
    cli
read_component:
    in al,dx
    stosb
    loop read_component
    sti
read_done:
    pop di
    pop bp
    ret
_read_dac endp

_write_dac proc far
    push bp
    mov bp,sp
    push si
    push ds
    mov si,[bp+6]
    mov ax,[bp+8]
    mov ds,ax
    or ax,si
    jz write_done
    wait_retrace
    cmp al,3
    jz write_index
    mov dx,3c9h
    out dx,al
write_index:
    mov dx,3c8h
    mov ax,bx
    out dx,al
    mov dx,3c9h
    cli
write_component:
    lodsb
    out dx,al
    loop write_component
    sti
write_done:
    pop ds
    pop si
    pop bp
    ret
_write_dac endp

; 17EF. Transpose eight color indices. Each byte register accumulates
; one bit plane, with the leftmost pixel in the most significant bit.
_pixels_to_planes proc far
    push bp
    mov bp,sp
    push si
    push di
    push ds
    mov si,[bp+6]
    mov ax,[bp+8]
    mov ds,ax
    mov di,[bp+10]
    mov ax,[bp+12]
    mov es,ax
    mov ax,[bp+14]
    rept 3
        shr ax,1
    endm
    mov [bp+14],ax
pixel_group:
    push ax
    push bp
    irp displacement,<0,2,4,6>
        mov bp,[si+displacement]
        rept 2
            irp plane,<ah,al,bh,bl,ch,cl,dh,dl>
                shr bp,1
                rcl plane,1
            endm
        endm
    endm
    pop bp
    push di
    irp plane,<ah,al,bh,bl,ch,cl,dh>
        mov es:[di],plane
        add di,[bp+14]
    endm
    mov es:[di],dl
    pop di
    inc di
    add si,8
    pop ax
    dec ax
    jz planes_done
    jmp pixel_group
planes_done:
    pop ds
    pop di
    pop si
    pop bp
    ret
_pixels_to_planes endp

; 195E. Consume the high bit of each source plane to reconstruct a pixel.
; The shifts modify the source bytes in place.
_planes_to_pixels proc far
    push bp
    mov bp,sp
    sub sp,4
    push si
    push di
    push ds
    mov ax,[bp+10]
    rept 4
        shr ax,1
    endm
    add ax,[bp+12]
    mov es,ax
    mov di,[bp+10]
    and di,15
    mov si,[bp+6]
    mov ax,[bp+8]
    mov ds,ax
    mov ax,[bp+14]
    rept 3
        shr ax,1
    endm
    mov [bp-4],ax
    sub ax,ax
    mov [bp-2],ax
next_group:
    mov dx,8
    mov bx,[bp-4]
next_pixel:
    mov ax,[bp+6]
    add ax,[bp-2]
    mov si,ax
    sub ax,ax
    mov cx,[bp+16]
next_plane:
    shl byte ptr [si],1
    rcr al,1
    add si,bx
    loop next_plane
    mov cx,8
    sub cx,[bp+16]
    jz store_pixel
shift_pixel:
    shr al,1
    loop shift_pixel
store_pixel:
    stosb
    sub dx,1
    jnz next_pixel
    add word ptr [bp-2],1
    mov ax,[bp-2]
    cmp ax,[bp-4]
    jl next_group
    pop ds
    pop di
    pop si
    add sp,4
    pop bp
    ret
_planes_to_pixels endp
MOUSE_TEXT ends
end
