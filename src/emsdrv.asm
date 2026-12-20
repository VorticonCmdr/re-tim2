; 3087:0186. DOS expanded memory manager interface.
MAX_HANDLES equ 100
PAGE_MASK   equ 3fffh
EMM         equ 67h

_DATA segment word public 'DATA'
public _no_ems, _ems_pages, _ems_version, _ems_available, _ems_page
public _ems_handle, _ems_count, _ems_handles, _ems_first_page, _default_ems

_no_ems        dw 0
_ems_pages     dw 0
_ems_version   db 0
_ems_available db 0
_ems_page      dd 0
device_name    db 'EMMXXXX0'
fatal_message  db 13,10,'EMM fatal error',13,10,0
_ems_handle    dw 0
_ems_count     dw 0
_ems_handles   dw MAX_HANDLES dup (0)
handle_slot    dw 0
_ems_first_page dw 0
_default_ems   dw 0
_DATA ends
DGROUP group _DATA

EMS_TEXT segment byte public 'CODE'
assume cs:EMS_TEXT, ds:DGROUP
extrn _heap_alloc:near, _heap_free:near
public _map_ems, _create_ems, _release_memory, _allocate_ems, _free_ems
public _map_ems_pages, _map_ems_offset, _map_ems_upper
public _prepare_ems, _release_default_ems, _restore_ems

frame_segment equ word ptr _ems_page+2

; A short forward jump occupies the original three-byte branch slot.
jump_forward macro dest
    jmp short dest
    nop
endm

; DX is a handle. BX indexes the table in bytes.
find_handle macro failed
    local scan, found
    mov cx,MAX_HANDLES
    xor bx,bx
scan:
    cmp dx,_ems_handles[bx]
    je found
    inc bx
    inc bx
    loop scan
    jump_forward failed
found:
endm

; Map consecutive logical pages starting at BX. Error 8Ah ends a short
; mapping when the handle has fewer pages than the requested window.
map_window macro count,first,failed,by_page
    local next_page, mapped
    mov cx,count
    if by_page
        mov bx,[bp+8]
    endif
next_page:
    mov al,count
    sub al,cl
    if first
        add al,first
    endif
    mov ah,44h
    int EMM
    cmp ah,8ah
    je mapped
    or ah,ah
    jnz failed
    inc bx
    loop next_page
mapped:
    mov al,1
    mov _ems_available,al
    mov ax,[bp+6]
    mov _ems_handle,ax
endm

; Handle zero queries the current mapping.
_map_ems proc far
    push bp
    mov bp,sp
    cmp _ems_version,0
    jz map_failed
    mov dx,_ems_handle
    mov ax,[bp+6]
    or ax,ax
    jz map_done
    mov dx,ax
    mov cx,MAX_HANDLES
    xor bx,bx
    mov _ems_first_page,bx
map_scan:
    cmp dx,_ems_handles[bx]
    je map_found
    inc bx
    inc bx
    loop map_scan
    jump_forward map_failed
map_found:
    mov cx,4
    xor bx,bx
map_next:
    mov al,bl
    mov ah,44h
    int EMM
    cmp ah,8ah
    je map_ok
    or ah,ah
    jnz map_failed
    inc bx
    loop map_next
map_ok:
    mov al,1
    mov _ems_available,al
    jump_forward map_done
map_failed:
    xor dx,dx
map_done:
    mov ax,dx
    mov _ems_handle,ax
    pop bp
    ret
_map_ems endp

; 01DB. Verify the device signature, status, page frame and version.
; Only allocate after both a free slot and enough pages have been found.
_create_ems proc far
    push bp
    mov bp,sp
    cmp _no_ems,0
    jne no_driver
    mov ax,3567h
    int 21h
    mov ax,es
    or ax,ax
    jz no_driver
    push si
    push di
    mov di,10
    mov si,offset DGROUP:device_name
    mov cx,8
    repe cmpsb
    pop di
    pop si
    je check_driver
no_driver:
    jmp create_failed
check_driver:
    mov ah,40h
    int EMM
    or ah,ah
    jnz no_driver
    mov ah,41h
    int EMM
    or ah,ah
    jnz create_failed
    mov frame_segment,bx
    mov ah,46h
    int EMM
    or ah,ah
    jnz create_failed
    cmp al,32h
    jb no_driver
    mov _ems_version,al
    mov ah,42h
    int EMM
    or ah,ah
    jnz create_failed
    mov _ems_pages,bx
    or bx,bx
    jz create_failed
    mov cx,MAX_HANDLES
    cmp cx,_ems_count
    je create_failed
    xor bx,bx
find_slot:
    cmp _ems_handles[bx],0
    je slot_found
    inc bx
    inc bx
    loop find_slot
slot_found:
    mov handle_slot,bx
    mov ax,[bp+6]
    or ax,ax
    jz create_failed
    cmp ax,_ems_pages
    jg create_failed
    mov bx,ax
    mov ah,43h
    int EMM
    or ah,ah
    jnz create_failed
    sub _ems_pages,bx
    mov bx,handle_slot
    mov _ems_handles[bx],dx
    inc _ems_count
    push dx
    push cs
    call near ptr _map_ems
    pop dx
    mov ax,frame_segment
    mov es,ax
    mov ax,[bp+6]
    mov es:[0],ax
    mov ax,dx
    pop bp
    ret
create_failed:
    xor ax,ax
    pop bp
    ret
