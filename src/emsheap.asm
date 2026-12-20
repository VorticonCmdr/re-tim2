; 3087:04F0. A heap occupies up to four 16K pages. All links are offsets
; in ES. The first word starts as a page count and becomes the heap limit.
_DATA segment word public 'DATA'
extrn _ems_available:byte, _ems_page:dword
_DATA ends
DGROUP group _DATA

EMS_TEXT segment byte public 'CODE'
assume cs:EMS_TEXT, ds:DGROUP
public _heap_set_break, _heap_grow, _heap_free, _heap_trim, _heap_merge
public _heap_unlink, _heap_insert, _heap_alloc, _heap_first, _heap_append, _heap_split

heap_limit equ word ptr es:[0]
heap_break equ word ptr es:[2]
first_block equ word ptr es:[4]
last_block equ word ptr es:[6]
free_list equ word ptr es:[8]

; An occupied block stores its even size plus one, then the previous
; physical block. A free block uses the next four bytes for ring links.
prev_block equ 2
prev_free equ 4
next_free equ 6
header_size equ 4
min_block equ 8

_heap_set_break proc near
    push bp
    mov bp,sp
    mov ax,[bp+4]
    cmp ax,heap_limit
    jae invalid_break
    mov heap_break,ax
    xor ax,ax
    pop bp
    ret
invalid_break:
    mov ax,0ffffh
    pop bp
    ret
_heap_set_break endp

; Return the old break, or FFFF on overflow or exhaustion.
_heap_grow proc near
    push bp
    mov bp,sp
    mov ax,[bp+4]
    xor dx,dx
    add ax,heap_break
    adc dx,0
    or dx,dx
    jnz grow_failed
    cmp ax,heap_limit
    jae grow_failed
    xchg heap_break,ax
    pop bp
    ret
grow_failed:
    pop bp
    mov ax,0ffffh
    ret
_heap_grow endp

; 0531. Last blocks can be returned directly to the unused tail.
_heap_free proc far
    push si
    push di
    mov si,sp
    mov ax,[si+10]
    mov es,ax
    mov bx,[si+8]
    sub bx,header_size
    jc free_done
    cmp bx,last_block
    je free_tail
    call _heap_merge
    jmp short free_done
free_tail:
    call _heap_trim
free_done:
    pop di
    pop si
    ret
_heap_free endp

_heap_trim proc near
    cmp first_block,bx
    je empty_heap
    mov si,es:[bx+prev_block]
    test byte ptr es:[si],1
    jz trim_previous
    mov last_block,si
    jmp short set_tail
trim_previous:
    cmp si,first_block
    je trim_both
    mov bx,si
    call _heap_unlink
    mov ax,es:[bx+prev_block]
    mov last_block,ax
    jmp short set_tail
trim_both:
    mov bx,si
empty_heap:
    xor ax,ax
    mov first_block,ax
    mov last_block,ax
    mov free_list,ax
set_tail:
    push bx
    call _heap_set_break
    pop bx
    ret
_heap_trim endp

; Merge with a free predecessor or insert this block in the ring.
; If the successor is also free, fall through to unlink it.
_heap_merge proc near
    dec word ptr es:[bx]
    cmp bx,first_block
    je insert_free
    mov si,es:[bx+prev_block]
    mov ax,es:[si]
    test al,1
    jnz insert_free
    add ax,es:[bx]
    mov es:[si],ax
    mov di,es:[bx]
    add di,bx
    mov es:[di+prev_block],si
    mov bx,si
    jmp short check_next
insert_free:
    call _heap_insert
check_next:
    mov di,es:[bx]
    add di,bx
    mov ax,es:[di]
    test al,1
    jz merge_next
    ret
merge_next:
    add es:[bx],ax
    mov si,di
    add si,ax
    mov es:[si+prev_block],bx
    mov bx,di
_heap_merge endp

