; 3AD7:105E. VQT bit reader and two versions of the opaque decoder.
; A node has four split flags, high bit first. Pixel indices within
; each leaf are stored top to bottom, then left to right.
_DATA segment word public 'DATA'
extrn _draw_page:word, _screen_rows:word, _solid_span:dword
_DATA ends
_BSS segment word public 'BSS'
extrn _vqt_stream:word
_BSS ends
DGROUP group _DATA, _BSS

FRAMES_TEXT segment byte public 'CODE'
assume cs:FRAMES_TEXT, ds:DGROUP, ss:DGROUP
public _read_bits, _screen_tree, _screen_leaf, _copy_pixels
public _frame_tree, _frame_leaf

; Use the old bit position in DX:AX to fetch the next unaligned word.
; Keep the bottom three bits of the position for the final shift.
fetch_bits macro base
    mov es,[base+6]
    mov base,cx
    mov cx,ax
    rept 3
        shr dx,1
        rcr ax,1
    endm
    add base,ax
    mov ax,es:[base]
    and cl,7
    shr ax,cl
endm

fixed_bits macro count
    mov bx,_vqt_stream
    mov ax,[bx]
    mov dx,[bx+2]
    mov cx,ax
    add cx,count
    mov [bx],cx
    mov cx,dx
    adc cx,0
    mov [bx+2],cx
    mov cx,[bx+4]
    fetch_bits bx
endm

; BX = bit count. Rotating FF00h creates the low-bit mask for 0..8.
variable_bits macro
    mov bp,_vqt_stream
    mov ax,0ff00h
    mov cx,bx
    rol ax,cl
    xor ah,ah
    mov bx,ax
    mov ax,[bp]
    mov dx,[bp+2]
    add [bp],cx
    adc word ptr [bp+2],0
    mov cx,[bp+4]
    fetch_bits bp
    and ax,bx
    pop bp
endm

_read_bits proc near
    push bp
    mov bp,sp
    mov bx,[bp+4]
    variable_bits
    ret
_read_bits endp

x0      equ word ptr [bp+4]
y0      equ word ptr [bp+6]
width0  equ word ptr [bp+8]
height0 equ word ptr [bp+10]

enter_block macro size
    push bp
    mov bp,sp
    sub sp,size
    push si
    push di
endm

leave_block macro size
    pop di
    pop si
    add sp,size
    pop bp
    retn
endm

; Right and bottom children take the extra pixel at odd sizes.
quadrant macro mask,tree,leaf
    local terminal,done
    mov ax,di
    if mask and 3
        mov bx,ax
        inc ax
    endif
    shr ax,1
    push ax
    mov ax,si
    if mask eq 1
        mov cx,ax
        inc ax
    elseif mask eq 4
        mov bx,ax
        inc ax
    endif
    shr ax,1
    push ax
    if mask and 3
        shr bx,1
        add bx,y0
        push bx
    else
        push y0
    endif
    if mask eq 1
        shr cx,1
        add cx,x0
        push cx
    elseif mask eq 4
        shr bx,1
        add bx,x0
        push bx
    else
        push x0
    endif
    test byte ptr [bp-2],mask
    jz terminal
    call tree
    jmp short done
terminal:
    call leaf
done:
    add sp,8
endm

split_tree macro tree,leaf
    local empty
empty:
    leave_block 2
tree proc near
    enter_block 2
    mov si,width0
    mov di,height0
    mov ax,si
    or ax,di
    jz empty
    fixed_bits 4
    and ax,15
    mov [bp-2],al
    quadrant 8,tree,leaf
    quadrant 4,tree,leaf
    quadrant 2,tree,leaf
    quadrant 1,tree,leaf
    leave_block 2
tree endp
endm

; FrameStream contains four far destinations after the stream header,
; followed by the row offsets. This path writes through the first one.
frame_address macro col,row
    mov di,_vqt_stream
    lea bx,[di+24]
    mov ax,row
    shl ax,1
    add bx,ax
    mov bx,[bx]
    mov ax,col
    add bx,ax
    les di,[di+8]
    add di,bx
endm

put_color macro screen,col,row
    if screen
        mov ch,al
        mov bx,row
        shl bx,1
        mov bx,_screen_rows[bx]
        mov ax,col
        mov cl,al
        shr ax,1
        shr ax,1
        add bx,ax
        and cl,3
        mov dx,3c4h
        mov ax,102h
        shl ah,cl
        out dx,ax
        mov ax,_draw_page
        mov es,ax
        mov es:[bx],ch
    else
        ifidni <col>,<x0>
            mov di,x0
        endif
        mov dl,al
        mov cx,di
        frame_address cx,row
        mov al,dl
        stosb
        mov di,cx
    endif