_create_ems endp

; 0292. Zero releases all registered handles. Stop at the first error.
release_slot macro
    mov ah,45h
    int EMM
    or ah,ah
    jnz release_done
    xor dx,dx
    mov _ems_handles[bx],dx
    dec _ems_count
endm

_release_memory proc far
    push bp
    mov bp,sp
    cmp _ems_version,0
    jz release_done
    mov dx,[bp+6]
    or dx,dx
    jz release_all
    mov cx,MAX_HANDLES
    xor bx,bx
release_scan:
    cmp _ems_handles[bx],dx
    je release_one
    inc bx
    inc bx
    loop release_scan
    jump_forward release_done
release_one:
    release_slot
    jump_forward release_done
release_all:
    mov cx,MAX_HANDLES
    xor bx,bx
release_next:
    mov dx,_ems_handles[bx]
    or dx,dx
    jz skip_slot
    release_slot
skip_slot:
    inc bx
    inc bx
    loop release_next
release_done:
    pop bp
    ret
_release_memory endp

; 02EF. Allocate in the mapped frame. Preserve the special return value
; 0000:FFFF for a request of FFFFFFFFh. Flag bit zero clears the payload.
_allocate_ems proc far
    push bp
    mov bp,sp
    cmp _ems_version,0
    jz alloc_failed
    cmp _ems_available,0
    jz alloc_failed
    mov ax,[bp+6]
    mov dx,[bp+8]
    cmp ax,dx
    jne check_size
    or ax,ax
    jz alloc_failed
    cmp ax,0ffffh
    jne alloc_failed
    xor dx,dx
    jump_forward alloc_done
check_size:
    or dx,dx
    jnz alloc_failed
    push ax
    push cs
    call _heap_alloc
    add sp,2
    cmp ax,dx
    je alloc_failed
    test word ptr [bp+12],1
    jz alloc_done
    push ax
    push di
    mov es,dx
    mov di,ax
    mov cx,[bp+6]
    xor al,al
    rep stosb
    pop di
    pop ax
    jump_forward alloc_done
alloc_failed:
    xor ax,ax
    xor dx,dx
alloc_done:
    pop bp
    ret
_allocate_ems endp

_free_ems proc far
    push bp
    mov bp,sp
    cmp _ems_version,0
    jz free_done
    cmp _ems_available,0
    jz free_done
    mov ax,[bp+6]
    mov dx,[bp+8]
    push dx
    push ax
    push cs
    call _heap_free
    pop ax
    pop ax
free_done:
    pop bp
    ret
_free_ems endp

; 0368. A zero handle returns the first logical page of the mapping.
_map_ems_pages proc far
    push bp
    mov bp,sp
    cmp _ems_version,0
    jz pages_failed
    mov ax,_ems_first_page
    mov dx,[bp+6]
    or dx,dx
    jz pages_done
    find_handle pages_failed
    map_window 4,0,pages_failed,1
    mov ax,[bp+8]
    mov _ems_first_page,ax
    jump_forward pages_done
pages_failed:
    xor ax,ax
pages_done:
    pop bp
    ret
_map_ems_pages endp

; Split a 32-bit byte offset into a 16K page number and an in-page
; offset. Return a far pointer in either the full frame or its upper half.
map_offset macro upper
    local failed, done
    push bp
    mov bp,sp
    cmp _ems_version,0
    jz failed
    mov dx,[bp+6]
    or dx,dx
    jz failed
    find_handle failed
    mov ax,[bp+8]
    mov dx,[bp+10]
    shl ax,1
    rcl dx,1
    shl ax,1
    rcl dx,1
    mov bx,dx
    mov dx,[bp+6]
    if upper
        map_window 2,2,failed,0
        mov dx,frame_segment
        add dx,800h
    else
        map_window 4,0,failed,0
        sub bx,4
        add bx,cx
        mov _ems_first_page,bx
        mov dx,frame_segment
    endif
    mov ax,[bp+8]
    and ax,PAGE_MASK
    jump_forward done
failed:
    xor ax,ax
    xor dx,dx
done:
    pop bp
    retf
endm

_map_ems_offset proc far
    map_offset 0
_map_ems_offset endp

_map_ems_upper proc far
    map_offset 1
_map_ems_upper endp

; 04A5. Keep one default mapping for callers that temporarily switch
; banks. Releasing it leaves the stored handle unchanged in the original.
_prepare_ems proc far
    push bp
    mov bp,sp
    mov ax,_default_ems
    or ax,ax
    jnz prepared
    mov ax,[bp+6]
    push ax
    push cs
    call near ptr _create_ems
    add sp,2
    mov _default_ems,ax
    push ax
    push cs
    call near ptr _map_ems
    add sp,2
prepared:
    pop bp
    ret
_prepare_ems endp

_release_default_ems proc far
    push bp
    mov bp,sp
    mov ax,_default_ems
    or ax,ax
    jz released
    push ax
    push cs
    call near ptr _release_memory
    add sp,2
released:
    pop bp
    ret
_release_default_ems endp

_restore_ems proc far
    push bp
    mov bp,sp
    mov ax,_default_ems
    push ax
    push cs
    call near ptr _map_ems
    add sp,2
    pop bp
    ret
_restore_ems endp

; The heap routines begin at the next paragraph, 3087:04F0.
db 5 dup (0)
EMS_TEXT ends
end