_heap_unlink proc near
    mov di,es:[bx+next_free]
    cmp bx,di
    je last_free
    mov free_list,di
    mov si,es:[bx+prev_free]
    mov es:[di+prev_free],si
    mov es:[si+next_free],di
    ret
last_free:
    mov free_list,0
    ret
_heap_unlink endp

_heap_insert proc near
    mov si,free_list
    or si,si
    jz new_ring
    mov di,es:[si+next_free]
    mov es:[si+next_free],bx
    mov es:[di+prev_free],bx
    mov es:[bx+next_free],di
    mov es:[bx+prev_free],si
    ret
new_ring:
    mov free_list,bx
    mov es:[bx+prev_free],bx
    mov es:[bx+next_free],bx
    ret
_heap_insert endp

; 062B. Initialize on first use. Round the request and its header to
; an even size with enough room for both links after the block is freed.
_heap_alloc proc far
    push si
    push di
    cmp _ems_available,0
    jz no_block
    mov ax,word ptr _ems_page+2
    or ax,ax
    jz no_block
    mov es,ax
    cmp heap_limit,4
    ja heap_ready
    mov ax,heap_limit
    mov cl,14
    shl ax,cl
    sub ax,16
    mov heap_limit,ax
    mov heap_break,16
    mov first_block,0
    mov last_block,0
    mov free_list,0
heap_ready:
    mov si,sp
    mov ax,[si+8]
    or ax,ax
    jz no_block
    add ax,header_size+1
    jc no_block
    and ax,0fffeh
    cmp ax,min_block
    jae use_size
    mov ax,min_block
use_size:
    cmp first_block,0
    je allocate_first
    mov bx,free_list
    or bx,bx
    jz append_block
    mov dx,bx
search_free:
    cmp es:[bx],ax
    jae found_block
    mov bx,es:[bx+next_free]
    cmp bx,dx
    jne search_free
append_block:
    call _heap_append
    jmp short alloc_done
no_block:
    xor ax,ax
    mov es,ax
    jmp short alloc_done
split_block:
    call _heap_split
    jmp short alloc_done
allocate_first:
    call _heap_first
    jmp short alloc_done
found_block:
    mov si,ax
    add si,min_block
    cmp es:[bx],si
    jae split_block
    call _heap_unlink
    inc word ptr es:[bx]
    mov ax,bx
    add ax,header_size
alloc_done:
    mov dx,es
    pop di
    pop si
    ret
_heap_alloc endp

; Align the initial break, then record both ends of the physical chain.
_heap_first proc near
    push ax
    xor ax,ax
    push ax
    call _heap_grow
    pop bx
    and ax,1
    jz aligned
    push ax
    call _heap_grow
    pop bx
aligned:
    pop ax
    push ax
    push ax
    call _heap_grow
    pop bx
    cmp ax,0ffffh
    je first_failed
    mov bx,ax
    mov first_block,bx
    mov last_block,bx
    pop ax
    inc ax
    mov es:[bx],ax
    add bx,header_size
    mov ax,bx
    ret
first_failed:
    pop bx
    xor ax,ax
    mov es,ax
    ret
_heap_first endp

_heap_append proc near
    push ax
    push ax
    call _heap_grow
    pop bx
    cmp ax,0ffffh
    je append_failed
    mov bx,ax
    mov ax,last_block
    mov es:[bx+prev_block],ax
    mov last_block,bx
    pop ax
    inc ax
    mov es:[bx],ax
    add bx,header_size
    mov ax,bx
    ret
append_failed:
    pop ax
    xor ax,ax
    mov es,ax
    ret
_heap_append endp

; Carve from the high end so the free remainder keeps its ring links.
_heap_split proc near
    sub es:[bx],ax
    mov si,bx
    add si,es:[bx]
    mov di,si
    add di,ax
    inc ax
    mov es:[si],ax
    mov es:[si+prev_block],bx
    mov es:[di+prev_block],si
    add si,header_size
    mov ax,si
    ret
_heap_split endp
EMS_TEXT ends
end
