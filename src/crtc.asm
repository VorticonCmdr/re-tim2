; 30FC:209B. Program the VGA split line and vertical display limit.
MOUSE_TEXT segment byte public 'CODE'
assume cs:MOUSE_TEXT
public _set_split_line, _set_display_end

begin_crtc macro regnum
    push bp
    mov bp,sp
    push si
    push di
    push ax
    push bx
    push dx
    mov bx,[bp+6]
    mov dx,3d4h
    mov al,regnum
    out dx,al
    inc dx
    mov al,bl
    out dx,al
endm

end_crtc macro
    pop dx
    pop bx
    pop ax
    pop di
    pop si
    mov sp,bp
    pop bp
    retf
endm

; Bits 8 and 9 of line compare share registers 7 and 9 with other fields.
_set_split_line proc far
    begin_crtc 18h
    dec dx
    mov al,7
    out dx,al
    inc dx
    in al,dx
    and al,0efh
    mov bl,bh
    and bl,1
    rept 4
        shl bl,1
    endm
    or al,bl
    out dx,al
    dec dx
    mov al,9
    out dx,al
    inc dx
    in al,dx
    and al,0bfh
    mov bl,bh
    and bl,2
    rept 5
        shl bl,1
    endm
    or al,bl
    out dx,al
    end_crtc
_set_split_line endp

_set_display_end proc far
    begin_crtc 12h
    dec dx
    mov al,15h
    out dx,al
    inc dx
    mov al,bl
    out dx,al
    end_crtc
_set_display_end endp
MOUSE_TEXT ends
end
