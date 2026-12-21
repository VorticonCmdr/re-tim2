; 0ADD:3EC0. INT 08h chaining, PIT rate and callback slots.
.286
include video.inc

_DATA segment word public 'DATA'
DGROUP group _DATA
_DATA ends

extrn check_video_rom:far

VIDEO_TEXT segment byte public 'CODE'
assume cs:VIDEO_TEXT

public _install_tick
public _remove_tick
public _start_timer
public _stop_timer

; 3EC0. Scan the callback mask for a free slot.
_install_tick:
    push bp
    mov bp, sp
    sub ax, ax
    cmp byte ptr ds:[v_timer_ready], al
    je loc_3f08
    mov ax, word ptr ds:[v_tick_mask]
    inc ax
    je loc_3f08
    dec ax
    sub bx, bx
    mov cx, 1
loc_3ed7:
    shr ax, 1
    jae loc_3ee2
    shl cx, 1
    add bl, 4
    jmp short loc_3ed7
loc_3ee2:
    mov ax, word ptr [bp+0ah]
    mov word ptr [bx+v_ds_51ff], ax
    mov word ptr [bx+v_tick_counters], ax
    mov ax, word ptr [bp+6]
    mov word ptr [bx+v_tick_handlers], ax
    mov ax, word ptr [bp+8]
    mov word ptr [bx+v_tick_handlers+2], ax
    cli
    or word ptr ds:[v_tick_mask], cx
    sti
    mov ax, bx
    shr ax, 1
    shr ax, 1
    inc ax
loc_3f08:
    pop bp
    retf

; 3F0A
_remove_tick:
    push bp
    mov bp, sp
    sub ax, ax
    mov cx, word ptr [bp+6]
    dec cx
    test cl, 0f0h
    jne loc_3f27
    stc
    mov ax, 0fffeh
    rcl ax, cl
    cli
    and word ptr ds:[v_tick_mask], ax
    sti
    mov ax, 1
loc_3f27:
    pop bp
    retf
old_timer dd 0

; 3F2D. Save INT 08h and program PIT channel zero for the new tick rate.
_start_timer:
    push bp
    mov bp, sp
    sub ax, ax
    cmp byte ptr ds:[v_timer_ready], al
    jne loc_3f98
    mov word ptr ds:[v_tick_mask], ax
    call check_video_rom
    mov ax, 3508h
    int 21h
    mov word ptr cs:[old_timer], bx
    mov word ptr cs:[old_timer+2], es
    sub ax, ax
    mov dx, ax
    mov bx, word ptr [bp+6]
    cmp bx, 0ffh
    jg loc_3f98
    or bx, bx
    je loc_3f98
    dec ax
    mov word ptr ds:[v_tick_rate], bx
    mov word ptr ds:[v_tick_phase], bx
    div bx
    mov bx, ax
    mov word ptr ds:[v_pit_reload], ax
    cli
    mov al, 36h
    out 43h, al
    mov al, bl
    out 40h, al
    mov al, bh
    out 40h, al
    in al, 21h
    and al, 0fch
    out 21h, al
    push ds
    mov ax, cs
    mov ds, ax
    mov dx, offset timer_irq
    mov ax, 2508h
    int 21h
    pop ds
    sti
    mov ax, 1
    mov byte ptr ds:[v_timer_ready], al
loc_3f98:
    pop bp
    retf

; 3F9A
_stop_timer:
    mov ax, 0
    cmp byte ptr ds:[v_timer_ready], al
    je loc_3fd2
    sub bx, bx
    cli
    mov al, 36h
    out 43h, al
    mov al, bl
    out 40h, al
    mov al, bh
    out 40h, al
    in al, 21h
    and al, 0fch
    out 21h, al
    push ds
    mov dx, word ptr cs:[old_timer]
    mov ds, word ptr cs:[old_timer+2]
    mov ax, 2508h
    int 21h
    pop ds
    mov ax, 1
    mov byte ptr ds:[v_timer_ready], 0
    sti
loc_3fd2:
    retf

; 3FD3. Service registered callbacks and chain the previous timer handler.
timer_irq:
    push ax
    push bx
    push cx
    push dx
    push bp
    push ds
    push es
    push si
    push di
    mov ax, DGROUP
    mov ds, ax
    cld
    mov ax, word ptr ds:[v_cursor_ticks]
    dec ax
    cwd
    xor ax, dx
    mov word ptr ds:[v_cursor_ticks], ax
    sub si, si
    mov di, word ptr ds:[v_tick_mask]
    mov bp, v_tick_counters
loc_3ff5:
    shr di, 1
    ja loc_400c
    jae loc_407a
    mov ax, word ptr ds:[bp+si]
    dec ax
    jne loc_4009
    call dword ptr [si+v_tick_handlers]
    mov ax, word ptr [si+v_ds_51ff]
loc_4009:
    mov word ptr ds:[bp+si], ax
loc_400c:
    add si, 4
    shr di, 1
    ja loc_4026
    jae loc_407a
    mov ax, word ptr ds:[bp+si]
    dec ax
    jne loc_4023
    call dword ptr [si+v_tick_handlers]
    mov ax, word ptr [si+v_ds_51ff]
loc_4023:
    mov word ptr ds:[bp+si], ax
loc_4026:
    add si, 4
    shr di, 1
    ja loc_4040
    jae loc_407a
    mov ax, word ptr ds:[bp+si]
    dec ax
    jne loc_403d
    call dword ptr [si+v_tick_handlers]
    mov ax, word ptr [si+v_ds_51ff]
loc_403d:
    mov word ptr ds:[bp+si], ax
loc_4040:
    add si, 4
    shr di, 1
    ja loc_405a
    jae loc_407a
    mov ax, word ptr ds:[bp+si]
    dec ax
    jne loc_4057
    call dword ptr [si+v_tick_handlers]
    mov ax, word ptr [si+v_ds_51ff]
loc_4057:
    mov word ptr ds:[bp+si], ax
loc_405a:
    add si, 4
    shr di, 1
    ja loc_4074
    jae loc_407a
    mov ax, word ptr ds:[bp+si]
    dec ax
    jne loc_4071
    call dword ptr [si+v_tick_handlers]
    mov ax, word ptr [si+v_ds_51ff]
loc_4071:
    mov word ptr ds:[bp+si], ax
loc_4074:
    add si, 4
    jmp near ptr loc_3ff5
loc_407a:
    mov ax, word ptr ds:[v_tick_phase]
    dec ax
    je loc_4091
    mov word ptr ds:[v_tick_phase], ax
    pop di
    pop si
    pop es
    pop ds
    pop bp
    pop dx
    pop cx
    pop bx
    mov al, 20h
    out 20h, al
    pop ax
    iret
loc_4091:
    mov ax, word ptr ds:[v_tick_rate]
    mov word ptr ds:[v_tick_phase], ax
    pop di
    pop si
    pop es
    pop ds
    pop bp
    pop dx
    pop cx
    pop bx
    pop ax
    jmp dword ptr cs:[old_timer]

VIDEO_TEXT ends
end
