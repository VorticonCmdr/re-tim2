; Round DX:BX up to paragraphs, then use DOS resize memory block.
.286
DRIVER_TEXT segment byte public 'CODE'
assume cs:DRIVER_TEXT
public _resize_block
; 3C60:3F6F
_resize_block proc far
    push bp
    mov bp,sp
    mov bx,[bp+0ah]
    mov dx,[bp+0ch]
    test bx,0fh
    jz paragraphs
    add bx,10h
    adc dx,0
paragraphs:
    rept 4
        shr dx,1
        rcr bx,1
    endm
    mov es,[bp+8]
    mov ah,4ah
    int 21h
    jc done
    xor ax,ax
done:
    pop bp
    retf
_resize_block endp
DRIVER_TEXT ends
end