endm

solid_color macro screen
    local scanline,pixel
    fixed_bits 8
    if screen
        mov bx,y0
        shl bx,1
        mov di,_screen_rows[bx]
        mov bx,_draw_page
        mov es,bx
        mov si,height0
scanline:
        mov cx,width0
        mov bx,x0
        push di
        mov ah,al
        call _solid_span
        pop di
        add di,80
        dec si
        jnz scanline
    else
        mov [bp-2],al
        mov dx,y0
scanline:
        mov si,x0
        mov cx,width0
pixel:
        frame_address si,dx
        mov al,[bp-2]
        stosb
        inc si
        loop pixel
        inc dx
        dec height0
        jnz scanline
    endif
endm

bits_per_pixel equ word ptr [bp-2]
colors         equ word ptr [bp-4]
area           equ word ptr [bp-6]
x_end          equ word ptr [bp-8]
y_end          equ word ptr [bp-10]
table_size     equ 10ah

decode_leaf macro leaf,screen
    local empty,block,measure,read_count,measure_index,got_index
    local raw_pixel,compressed,palette,load_color,indexed_pixel,done
empty:
    leave_block table_size
leaf proc near
    enter_block table_size
    mov ax,height0
    or ax,ax
    jz empty
    mov di,ax
    mov ax,width0
    or ax,ax
    jz empty
    mov si,ax
    cmp si,1
    jne block
    cmp di,1
    jne block
    fixed_bits 8
    put_color screen,x0,y0
    leave_block table_size

    ; The palette size minus one occupies ceil(log2(area)) bits, capped at 8.
block:
    mov ax,si
    mov bx,di
    mul bl
    mov area,ax
    mov cx,8
    or ah,ah
    jnz read_count
    xor cx,cx
    dec al
measure:
    inc cx
    shr al,1
    jnz measure
read_count:
    push bp
    mov bx,cx
    variable_bits
    xor cx,cx
    mov colors,ax
    or al,al
    jz got_index
measure_index:
    inc cx
    shr al,1
    jnz measure_index
got_index:
    mov ax,x0
    mov di,ax
    add ax,width0
    mov x_end,ax
    mov ax,y0
    mov si,ax
    add ax,height0
    mov y_end,ax
    mov bits_per_pixel,cx
    inc byte ptr [bp-4]

    ; Choose raw bytes when the palette plus indices would be as large.
    mov ax,area
    mov bx,ax
    rept 3
        shl bx,1
    endm
    mul bits_per_pixel
    mov cx,colors
    rept 3
        shl cx,1
    endm
    add ax,cx
    cmp bx,ax
    ja compressed
raw_pixel:
    fixed_bits 8
    put_color screen,di,si
    inc si
    cmp si,y_end
    jl raw_pixel
    mov si,y0
    inc di
    cmp di,x_end
    jl raw_pixel
    leave_block table_size
compressed:
    cmp byte ptr [bp-4],1
    jne palette
    solid_color screen
    leave_block table_size

palette:
    lea di,[bp-table_size]
load_color:
    fixed_bits 8
    mov bx,ds
    mov es,bx
    stosb
    dec byte ptr [bp-4]
    jnz load_color
    mov di,x0
indexed_pixel:
    push bp
    mov bx,bits_per_pixel
    variable_bits
    lea bx,[bp-table_size]
    add bx,ax
    mov al,[bx]
    put_color screen,di,si
    inc si
    cmp si,y_end
    jl indexed_pixel
    mov si,y0
    inc di
    cmp di,x_end
    if screen
        jae done
        jmp indexed_pixel
    else
        jge done
        jmp short indexed_pixel
    endif
done:
    leave_block table_size
leaf endp
endm

split_tree _screen_tree,_screen_leaf
decode_leaf _screen_leaf,1

; Forward copy also slides unread bytes to the start of the input buffer.
_copy_pixels proc near
    push bp
    mov bp,sp
    push ds
    push si
    push di
    les di,[bp+4]
    lds si,[bp+8]
    mov cx,[bp+12]
    shr cx,1
    rep movsw
    jnc even_size
    movsb
even_size:
    pop di
    pop si
    pop ds
    pop bp
    ret
_copy_pixels endp

split_tree _frame_tree,_frame_leaf
decode_leaf _frame_leaf,0
FRAMES_TEXT ends
end
