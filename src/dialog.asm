; Overlay 50. Dialog resources, text, controls and modal event loops.
.286

; TLINK relaxes these far calls to NOP / PUSH CS / CALL NEAR.
link_call macro target
    db 09ah
    dd target
endm

extrn _adjust_widgets:far
extrn _caret_bounds:far
extrn _cursor_mode:far
extrn _dispatch_events:far
extrn _draw_backdrop:far
extrn _draw_caret:far
extrn _draw_edit:far
extrn _draw_field:far
extrn _draw_panel:far
extrn _draw_text_box:far
extrn _draw_widget_frame:far
extrn _enable_widget:far
extrn _evict_bitmap:far
extrn _far_copy:far
extrn _far_find:far
extrn _far_length:far
extrn _far_number:far
extrn _fill_box:far
extrn _find_group:far
extrn _find_widget:far
extrn _finish_frame:far
extrn _font_height:far
extrn _free_font:far
extrn _get_string:far
extrn _in_tab_order:far
extrn _init_button:far
extrn _init_edit:far
extrn _layout_text:far
extrn _load_bitmap:far
extrn _load_font:far
extrn _load_interface:far
extrn _mark_screen:far
extrn _move_interface:far
extrn _multiply_long:far
extrn _near_string:far
extrn _release_tooltips:far
extrn _load_tooltips:far
extrn _bin_event:far
extrn _panel_event:far
extrn _suggest_filename:far
extrn _show_tour:far
extrn _play_sound:far
extrn _poll_input:far
extrn _present_frame:far
extrn _redraw_rect:far
extrn _refresh_mouse:far
extrn _release_strings:far
extrn _reset_clip:far
extrn _select_font:far
extrn _set_delay:far
extrn _set_widget_frame:far
extrn _shift_left_long:far
extrn _sprintf:far
extrn _string_table:far
extrn _text_height:far
extrn _text_width:far
extrn _unload_interface:far
extrn _unsigned_divide_long:far
extrn _wait_release:far
extrn _widget_bounds:far
extrn _widget_order:far
extrn f_lxursh@:far
extrn _edit_state:byte
extrn _control_box:byte

; Widget header and first animation field (field.h, iface.h).
W_PREV_HI                equ 2
W_NEXT                   equ 4
W_NEXT_HI                equ 6
W_SIBLING                equ 8
W_SIBLING_HI             equ 0ah
W_ID                     equ 0ch
W_TYPE                   equ 0eh
W_GROUP                  equ 10h
W_X                      equ 14h
W_Y                      equ 16h
W_WIDTH                  equ 18h
W_HEIGHT                 equ 1ah
W_DRAW                   equ 1ch
W_DRAW_HI                equ 1eh
W_FLAGS                  equ 24h
W_FLAGS_HI               equ 25h
W_DIRTY                  equ 26h
W_ANIMATION              equ 28h

; EditState at 44D4:0000
EDIT_POS                 equ 6
EDIT_POS_HI              equ 8
EDIT_FOCUS               equ 0eh
EDIT_TEXT                equ 10h
EDIT_CARET               equ 12h

; Offsets relative to the editor's embedded TextBox (text.h).
TEXT_X                   equ 4
TEXT_Y                   equ 6
TEXT_WIDTH               equ 8
TEXT_HEIGHT              equ 0ah
TEXT_SKIP                equ 16h

; TextBox at 422B:0180
BOX_STYLE                equ 180h
BOX_FONT                 equ 182h
BOX_X                    equ 184h
BOX_Y                    equ 186h
BOX_WIDTH                equ 188h
BOX_HEIGHT               equ 18ah
BOX_FLAGS                equ 18ch
BOX_COLOR                equ 18eh
BOX_TEXT                 equ 190h
BOX_TEXT_HI              equ 192h
BOX_LIMIT                equ 194h
BOX_SKIP                 equ 196h

; DS offsets
_idle_ticks              equ 49ah
_mode                    equ 4b4h
_backdrop_active         equ 4b8h
_level_number            equ 30d4h
dialog_delay             equ 31e6h
font_names               equ 31e8h
caret_visible            equ 31eeh
dialog_adjustments       equ 31f0h
dialog_order             equ 320ch
corners_file             equ 3229h
interface_file           equ 3235h
format_a                 equ 3242h
format_b                 equ 3245h
generic_file             equ 3248h
_port_enabled            equ 4553h
_port_left               equ 4554h
_port_right              equ 4556h
_port_top                equ 4558h
_port_bottom             equ 455ah
_fill_style              equ 455ch
_fill_color              equ 455dh
_pen_color               equ 455eh
_game_page               equ 4562h
_page_base               equ 4564h
_screen_width            equ 4c3ah
_screen_height           equ 4c3ch
idle_exit                equ 67e9h
_system_font             equ 682bh
_level_goal              equ 68afh
_player                  equ 6c45h
_name_a                  equ 6c4bh
_name_b                  equ 6c56h
_widget_group            equ 7008h
_level_dirty             equ 700ah
_edit_damage             equ 700ch
_result_message          equ 7036h
control_buffer           equ 70cch
blink_ticks              equ 7356h
caret_pos                equ 7358h
caret_pos_hi             equ 735ah
dialog_fonts             equ 7360h
corners_bitmap           equ 736ah
message_text             equ 736ch
message_text_hi          equ 736eh
scroll_widget            equ 7370h
scroll_lines             equ 7372h
visible_lines            equ 7374h
total_lines              equ 7376h
dialog_result            equ 7378h
dialog_first             equ 737ah
dialog_second            equ 737ch
dialog_refs              equ 737eh
info_title               equ 7522h
description_index        equ 7540h
empty_text               equ 7cfah
_capture                 equ 801ah
_capture_hi              equ 801ch
_buttons                 equ 8058h
_other_buttons           equ 805ah

DIALOG_TEXT segment byte public 'CODE'
assume cs:DIALOG_TEXT

; Entry order at 452A:0020.
public _load_control
public _nearest_root
public _dialog_event
public _set_default_widget
public _disable_group
public _enable_group
public _run_dialog
public _show_dialog
public _paint_underlay
public _paint_editor
public _paint_control
public _wait_dialog
public _control_text
public _notify_control
public _release_dialog_resources
public _load_dialog_resources
public _clear_widget_damage
public _close_dialog

; 0000. Acquire the shared fonts, corner tiles and interface strings.
_load_dialog_resources proc far
    push bp
    mov bp,sp
    push si
    call _load_tooltips
    inc word ptr ds:[dialog_refs]
    xor si,si
    jmp short L0035
L0011:
    mov bx,si
    add bx,bx
    cmp word ptr [bx+dialog_fonts],0
    jnz L0034
    mov bx,si
    add bx,bx
    push word ptr [bx+font_names]
    call _load_font
    add sp,2
    mov bx,si
    add bx,bx
    mov [bx+dialog_fonts],ax
L0034:
    inc si
L0035:
    mov bx,si
    add bx,bx
    cmp word ptr [bx+font_names],0
    jnz L0011
    cmp word ptr ds:[corners_bitmap],0
    jnz L0057
    push 3
    push corners_file
    call _load_bitmap
    add sp,4
    mov ds:[corners_bitmap],ax
L0057:
    push 0
    push interface_file
    push 7d0h
    call _string_table
    add sp,6
    cmp word ptr ds:[corners_bitmap],0
    jz L0073
    mov ax,1
    jmp short L0075
L0073:
    xor ax,ax
L0075:
    pop si
    pop bp
    ret
_load_dialog_resources endp

; 0078. Free cached resources on the last release.
_release_dialog_resources proc far
    push bp
    mov bp,sp
    push si
    call _release_tooltips
    cmp word ptr ds:[dialog_refs],0
    jz L00d1
    dec word ptr ds:[dialog_refs]
    jnz L00d1
    xor si,si
    jmp short L00b8
L0092:
    mov bx,si
    add bx,bx
    cmp word ptr [bx+dialog_fonts],0
    jz L00b7
    mov bx,si
    add bx,bx
    push word ptr [bx+dialog_fonts]
    call _free_font
    add sp,2
    mov bx,si
    add bx,bx
    mov word ptr [bx+dialog_fonts],0
L00b7:
    inc si
L00b8:
    cmp si,5
    jl L0092
    push word ptr ds:[corners_bitmap]
    call _evict_bitmap
    push 7d0h
    call _release_strings
    add sp,4
L00d1:
    pop si
    pop bp
    ret
_release_dialog_resources endp

; 00D4. Route notifications by the hundreds group of the widget ID.
_notify_control proc far
    push bp
    mov bp,sp
    push si
    mov si,[bp+6]
    mov ax,si
    mov bx,64h
    xor dx,dx
    div bx
    cmp ax,64h
    jz L0100
    cmp ax,6eh
    jz L010b
    cmp ax,28bh
    jnz L0114
    call _show_tour
    mov word ptr ds:[_mode],7
    jmp short L0114
L0100:
    push si
    call _panel_event
    add sp,2
    jmp short L0114
L010b:
    push si
    call _bin_event
    add sp,2
L0114:
    pop si
    pop bp
    ret
_notify_control endp

; 0117. Load an optional interface and wait for a choice, click or timeout.
_wait_dialog proc far
    push bp
    mov bp,sp
    sub sp,6
    push si
    push di
    mov di,[bp+8]
    mov si,[bp+0ch]
    cmp word ptr [bp+6],0
    jz L0141
    push 0
    push word ptr [bp+6]
    call _load_interface
    add sp,4
    or ax,ax
    jnz L0141
    xor ax,ax
    jmp near ptr L0296
L0141:
    mov ds:[dialog_first],di
    mov ax,[bp+0ah]
    mov ds:[dialog_second],ax
    mov word ptr ds:[dialog_result],0
    push 0
    push word ptr ds:[_level_number]
    push 0
    call _find_widget
    add sp,2
    push dx
    push ax
    call _find_group
    add sp,8
    mov [bp-2],dx
    mov [bp-4],ax
    mov bx,3
    mov ax,si
    xor dx,dx
    div bx
    mov si,ax
    mov ax,[bp-4]
    or ax,[bp-2]
    jz L018c
    cmp word ptr ds:[_level_number],13ech
    jnz L0199
L018c:
    push 0
    call _draw_field
    add sp,2
    jmp near ptr check_choice
L0199:
    les bx,dword ptr [bp-4]
    push word ptr es:[bx+W_ID]
    call _draw_field
    add sp,2
    jmp near ptr check_choice
poll_choice:
    call _poll_input
    ; Dispatch can switch overlays. Pass the third resident entry,
    ; since OFFSET _dialog_event points into the swappable code.
    push seg _dialog_event
    db 68h                  ; PUSH imm16, even for this small offset
    dw 20h + 2 * 5
    push word ptr ds:[_level_number]
    call _dispatch_events
    add sp,6
    call _present_frame
    cmp word ptr ds:[_mode],2
    jnz L01fc
    push 0
    push -4
    call _cursor_mode
    add sp,4
    or ax,ax
    jnz L01fc
    cmp word ptr ds:[_player],0
    jz L01ea
    mov ax,23h
    jmp short L01ed
L01ea:
    mov ax,22h
L01ed:
    mov [bp-6],ax
    push 0fde8h
    push ax
    call _cursor_mode
    add sp,4
L01fc:
    cmp word ptr ds:[dialog_result],0
    jz L020a
    call _refresh_mouse
    jmp short L0214
L020a:
    push 1
    call _finish_frame
    add sp,2
L0214:
    push 3
    call _set_delay
    add sp,2
    or di,di
    jnz L0236
    cmp word ptr [bp+0ah],0
    jnz L0236
    cmp word ptr ds:[_buttons],0
    jnz finish_choice
    cmp word ptr ds:[_other_buttons],0
    jnz finish_choice
L0236:
    or si,si
    jz check_choice
    dec si
    mov ax,si
    or ax,ax
    jnz check_choice
    mov word ptr ds:[dialog_result],0ffffh
check_choice:
    cmp word ptr ds:[dialog_result],0
    jnz finish_choice
    jmp near ptr poll_choice
finish_choice:
    mov ax,[bp-4]
    or ax,[bp-2]
    jz L0261
    cmp word ptr ds:[_level_number],13ech
    jnz L026b
L0261:
    push 1
    call _mark_screen
    add sp,2
L026b:
    cmp word ptr [bp+6],0
    jz L027f
    push word ptr ds:[_level_number]
    push 0
    call _unload_interface
    add sp,4
L027f:
    call _wait_release
    or di,di
    jnz L028e
    cmp word ptr [bp+0ah],0
    jz L0293
L028e:
    mov ax,ds:[dialog_result]
    jmp short L0296
L0293:
    mov ax,1
L0296:
    pop di
    pop si
    leave
    ret
_wait_dialog endp

; 029A. Latch a matching button. Cancel prefers the second choice if present.
_dialog_event proc far
    push bp
    mov bp,sp
    mov dx,[bp+6]
    cmp dx,ds:[dialog_first]
    jz record_choice
    cmp dx,ds:[dialog_second]
    jnz L02b0
record_choice:
    mov ds:[dialog_result],dx
L02b0:
    cmp dx,0fe64h
    jnz L02c8
    cmp word ptr ds:[dialog_second],0
    jz L02c2
    mov ax,ds:[dialog_second]
    jmp short L02c5
L02c2:
    mov ax,ds:[dialog_first]
L02c5:
    mov ds:[dialog_result],ax
L02c8:
    pop bp
    ret
_dialog_event endp

; 02CA. Resolve a label, substitute dynamic text and parse formatting codes.
_control_text proc far
    push bp
    mov bp,sp
    sub sp,4
    push si
    push di
    mov si,[bp+0ch]
    mov di,[bp+0eh]
    mov [bp-2],ds
    mov word ptr [bp-4],control_buffer
    cmp word ptr [bp+0ah],0
    jz L030c
    cmp word ptr [bp+6],3e8h
    jna L030c
    mov ax,[bp+6]
    mov bx,3e8h
    xor dx,dx
    div bx
    mov bx,0ah
    xor dx,dx
    div bx
    dec dx
    add dx,dx
    mov bx,dx
    mov ax,[bx+dialog_fonts]
    mov bx,[bp+0ah]
    mov [bx],ax
L030c:
    cmp word ptr [bp+8],0
    jz L0328
    cmp word ptr [bp+6],2710h
    jna L0328
    mov ax,[bp+6]
    mov bx,2710h
    xor dx,dx
    div bx
    mov bx,[bp+8]
    mov [bx],ax
L0328:
    mov ax,[bp+6]
    mov bx,3e8h
    xor dx,dx
    div bx
    cmp dx,75h
    jnz L033a
    jmp near ptr L03e6
L033a:
    ja L0366
    cmp dx,64h
    jnz L0344
    jmp near ptr L03da
L0344:
    ja L0353
    cmp dx,62h
    jz label_player_a
    cmp dx,63h
    jz label_player_b
    jmp near ptr L04a6
L0353:
    cmp dx,65h
    jnz L035b
    jmp near ptr L03e0
L035b:
    cmp dx,74h
    jnz L0363
    jmp near ptr L03e6
L0363:
    jmp near ptr L04a6
L0366:
    cmp dx,0a1h
    jnz L036f
    jmp near ptr label_description
L036f:
    ja L037f
    cmp dx,78h
    jz L03e6
    cmp dx,9ah
    jz L03f8
    jmp near ptr L04a6
L037f:
    cmp dx,0a2h
    jnz L0388
    jmp near ptr L0471
L0388:
    cmp dx,0c1h
    jnz L0391
    jmp near ptr L047b
L0391:
    jmp near ptr L04a6
label_player_a:
    or di,di
    jz L03a7
    cmp word ptr ds:[_player],0
    jz L03a3
    mov al,7
    jmp short L03a5
L03a3:
    mov al,0fh
L03a5:
    mov [di],al
L03a7:
    mov bx,[bp+8]
    mov word ptr [bx],1
    push _name_a
    push format_a
    jmp near ptr L0499
label_player_b:
    or di,di
    jz L03ca
    cmp word ptr ds:[_player],0
    jz L03c6
    mov al,0fh
    jmp short L03c8
L03c6:
    mov al,7
L03c8:
    mov [di],al
L03ca:
    mov bx,[bp+8]
    mov word ptr [bx],1
    push _name_b
    push format_b
    jmp near ptr L0499
L03da:
    push 837h
    jmp near ptr L04b5
L03e0:
    push 838h
    jmp near ptr L04b5
L03e6:
    cmp word ptr ds:[_player],0
    jz L03f2
    mov ax,_name_b
    jmp short L03f5
L03f2:
    mov ax,_name_a
L03f5:
    jmp near ptr L0480
L03f8:
    mov [bp-2],ds
    mov word ptr [bp-4],_result_message
    jmp near ptr L04cb
label_description:
    mov ax,ds:[description_index]
    add ax,1b59h
    push ax
    call _get_string
    add sp,2
    mov [bp-2],dx
    mov [bp-4],ax
    or ax,[bp-2]
    jz L043f
    push 9
    push 9
    push dx
    push word ptr [bp-4]
    call _far_find
    add sp,6
    inc ax
    push dx
    push ax
    call _far_find
    add sp,6
    inc ax
    mov [bp-2],dx
    mov [bp-4],ax
L043f:
    push word ptr [bp-2]
    push word ptr [bp-4]
    push ds
    push control_buffer
    call _far_copy
    add sp,8
    or di,di
    jz L0458
    mov byte ptr [di],0fh
L0458:
    or si,si
    jz L0460
    mov word ptr [si],400h
L0460:
    cmp word ptr ds:[scroll_lines],0
    jz L04cb
    or si,si
    jz L04cb
    or word ptr [si],200h
    jmp short L04cb
L0471:
    mov [bp-2],ds
    mov word ptr [bp-4],info_title
    jmp short L04cb
L047b:
    call _suggest_filename
L0480:
    push ax
    mov ax,[bp+6]
    mov bx,3e8h
    xor dx,dx
    div bx
    add dx,7d0h
    push dx
    call _near_string
    add sp,2
    push ax
L0499:
    push control_buffer
    call _sprintf
    add sp,6
    jmp short L04cb
L04a6:
    mov ax,[bp+6]
    mov bx,3e8h
    xor dx,dx
    div bx
    add dx,7d0h
    push dx
L04b5:
    call _get_string
    add sp,2
    push dx
    push ax
    push ds
    push control_buffer
    call _far_copy
    add sp,8
L04cb:
    mov ax,[bp-4]
    or ax,[bp-2]
    jz L04d6
    jmp near ptr L063a
L04d6:
    jmp near ptr L0646
L04d9:
    les bx,dword ptr [bp-4]
    mov al,es:[bx+1]
    mov ah,0
    cmp ax,63h
    jnz L04ea
    jmp near ptr L05a3
L04ea:
    jg L0511
    cmp ax,4ah
    jz L0529
    jg L0506
    cmp ax,43h
    jnz L04fb
    jmp near ptr L05a3
L04fb:
    cmp ax,46h
    jnz L0503
    jmp near ptr L0604
L0503:
    jmp near ptr L0637
L0506:
    cmp ax,53h
    jnz L050e
    jmp near ptr L05d1
L050e:
    jmp near ptr L0637
L0511:
    cmp ax,66h
    jnz L0519
    jmp near ptr L0604
L0519:
    cmp ax,6ah
    jz L0529
    cmp ax,73h
    jnz L0526
    jmp near ptr L05d1
L0526:
    jmp near ptr L0637
L0529:
    les bx,dword ptr [bp-4]
    mov al,es:[bx+2]
    mov ah,0
    cmp ax,63h
    jz L0567
    jg L0555
    cmp ax,52h
    jz L0585
    jg L054d
    cmp ax,43h
    jz L0567
    cmp ax,4ch
    jz L0576
    jmp near ptr L063a
L054d:
    cmp ax,58h
    jz L0594
    jmp near ptr L063a
L0555:
    cmp ax,6ch
    jz L0576
    cmp ax,72h
    jz L0585
    cmp ax,78h
    jz L0594
    jmp near ptr L063a
L0567:
    or si,si
    jz L056f
    mov word ptr [si],1000h
L056f:
    add word ptr [bp-4],3
    jmp near ptr L063a
L0576:
    or si,si
    jz L057e
    mov word ptr [si],500h
L057e:
    add word ptr [bp-4],3
    jmp near ptr L063a
L0585:
    or si,si
    jz L058d
    mov word ptr [si],800h
L058d:
    add word ptr [bp-4],3
    jmp near ptr L063a
L0594:
    or si,si
    jz L059c
    and word ptr [si],0feffh
L059c:
    add word ptr [bp-4],3
    jmp near ptr L063a
L05a3:
    add word ptr [bp-4],2
    or di,di
    jz L05c0
    push word ptr [bp-2]
    push word ptr [bp-4]
    call _far_number
    add sp,4
    mov [di],al
    jmp short L05c0
L05bd:
    inc word ptr [bp-4]
L05c0:
    les bx,dword ptr [bp-4]
    cmp byte ptr es:[bx],30h
    jc L063a
    cmp byte ptr es:[bx],39h
    jna L05bd
    jmp short L063a
L05d1:
    add word ptr [bp-4],2
    cmp word ptr [bp+8],0
    jz L05f3
    push word ptr [bp-2]
    push word ptr [bp-4]
    call _far_number
    add sp,4
    mov bx,[bp+8]
    mov [bx],ax
    jmp short L05f3
L05f0:
    inc word ptr [bp-4]
L05f3:
    les bx,dword ptr [bp-4]
    cmp byte ptr es:[bx],30h
    jc L063a
    cmp byte ptr es:[bx],39h
    jna L05f0
    jmp short L063a
L0604:
    add word ptr [bp-4],2
    cmp word ptr [bp+0ah],0
    jz L0626
    push word ptr [bp-2]
    push word ptr [bp-4]
    call _far_number
    add sp,4
    mov bx,[bp+0ah]
    mov [bx],ax
    jmp short L0626
L0623:
    inc word ptr [bp-4]
L0626:
    les bx,dword ptr [bp-4]
    cmp byte ptr es:[bx],30h
    jc L063a
    cmp byte ptr es:[bx],39h
    jna L0623
    jmp short L063a
L0637:
    inc word ptr [bp-4]
L063a:
    les bx,dword ptr [bp-4]
    cmp byte ptr es:[bx],7eh
    jnz L0646
    jmp near ptr L04d9
L0646:
    mov dx,[bp-2]
    mov ax,[bp-4]
    pop di
    pop si
    leave
    ret
_control_text endp

; 0650. Initialize a control by class. The animation follows the widget header.
_load_control proc far
    push bp
    mov bp,sp
    sub sp,0ah
    push si
    push di
    mov si,[bp+0ah]
    mov dx,[bp+8]
    mov ax,[bp+6]
    add ax,28h
    mov [bp-2],dx
    mov [bp-4],ax
    les bx,dword ptr [bp+6]
    mov bx,es:[bx+W_TYPE]
    dec bx
    cmp bx,4
    jna L067a
    jmp near ptr L0756
L067a:
    add bx,bx
    jmp word ptr cs:[bx+load_by_type]
L0681:
    push si
    push word ptr [bp+8]
    push word ptr [bp+6]
    call _init_button
    add sp,6
    les bx,dword ptr [bp-4]
    cmp word ptr es:[bx],0
    jz L069c
    jmp near ptr L0756
L069c:
    jmp short default_button_frames
L069e:
    push si
    push word ptr [bp+8]
    push word ptr [bp+6]
    call _init_button
    add sp,6
    les bx,dword ptr [bp-4]
    cmp word ptr es:[bx],0
    jz L06b9
    jmp near ptr L0756
L06b9:
    jmp short default_button_frames
L06bb:
    push si
    push word ptr [bp+8]
    push word ptr [bp+6]
    call _init_button
    add sp,6
    les bx,dword ptr [bp-4]
    cmp word ptr es:[bx],0
    jz default_button_frames
    jmp near ptr L0756
default_button_frames:
    les bx,dword ptr [bp-4]
    mov word ptr es:[bx+4],5
    jmp short L0756
load_editor:
    or si,si
    jz L06f4
    push si
    push word ptr [bp+8]
    push word ptr [bp+6]
    call _init_edit
    add sp,6
L06f4:
    mov di,ds:[dialog_fonts]
    mov dx,[bp+8]
    mov ax,[bp+6]
    add ax,28h
    mov [bp-6],dx
    mov [bp-8],ax
    les bx,dword ptr [bp-4]
    cmp word ptr es:[bx],0
    jnz L0738
    les bx,dword ptr [bp-8]
    mov ax,es:[bx+2]
    mov [bp-0ah],ax
    cmp word ptr [bp-0ah],3e8h
    jna L0738
    mov bx,3e8h
    xor dx,dx
    div bx
    mov bx,0ah
    xor dx,dx
    div bx
    dec dx
    add dx,dx
    mov bx,dx
    mov di,[bx+dialog_fonts]
L0738:
    les bx,dword ptr [bp-8]
    mov ax,di
    mov es:[bx+28h],ax
    mov es:[bx+0eh],ax
    jmp short L0756
L0747:
    les bx,dword ptr [bp-4]
    cmp word ptr es:[bx],0
    jnz L0756
    mov word ptr es:[bx+4],2
L0756:
    pop di
    pop si
    leave
    ret
_load_control endp
load_by_type label word
    dw offset L0681
    dw offset L069e
    dw offset L0747
    dw offset load_editor
    dw offset L06bb

; 0764. Draw the text box and update the blinking caret on both display pages.
_paint_editor proc far
    push bp
    mov bp,sp
    sub sp,2ah
    push si
    push di
    mov dx,[bp+8]
    mov ax,[bp+6]
    add ax,28h
    mov [bp-2],dx
    mov [bp-4],ax
    add ax,0ch
    mov [bp-6],dx
    mov [bp-8],ax
    les bx,dword ptr [bp-4]
    mov ax,es:[bx+2]
    mov bx,64h
    xor dx,dx
    div bx
    sub dx,2
    mov bx,dx
    cmp bx,0dh
    ja L07d4
    add bx,bx
    jmp word ptr cs:[bx+editor_styles]
L07a3:
    mov di,80h
    mov word ptr [bp-0ah],2
    jmp short L07dc
L07ad:
    xor di,di
    mov word ptr [bp-0ah],0fh
    jmp short L07dc
L07b6:
    mov di,0ffffh
    mov word ptr [bp-0ah],0fh
    jmp short L07dc
L07c0:
    mov di,70h
    mov word ptr [bp-0ah],0bh
    jmp short L07dc
L07ca:
    mov di,78h
    mov word ptr [bp-0ah],9
    jmp short L07dc
L07d4:
    mov di,20h
    mov word ptr [bp-0ah],5
L07dc:
    les bx,dword ptr [bp+6]
    test byte ptr es:[bx+W_FLAGS],8
    jz L0856
    mov ax,es:[bx+W_ID]
    cmp ax,715bh
    jz L0856
    ja L07fe
    cmp ax,5273h
    jz L0806
    cmp ax,5a43h
    jz L082e
    jmp near ptr L0b89
L07fe:
    cmp ax,7d07h
    jz L0856
    jmp near ptr L0b89
L0806:
    push 526ch
    call _find_widget
    add sp,2
    or ax,dx
    jz L0856
    push 526ch
    call _find_widget
    add sp,2
    mov bx,ax
    mov es,dx
    test byte ptr es:[bx+W_FLAGS],8
    jz L0856
    jmp near ptr L0b89
L082e:
    push 5a3ch
    call _find_widget
    add sp,2
    or ax,dx
    jz L0856
    push 5a3ch
    call _find_widget
    add sp,2
    mov bx,ax
    mov es,dx
    test byte ptr es:[bx+W_FLAGS],8
    jz L0856
    jmp near ptr L0b89
L0856:
    les bx,dword ptr [bp+6]
    cmp word ptr es:[bx+W_ANIMATION],0
    jz L086f
    push word ptr [bp+8]
    push bx
    call _draw_edit
    add sp,4
    jmp near ptr L0b89
L086f:
    xor ax,ax
    mov [bp-14h],ax
    mov [bp-12h],ax
    mov [bp-10h],ax
    mov [bp-0eh],ax
    les bx,dword ptr [bp+6]
    mov ax,es:[bx+W_ID]
    cmp ax,ds:[scroll_widget]
    jnz L088f
    mov ax,ds:[scroll_lines]
    jmp short L0891
L088f:
    xor ax,ax
L0891:
    les bx,dword ptr [bp-8]
    mov es:[bx+TEXT_SKIP],ax
    mov dx,ds:[_capture_hi]
    mov ax,ds:[_capture]
    cmp dx,[bp+8]
    jnz L08a9
    cmp ax,[bp+6]
    jz L08b4
L08a9:
    mov ax,1
    mov [bp-10h],ax
    mov [bp-0eh],ax
    jmp short L090d
L08b4:
    mov ax,seg _edit_state
    mov es,ax
    cmp word ptr es:[EDIT_FOCUS],0
    jz L08e3
    mov ax,1
    mov [bp-14h],ax
    mov [bp-10h],ax
    mov [bp-0eh],ax
    mov ax,seg _edit_state
    mov es,ax
    dec word ptr es:[EDIT_FOCUS]
    mov es,ax
    cmp word ptr es:[EDIT_TEXT],0
    jz L090d
    jmp short L08fc
L08e3:
    mov ax,seg _edit_state
    mov es,ax
    cmp word ptr es:[EDIT_TEXT],0
    jz L0908
    mov ax,1
    mov [bp-14h],ax
    mov [bp-10h],ax
    mov [bp-12h],ax
L08fc:
    mov ax,seg _edit_state
    mov es,ax
    dec word ptr es:[EDIT_TEXT]
    jmp short L090d
L0908:
    mov word ptr [bp-14h],1
L090d:
    cmp word ptr [bp-0eh],0
    jz L0964
    or di,di
    jz L0964
    cmp di,-1
    jz L0941
    push word ptr [bp-0ah]
    les bx,dword ptr [bp+6]
    push word ptr es:[bx+W_HEIGHT]
    push word ptr es:[bx+W_WIDTH]
    push word ptr es:[bx+W_Y]
    push word ptr es:[bx+W_X]
    push di
    push word ptr ds:[corners_bitmap]
    call _draw_panel
    add sp,0eh
    jmp short L09a5
L0941:
    mov al,[bp-0ah]
    mov ds:[_fill_color],al
    mov ds:[_pen_color],al
    mov byte ptr ds:[_fill_style],1
    les bx,dword ptr [bp+6]
    push word ptr es:[bx+W_HEIGHT]
    push word ptr es:[bx+W_WIDTH]
    push word ptr es:[bx+W_Y]
    push word ptr es:[bx+W_X]
    jmp short L099d
L0964:
    cmp word ptr [bp-12h],0
    jnz L0970
    cmp word ptr [bp-0eh],0
    jz L09a5
L0970:
    mov al,[bp-0ah]
    mov ds:[_fill_style],al
    mov ds:[_fill_color],al
    mov ds:[_pen_color],al
    les bx,dword ptr [bp-8]
    mov ax,es:[bx+TEXT_HEIGHT]
    add ax,2
    push ax
    mov ax,es:[bx+TEXT_WIDTH]
    add ax,3
    push ax
    mov ax,es:[bx+TEXT_Y]
    dec ax
    push ax
    mov ax,es:[bx+TEXT_X]
    add ax,0fffeh
    push ax
L099d:
    call _fill_box
    add sp,8
L09a5:
    cmp word ptr [bp-10h],0
    jz L0a17
    push word ptr [bp-6]
    push word ptr [bp-8]
    call _draw_text_box
    add sp,4
    les bx,dword ptr [bp+6]
    mov ax,es:[bx+W_ID]
    cmp ax,ds:[scroll_widget]
    jnz L0a17
    push 0
    push ss
    lea ax,[bp-2ah]
    push ax
    push word ptr [bp-6]
    push word ptr [bp-8]
    call _layout_text
    mov ax,[bp-22h]
    mov ds:[visible_lines],ax
    les bx,dword ptr [bp-8]
    mov ax,es:[bx+TEXT_HEIGHT]
    mov [bp-0ch],ax
    mov word ptr es:[bx+TEXT_HEIGHT],7fffh
    mov word ptr es:[bx+TEXT_SKIP],0
    push 1
    push ss
    lea ax,[bp-2ah]
    push ax
    push word ptr [bp-6]
    push bx
    call _layout_text
    add sp,14h
    les bx,dword ptr [bp-8]
    mov ax,[bp-0ch]
    mov es:[bx+TEXT_HEIGHT],ax
    mov ax,[bp-22h]
    mov ds:[total_lines],ax
L0a17:
    cmp word ptr [bp-14h],0
    jnz L0a20
    jmp near ptr L0b7f
L0a20:
    mov ax,ds:[_game_page]
    cmp ax,ds:[_page_base]
    jnl L0a2e
    mov ax,1
    jmp short L0a30
L0a2e:
    xor ax,ax
L0a30:
    shl ax,2
    mov bx,ax
    mov dx,[bx+caret_pos_hi]
    mov ax,[bx+caret_pos]
    mov [bp-16h],dx
    mov [bp-18h],ax
    mov ax,seg _edit_state
    mov es,ax
    mov dx,es:[EDIT_POS_HI]
    mov ax,es:[EDIT_POS]
    mov [bp-1ah],dx
    mov [bp-1ch],ax
    cmp word ptr [bp-10h],0
    jnz L0a75
    mov ax,[bp-18h]
    or ax,[bp-16h]
    jz L0a81
    mov dx,[bp-16h]
    mov ax,[bp-18h]
    cmp dx,[bp-1ah]
    jnz L0a75
    cmp ax,[bp-1ch]
    jz L0a81
L0a75:
    mov word ptr ds:[caret_visible],1
    mov word ptr ds:[blink_ticks],0
L0a81:
    mov ax,ds:[blink_ticks]
    dec word ptr ds:[blink_ticks]
    or ax,ax
    jnz L0a9d
    mov ax,ds:[caret_visible]
    neg ax
    sbb ax,ax
    inc ax
    mov ds:[caret_visible],ax
    mov word ptr ds:[blink_ticks],4
L0a9d:
    mov ax,[bp-18h]
    or ax,[bp-16h]
    jz L0b02
    cmp word ptr ds:[caret_visible],0
    jnz L0ab9
    mov ax,seg _edit_state
    mov es,ax
    cmp word ptr es:[EDIT_CARET],0
    jz L0b02
L0ab9:
    push 2
    push word ptr [bp-16h]
    push word ptr [bp-18h]
    push word ptr [bp-6]
    push word ptr [bp-8]
    call _draw_caret
    push ds
    push _edit_damage
    push word ptr [bp-16h]
    push word ptr [bp-18h]
    push word ptr [bp-6]
    push word ptr [bp-8]
    call _caret_bounds
    add sp,16h
    mov ax,seg _edit_state
    mov es,ax
    cmp word ptr es:[EDIT_CARET],0
    jz L0af8
    mov es,ax
    dec word ptr es:[EDIT_CARET]
L0af8:
    mov word ptr [bp-16h],0
    mov word ptr [bp-18h],0
L0b02:
    cmp word ptr ds:[caret_visible],0
    jnz L0b53
    push 0
    push word ptr [bp-1ah]
    push word ptr [bp-1ch]
    push word ptr [bp-6]
    push word ptr [bp-8]
    call _draw_caret
    add sp,0ah
    mov dx,[bp-16h]
    mov ax,[bp-18h]
    cmp dx,[bp-1ah]
    jnz L0b2f
    cmp ax,[bp-1ch]
    jz L0b53
L0b2f:
    push ds
    push _edit_damage+8
    push word ptr [bp-1ah]
    push word ptr [bp-1ch]
    push word ptr [bp-6]
    push word ptr [bp-8]
    call _caret_bounds
    add sp,0ch
    mov dx,[bp-1ah]
    mov ax,[bp-1ch]
    mov [bp-16h],dx
    mov [bp-18h],ax
L0b53:
    mov ax,ds:[_game_page]
    cmp ax,ds:[_page_base]
    jnl L0b61
    mov ax,1
    jmp short L0b63
L0b61:
    xor ax,ax
L0b63:
    shl ax,2
    mov dx,[bp-16h]
    mov bx,[bp-18h]
    mov si,ax
    mov [si+caret_pos_hi],dx
    mov [si+caret_pos],bx
    les bx,dword ptr [bp+6]
    mov word ptr es:[bx+W_DIRTY],1
L0b7f:
    push -1
    call _select_font
    add sp,2
L0b89:
    pop di
    pop si
    leave
    ret
_paint_editor endp
editor_styles label word
    dw offset L07a3
    dw offset L07ad
    dw offset L07ca
    dw offset L07b6
    dw offset L07d4
    dw offset L07d4
    dw offset L07d4
    dw offset L07d4
    dw offset L07d4
    dw offset L07d4
    dw offset L07d4
    dw offset L07d4
    dw offset L07c0
    dw offset L07ca

; 0BA9. Choose a frame or panel, lay out the label and invoke custom drawing.
_paint_control proc far
    push bp
    mov bp,sp
    sub sp,28h
    push si
    push di
    les bx,dword ptr [bp+6]
    test byte ptr es:[bx+W_FLAGS],8
    jz L0bbe
    jmp near ptr L0fc4
L0bbe:
    cmp word ptr ds:[_backdrop_active],0
    jz L0bdd
    les bx,dword ptr [bp+6]
    cmp word ptr es:[bx+W_GROUP],1388h
    jnc L0bdd
    mov ax,es:[bx+W_GROUP]
    cmp ax,ds:[_widget_group]
    jz L0bdd
    jmp near ptr L0fc4
L0bdd:
    les bx,dword ptr [bp+6]
    test byte ptr es:[bx+W_FLAGS_HI],80h
    jz L0bf3
    push word ptr [bp+8]
    push bx
    link_call _paint_underlay
    add sp,4
L0bf3:
    les bx,dword ptr [bp+6]
    cmp word ptr es:[bx+W_ANIMATION],0
    jz L0c0c
    push word ptr [bp+8]
    push bx
    call _draw_widget_frame
    add sp,4
    jmp near ptr L0fc4
L0c0c:
    mov dx,[bp+8]
    mov ax,[bp+6]
    add ax,28h
    mov [bp-6],dx
    mov [bp-8],ax
    les bx,dword ptr [bp-8]
    mov ax,es:[bx+6]
    mov [bp-0eh],ax
    mov di,es:[bx+2]
    mov si,0ffffh
    mov word ptr [bp-0ah],0
    mov word ptr [bp-0ch],0
    xor ax,ax
    mov [bp-12h],ax
    mov [bp-10h],ax
    mov word ptr [bp-14h],1000h
    mov ax,ds:[dialog_fonts]
    mov [bp-16h],ax
    mov byte ptr [bp-1ah],5
    mov word ptr [bp-18h],2
    les bx,dword ptr [bp+6]
    mov bx,es:[bx+W_TYPE]
    cmp bx,5
    jna L0c61
    jmp near ptr draw_control_panel
L0c61:
    add bx,bx
    jmp word ptr cs:[bx+paint_by_type]
L0c68:
    mov bx,di
    cmp bx,13h
    jna L0c72
    jmp near ptr L0d6d
L0c72:
    add bx,bx
    jmp word ptr cs:[bx+panel_styles]
L0c79:
    xor si,si
    mov byte ptr [bp-19h],0fh
    jmp near ptr draw_control_panel
L0c82:
    mov si,20h
    mov byte ptr [bp-19h],5
    jmp near ptr draw_control_panel
L0c8c:
    mov si,28h
    mov byte ptr [bp-19h],5
    jmp near ptr draw_control_panel
L0c96:
    mov si,30h
    mov byte ptr [bp-19h],0fh
    jmp near ptr draw_control_panel
L0ca0:
    mov si,8
    mov byte ptr [bp-19h],0fh
    jmp near ptr draw_control_panel
L0caa:
    mov si,38h
    mov byte ptr [bp-19h],7
    jmp near ptr draw_control_panel
L0cb4:
    mov si,40h
    mov byte ptr [bp-19h],5
    jmp near ptr draw_control_panel
L0cbe:
    mov si,48h
    mov byte ptr [bp-19h],5
    jmp near ptr draw_control_panel
L0cc8:
    mov si,50h
    mov byte ptr [bp-19h],0fh
    jmp near ptr draw_control_panel
L0cd2:
    mov si,58h
    mov byte ptr [bp-19h],0fh
    jmp near ptr draw_control_panel
L0cdc:
    mov si,10h
    mov byte ptr [bp-19h],0fh
    jmp near ptr draw_control_panel
L0ce6:
    mov si,60h
    mov byte ptr [bp-19h],0bh
    jmp near ptr draw_control_panel
L0cf0:
    mov si,68h
    mov byte ptr [bp-19h],0fh
    jmp near ptr draw_control_panel
L0cfa:
    mov si,70h
    mov byte ptr [bp-19h],0bh
    jmp near ptr draw_control_panel
L0d04:
    mov si,78h
    mov byte ptr [bp-19h],9
    jmp near ptr draw_control_panel
L0d0e:
    mov si,80h
    mov byte ptr [bp-19h],2
    jmp near ptr draw_control_panel
L0d18:
    push 1
    call _draw_backdrop
    add sp,2
    jmp near ptr draw_control_panel
L0d25:
    mov si,88h
    mov byte ptr [bp-19h],9
    jmp near ptr draw_control_panel
L0d2f:
    mov [bp-0ah],ds
    mov word ptr [bp-0ch],_level_goal
    les bx,dword ptr [bp-0ch]
    cmp byte ptr es:[bx],0
    jnz L0d5a
    mov dx,ds:[_capture_hi]
    mov ax,ds:[_capture]
    cmp dx,[bp+8]
    jnz L0d51
    cmp ax,[bp+6]
    jz L0d5a
L0d51:
    mov ax,ds:[empty_text]
    mov [bp-0ah],ds
    mov [bp-0ch],ax
L0d5a:
    mov ax,ds:[_system_font]
    mov [bp-16h],ax
    mov word ptr [bp-14h],400h
    mov word ptr [bp-18h],3
    jmp near ptr draw_control_panel
L0d6d:
    lea ax,[bp-1ah]
    push ax
    lea ax,[bp-14h]
    push ax
    lea ax,[bp-16h]
    push ax
    lea ax,[bp-18h]
    push ax
    push di
    push cs
    call near ptr _control_text
    add sp,0ah
    mov [bp-0ah],dx
    mov [bp-0ch],ax
    jmp short draw_control_panel
L0d8d:
    cmp word ptr [bp-0eh],0
    jz L0d98
    mov ax,18h
    jmp short L0d9b
L0d98:
    mov ax,10h
L0d9b:
    mov si,ax
    mov byte ptr [bp-19h],0fh
    cmp word ptr [bp-0eh],0
    jz L0dac
    mov ax,4
    jmp short L0daf
L0dac:
    mov ax,1
L0daf:
    mov [bp-12h],ax
    lea ax,[bp-1ah]
    push ax
    lea ax,[bp-14h]
    push ax
    lea ax,[bp-16h]
    push ax
    lea ax,[bp-18h]
    push ax
    push di
    push cs
    call near ptr _control_text
    add sp,0ah
    mov [bp-0ah],dx
    mov [bp-0ch],ax
    cmp word ptr [bp-0eh],0
    jz draw_control_panel
    test byte ptr ds:[_buttons],2
    jz draw_control_panel
    push 1
    push 1
    push 0
    cmp di,47eh
    jnz L0dee
    mov ax,0bb9h
    jmp short L0df1
L0dee:
    mov ax,0e1bh
L0df1:
    push ax
    call _play_sound
    add sp,8
draw_control_panel:
    or si,si
    jl draw_control_label
    mov al,[bp-19h]
    mov ah,0
    push ax
    les bx,dword ptr [bp+6]
    push word ptr es:[bx+W_HEIGHT]
    push word ptr es:[bx+W_WIDTH]
    push word ptr es:[bx+W_Y]
    push word ptr es:[bx+W_X]
    push si
    push word ptr ds:[corners_bitmap]
    call _draw_panel
    add sp,0eh
draw_control_label:
    mov ax,[bp-0ch]
    or ax,[bp-0ah]
    jnz L0e2f
    jmp near ptr L0f93
L0e2f:
    mov ax,di
    mov bx,3e8h
    cwd
    idiv bx
    cmp dx,66h
    jnz L0e60
    les bx,dword ptr [bp+6]
    cmp word ptr es:[bx+W_ID],2335h
    jnz L0e50
    cmp word ptr ds:[_player],0
    jz L0e57
    jmp short L0e5b
L0e50:
    cmp word ptr ds:[_player],0
    jz L0e5b
L0e57:
    mov al,0eh
    jmp short L0e5d
L0e5b:
    mov al,0fh
L0e5d:
    mov [bp-1ah],al
L0e60:
    mov ax,seg _control_box
    mov dx,[bp-0ah]
    mov bx,[bp-0ch]
    mov es,ax
    mov es:[BOX_TEXT_HI],dx
    mov es:[BOX_TEXT],bx
    push dx
    push bx
    call _far_length
    add sp,4
    inc ax
    mov dx,seg _control_box
    mov es,dx
    mov es:[BOX_LIMIT],ax
    les bx,dword ptr [bp+6]
    mov ax,es:[bx+W_X]
    add ax,[bp-10h]
    mov es,dx
    mov es:[BOX_X],ax
    mov es,[bp+8]
    mov ax,es:[bx+W_Y]
    add ax,[bp-12h]
    inc ax
    mov es,dx
    mov es:[BOX_Y],ax
    mov es,[bp+8]
    mov ax,es:[bx+W_WIDTH]
    mov es,dx
    mov es:[BOX_WIDTH],ax
    mov es,[bp+8]
    mov ax,es:[bx+W_HEIGHT]
    mov es,dx
    mov es:[BOX_HEIGHT],ax
    mov ax,seg _control_box
    mov dx,[bp-16h]
    mov es,ax
    mov es:[BOX_FONT],dx
    mov dx,[bp-18h]
    mov es,ax
    mov es:[BOX_STYLE],dx
    mov es,ax
    mov word ptr es:[BOX_FLAGS],302h
    mov dx,[bp-14h]
    mov es,ax
    xor es:[BOX_FLAGS],dx
    mov al,[bp-1ah]
    mov ah,0
    mov dx,seg _control_box
    mov es,dx
    mov es:[BOX_COLOR],ax
    mov es,[bp+8]
    mov ax,es:[bx+W_ID]
    cmp ax,ds:[scroll_widget]
    jnz L0f0e
    mov ax,ds:[scroll_lines]
    jmp short L0f10
L0f0e:
    xor ax,ax
L0f10:
    mov dx,seg _control_box
    mov es,dx
    mov es:[BOX_SKIP],ax
    push 1
    push ss
    lea ax,[bp-28h]
    push ax
    push dx
    push BOX_STYLE
    call _layout_text
    push seg _control_box
    push BOX_STYLE
    call _draw_text_box
    push -1
    call _select_font
    add sp,10h
    les bx,dword ptr [bp+6]
    mov ax,es:[bx+W_ID]
    cmp ax,ds:[scroll_widget]
    jnz L0f93
    push 0
    push ss
    lea ax,[bp-28h]
    push ax
    push seg _control_box
    push BOX_STYLE
    call _layout_text
    mov ax,[bp-20h]
    mov ds:[visible_lines],ax
    mov ax,seg _control_box
    mov es,ax
    mov word ptr es:[BOX_HEIGHT],7fffh
    mov es,ax
    mov word ptr es:[BOX_SKIP],0
    push 1
    push ss
    lea ax,[bp-28h]
    push ax
    push seg _control_box
    push BOX_STYLE
    call _layout_text
    add sp,14h
    mov ax,[bp-20h]
    mov ds:[total_lines],ax
L0f93:
    les bx,dword ptr [bp+6]
    cmp word ptr es:[bx+W_TYPE],0
    jnz L0fc4
    mov dx,[bp+8]
    mov ax,[bp+6]
    add ax,28h
    mov [bp-2],dx
    mov [bp-4],ax
    les bx,dword ptr [bp-4]
    mov ax,es:[bx+0ch]
    or ax,es:[bx+0eh]
    jz L0fc4
    push dx
    push word ptr [bp+6]
    call dword ptr es:[bx+0ch]
    add sp,4
L0fc4:
    pop di
    pop si
    leave
    ret
_paint_control endp
panel_styles label word
    dw offset L0c79
    dw offset L0c82
    dw offset L0c8c
    dw offset L0c96
    dw offset L0ca0
    dw offset L0d2f
    dw offset L0caa
    dw offset L0cb4
    dw offset L0cbe
    dw offset L0cc8
    dw offset L0cd2
    dw offset L0cdc
    dw offset L0ce6
    dw offset L0cf0
    dw offset L0cfa
    dw offset L0d04
    dw offset L0d0e
    dw offset draw_control_panel
    dw offset L0d18
    dw offset L0d25
paint_by_type label word
    dw offset L0c68
    dw offset L0d8d
    dw offset L0d8d
    dw offset L0d8d
    dw offset draw_control_panel
    dw offset L0d8d

; 0FFC. Clip to this control and redraw earlier members of the group beneath it.
_paint_underlay proc far
    push bp
    mov bp,sp
    sub sp,0ah
    push si
    push di
    mov al,ds:[_port_enabled]
    mov ah,0
    mov [bp-6],ax
    mov si,ds:[_port_left]
    mov di,ds:[_port_right]
    mov ax,ds:[_port_top]
    mov [bp-8],ax
    mov ax,ds:[_port_bottom]
    mov [bp-0ah],ax
    les bx,dword ptr [bp+6]
    mov ax,es:[bx+W_X]
    mov ds:[_port_left],ax
    add ax,es:[bx+W_WIDTH]
    dec ax
    mov ds:[_port_right],ax
    mov ax,es:[bx+W_Y]
    mov ds:[_port_top],ax
    add ax,es:[bx+W_HEIGHT]
    dec ax
    mov ds:[_port_bottom],ax
    mov byte ptr ds:[_port_enabled],1
    or word ptr ds:[_port_right],7
    and word ptr ds:[_port_left],-8
    cmp ds:[_port_left],si
    jnl L105a
    mov ds:[_port_left],si
L105a:
    cmp ds:[_port_right],di
    jng L1064
    mov ds:[_port_right],di
L1064:
    mov ax,ds:[_port_top]
    cmp ax,[bp-8]
    jnl L1072
    mov ax,[bp-8]
    mov ds:[_port_top],ax
L1072:
    mov ax,ds:[_port_bottom]
    cmp ax,[bp-0ah]
    jng L1080
    mov ax,[bp-0ah]
    mov ds:[_port_bottom],ax
L1080:
    push -1
    call _find_widget
    add sp,2
    mov [bp-2],dx
    mov [bp-4],ax
    mov ax,ds:[_port_left]
    cmp ax,ds:[_port_right]
    jnl L10a2
    mov ax,ds:[_port_top]
    cmp ax,ds:[_port_bottom]
    jl L110f
L10a2:
    mov word ptr [bp-2],0
    mov word ptr [bp-4],0
    jmp short L110f
check_underlay:
    les bx,dword ptr [bp-4]
    mov ax,es:[bx+W_DRAW]
    or ax,es:[bx+W_DRAW_HI]
    jz L10fe
    mov ax,es:[bx+W_GROUP]
    les bx,dword ptr [bp+6]
    cmp ax,es:[bx+W_GROUP]
    jnz L10fe
    les bx,dword ptr [bp-4]
    mov ax,es:[bx+W_X]
    cmp ax,ds:[_port_right]
    jg L10fe
    add ax,es:[bx+W_WIDTH]
    cmp ax,ds:[_port_left]
    jl L10fe
    mov ax,es:[bx+W_Y]
    cmp ax,ds:[_port_bottom]
    jg L10fe
    add ax,es:[bx+W_HEIGHT]
    cmp ax,ds:[_port_top]
    jl L10fe
    push word ptr [bp-2]
    push bx
    call dword ptr es:[bx+W_DRAW]
    add sp,4
L10fe:
    les bx,dword ptr [bp-4]
    mov dx,es:[bx+W_NEXT_HI]
    mov ax,es:[bx+W_NEXT]
    mov [bp-2],dx
    mov [bp-4],ax
L110f:
    mov ax,[bp-4]
    or ax,[bp-2]
    jz restore_viewport
    mov dx,[bp-2]
    mov ax,[bp-4]
    cmp dx,[bp+8]
    jnz check_underlay
    cmp ax,[bp+6]
    jnz check_underlay
restore_viewport:
    mov al,[bp-6]
    mov ds:[_port_enabled],al
    mov ds:[_port_left],si
    mov ds:[_port_right],di
    mov ax,[bp-8]
    mov ds:[_port_top],ax
    mov ax,[bp-0ah]
    mov ds:[_port_bottom],ax
    pop di
    pop si
    leave
    ret
_paint_underlay endp

; 1145. Fit GENERIC.ITF to the message and buttons, center it and run the dialog.
_show_dialog proc far
    push bp
    mov bp,sp
    sub sp,44h
    push si
    push di
    mov si,[bp+0ah]
    mov di,[bp+0ch]
    mov ax,ds:[dialog_order]
    mov [bp-6],ax
    mov ax,ds:[dialog_order+2]
    mov [bp-4],ax
    mov ax,ds:[dialog_order+4]
    mov [bp-2],ax
    cmp word ptr [bp+8],0
    jnz L116e
    jmp near ptr dialog_failed
L116e:
    or si,si
    jz L1181
    mov ax,si
    mov bx,2710h
    xor dx,dx
    div bx
    add dx,7530h
    mov si,dx
L1181:
    or di,di
    jz L1194
    mov ax,di
    mov bx,2710h
    xor dx,dx
    div bx
    add dx,7530h
    mov di,dx
L1194:
    push 0
    push generic_file
    call _load_interface
    add sp,4
    or ax,ax
    jz L11f6
    push 0fde8h
    call _find_widget
    add sp,2
    mov [bp-0ch],dx
    mov [bp-0eh],ax
    or ax,dx
    jz L11f6
    push 0fde9h
    call _find_widget
    add sp,2
    or ax,dx
    jz L11f6
    push 0fdeah
    call _find_widget
    add sp,2
    or ax,dx
    jz L11f6
    push 0fdedh
    call _find_widget
    add sp,2
    or ax,dx
    jz L11f6
    push 0fdech
    call _find_widget
    add sp,2
    or ax,dx
    jnz order_choices
L11f6:
    mov word ptr ds:[message_text_hi],0
    mov word ptr ds:[message_text],0
dialog_failed:
    mov ax,2
    jmp near ptr L17a5
order_choices:
    or si,si
    jz L121a
    or di,di
    jz L121a
    push ss
    lea ax,[bp-6]
    push ax
    push 0fdeah
    jmp short L122a
L121a:
    or si,si
    jnz L1222
    or di,di
    jz L1235
L1222:
    push ss
    lea ax,[bp-6]
    push ax
    push 0fde9h
L122a:
    push 0fde9h
    call _widget_order
    add sp,8
L1235:
    push word ptr [bp+6]
    push 0fdedh
    call _set_widget_frame
    push word ptr [bp+8]
    push 0fdech
    call _set_widget_frame
    add sp,8
    mov ax,ds:[dialog_fonts]
    mov [bp-26h],ax
    mov word ptr [bp-28h],0
    mov ax,ds:[message_text]
    or ax,ds:[message_text_hi]
    jz lookup_message
    mov dx,ds:[message_text_hi]
    mov ax,ds:[message_text]
    jmp short L1281
lookup_message:
    push 0
    push 0
    lea ax,[bp-26h]
    push ax
    lea ax,[bp-28h]
    push ax
    push word ptr [bp+8]
    push cs
    call near ptr _control_text
    add sp,0ah
L1281:
    mov [bp-32h],dx
    mov [bp-34h],ax
    mov ax,[bp-26h]
    mov [bp-42h],ax
    mov ax,[bp-28h]
    mov [bp-44h],ax
    push 0
    push 5
    push word ptr [bp-32h]
    push word ptr [bp-34h]
    push ss
    lea ax,[bp-44h]
    push ax
    call _text_width
    add sp,8
    cwd
    push ax
    push dx
    push word ptr [bp-32h]
    push word ptr [bp-34h]
    push ss
    lea ax,[bp-44h]
    push ax
    call _text_height
    add sp,8
    cwd
    pop cx
    pop bx
    call _multiply_long
    mov cl,3
    call _shift_left_long
    push dx
    push ax
    call _unsigned_divide_long
    mov [bp-2ah],dx
    mov [bp-2ch],ax
    mov cl,2
    call f_lxursh@
    push ax
    link_call _nearest_root
    add sp,2
    mov [bp-1ah],ax
    shl ax,2
    mov [bp-18h],ax
    mov dx,[bp-32h]
    mov ax,[bp-34h]
    mov [bp-8],dx
    mov [bp-0ah],ax
    jmp short L131d
count_newlines:
    les bx,dword ptr [bp-0ah]
    cmp byte ptr es:[bx],0ah
    jnz L131a
    push word ptr [bp-26h]
    call _font_height
    add sp,2
    add [bp-1ah],ax
L131a:
    inc word ptr [bp-0ah]
L131d:
    mov ax,[bp-0ah]
    or ax,[bp-8]
    jz L132e
    les bx,dword ptr [bp-0ah]
    cmp byte ptr es:[bx],0
    jnz count_newlines
L132e:
    cmp word ptr [bp+6],0
    jnz L1337
    jmp near ptr L13ba
L1337:
    mov ax,ds:[dialog_fonts]
    mov [bp-26h],ax
    mov word ptr [bp-28h],0
    push 0
    push 0
    lea ax,[bp-26h]
    push ax
    lea ax,[bp-28h]
    push ax
    push word ptr [bp+6]
    push cs
    call near ptr _control_text
    add sp,0ah
    mov [bp-32h],dx
    mov [bp-34h],ax
    mov ax,[bp-26h]
    mov [bp-42h],ax
    mov ax,[bp-28h]
    mov [bp-44h],ax
    push word ptr [bp-32h]
    push word ptr [bp-34h]
    push ss
    lea ax,[bp-44h]
    push ax
    call _text_width
    add sp,8
    inc ax
    mov [bp-22h],ax
    push 0fdech
    call _find_widget
    add sp,2
    mov bx,ax
    mov es,dx
    mov ax,es:[bx+W_WIDTH]
    push ax
    push 0fdedh
    call _find_widget
    add sp,2
    mov bx,ax
    mov es,dx
    pop ax
    sub ax,es:[bx+W_WIDTH]
    add [bp-22h],ax
    mov ax,[bp-18h]
    cmp ax,[bp-22h]
    jnl L13ba
    mov ax,[bp-22h]
    mov [bp-18h],ax
L13ba:
    push 0fdech
    call _find_widget
    add sp,2
    mov [bp-10h],dx
    mov [bp-12h],ax
    les bx,dword ptr [bp-12h]
    mov ax,[bp-18h]
    sub ax,es:[bx+W_WIDTH]
    mov [bp-1ch],ax
    mov ax,[bp-1ah]
    sub ax,es:[bx+W_HEIGHT]
    mov [bp-1eh],ax
    mov ax,[bp-1ah]
    mov es:[bx+W_HEIGHT],ax
    cmp word ptr [bp+6],0
    jnz L145c
    push 8
    push 0fdedh
    call _enable_widget
    add sp,4
    push 0fdech
    call _find_widget
    add sp,2
    mov bx,ax
    mov es,dx
    mov ax,es:[bx+W_Y]
    push ax
    push 0fdedh
    call _find_widget
    add sp,2
    mov bx,ax
    mov es,dx
    pop ax
    sub ax,es:[bx+W_Y]
    sub [bp-1eh],ax
    push 0fdedh
    call _find_widget
    add sp,2
    mov bx,ax
    mov es,dx
    mov ax,es:[bx+W_Y]
    push ax
    push 0fdech
    call _find_widget
    add sp,2
    mov bx,ax
    mov es,dx
    pop ax
    mov es:[bx+W_Y],ax
    push 8
    push 0fdebh
    call _enable_widget
    add sp,4
L145c:
    or si,si
    jnz L1464
    or di,di
    jz size_second_choice
L1464:
    or si,si
    jz L146c
    mov ax,si
    jmp short L146e
L146c:
    mov ax,di
L146e:
    mov [bp-20h],ax
    mov ax,ds:[dialog_fonts]
    mov [bp-26h],ax
    mov word ptr [bp-28h],0
    push 0
    push 0
    lea ax,[bp-26h]
    push ax
    lea ax,[bp-28h]
    push ax
    push word ptr [bp-20h]
    push cs
    call near ptr _control_text
    add sp,0ah
    mov [bp-32h],dx
    mov [bp-34h],ax
    mov ax,[bp-26h]
    mov [bp-42h],ax
    mov ax,[bp-28h]
    mov [bp-44h],ax
    push word ptr [bp-32h]
    push word ptr [bp-34h]
    push ss
    lea ax,[bp-44h]
    push ax
    call _text_width
    add sp,8
    add ax,10h
    push ax
    push 0fde9h
    call _find_widget
    add sp,2
    mov bx,ax
    mov es,dx
    pop ax
    mov es:[bx+W_WIDTH],ax
    push word ptr [bp-20h]
    push 0fde9h
    call _set_widget_frame
    add sp,4
size_second_choice:
    or si,si
    jnz L14e4
    jmp near ptr L15c7
L14e4:
    or di,di
    jnz L14eb
    jmp near ptr L15c7
L14eb:
    push 0fdeah
    call _find_widget
    add sp,2
    mov [bp-10h],dx
    mov [bp-12h],ax
    mov ax,ds:[dialog_fonts]
    mov [bp-26h],ax
    mov word ptr [bp-28h],0
    push 0
    push 0
    lea ax,[bp-26h]
    push ax
    lea ax,[bp-28h]
    push ax
    push di
    push cs
    call near ptr _control_text
    add sp,0ah
    mov [bp-32h],dx
    mov [bp-34h],ax
    mov ax,[bp-26h]
    mov [bp-42h],ax
    mov ax,[bp-28h]
    mov [bp-44h],ax
    push word ptr [bp-32h]
    push word ptr [bp-34h]
    push ss
    lea ax,[bp-44h]
    push ax
    call _text_width
    add sp,8
    add ax,10h
    mov [bp-20h],ax
    les bx,dword ptr [bp-12h]
    mov ax,es:[bx+W_WIDTH]
    sub ax,[bp-20h]
    add es:[bx+W_X],ax
    mov ax,[bp-20h]
    mov es:[bx+W_WIDTH],ax
    push 0fde8h
    call _find_widget
    add sp,2
    mov [bp-14h],dx
    mov [bp-16h],ax
    push 0fde9h
    call _find_widget
    add sp,2
    mov bx,ax
    mov es,dx
    mov ax,es:[bx+W_WIDTH]
    les bx,dword ptr [bp-12h]
    add ax,es:[bx+W_WIDTH]
    les bx,dword ptr [bp-16h]
    mov dx,es:[bx+W_WIDTH]
    add dx,-50h
    cmp ax,dx
    jng L15bb
    push 0fde9h
    call _find_widget
    add sp,2
    mov bx,ax
    mov es,dx
    mov ax,es:[bx+W_WIDTH]
    les bx,dword ptr [bp-12h]
    add ax,es:[bx+W_WIDTH]
    les bx,dword ptr [bp-16h]
    sub ax,es:[bx+W_WIDTH]
    add ax,50h
    add [bp-1ch],ax
L15bb:
    push di
    push 0fdeah
    call _set_widget_frame
    add sp,4
L15c7:
    or si,si
    jnz L15dc
    or di,di
    jnz L15dc
    push 8
    push 0fde9h
    call _enable_widget
    add sp,4
L15dc:
    or si,si
    jz L15e4
    or di,di
    jnz L15f1
L15e4:
    push 8
    push 0fdeah
    call _enable_widget
    add sp,4
L15f1:
    or si,si
    jnz L1644
    or di,di
    jnz L1644
    push 0fde9h
    call _find_widget
    add sp,2
    mov bx,ax
    mov es,dx
    mov ax,es:[bx+W_Y]
    mov [bp-20h],ax
    push 0fdeah
    call _find_widget
    add sp,2
    mov bx,ax
    mov es,dx
    mov ax,es:[bx+W_Y]
    mov [bp-22h],ax
    les bx,dword ptr [bp-0eh]
    mov ax,es:[bx+W_Y]
    add ax,es:[bx+W_HEIGHT]
    push ax
    mov ax,[bp-20h]
    cmp ax,[bp-22h]
    jnl L163b
    jmp short L163e
L163b:
    mov ax,[bp-22h]
L163e:
    pop dx
    sub dx,ax
    sub [bp-1eh],dx
L1644:
    les bx,dword ptr [bp-0eh]
    mov ax,es:[bx+W_HEIGHT]
    add ax,[bp-1eh]
    cmp ax,64h
    jnl adjust_dialog
    mov ax,64h
    sub ax,es:[bx+W_HEIGHT]
    mov [bp-20h],ax
    push 0fdech
    call _find_widget
    add sp,2
    mov [bp-10h],dx
    mov [bp-12h],ax
    mov ax,[bp-20h]
    sub ax,[bp-1eh]
    mov bx,4
    cwd
    idiv bx
    les bx,dword ptr [bp-12h]
    sub es:[bx+W_Y],ax
    mov ax,[bp-20h]
    sub ax,[bp-1eh]
    add es:[bx+W_HEIGHT],ax
    mov ax,[bp-20h]
    mov [bp-1eh],ax
adjust_dialog:
    push word ptr [bp-1eh]
    push word ptr [bp-1ch]
    push ds
    push dialog_adjustments
    call _adjust_widgets
    add sp,8
    mov ax,si
    neg ax
    sbb ax,ax
    inc ax
    mov dx,di
    neg dx
    sbb dx,dx
    inc dx
    cmp ax,dx
    jz center_dialog
    push 0fde9h
    call _find_widget
    add sp,2
    mov [bp-10h],dx
    mov [bp-12h],ax
    les bx,dword ptr [bp-0eh]
    mov ax,es:[bx+W_WIDTH]
    les bx,dword ptr [bp-12h]
    sub ax,es:[bx+W_WIDTH]
    cwd
    sub ax,dx
    sar ax,1
    les bx,dword ptr [bp-0eh]
    add ax,es:[bx+W_X]
    les bx,dword ptr [bp-12h]
    mov es:[bx+W_X],ax
center_dialog:
    les bx,dword ptr [bp-0eh]
    mov ax,ds:[_screen_height]
    sub ax,es:[bx+W_HEIGHT]
    cwd
    sub ax,dx
    sar ax,1
    sub ax,es:[bx+W_Y]
    push ax
    mov ax,ds:[_screen_width]
    sub ax,es:[bx+W_WIDTH]
    cwd
    sub ax,dx
    sar ax,1
    sub ax,es:[bx+W_X]
    push ax
    push word ptr es:[bx+W_ID]
    call _move_interface
    add sp,6
    call _wait_release
    push word ptr [bp+0eh]
    or si,si
    jz L172d
    or di,di
    jz L172d
    mov ax,0fdeah
    jmp short L172f
L172d:
    xor ax,ax
L172f:
    push ax
    or si,si
    jnz L1738
    or di,di
    jz L173d
L1738:
    mov ax,0fde9h
    jmp short L173f
L173d:
    xor ax,ax
L173f:
    push ax
    push 0
    push cs
    call near ptr _wait_dialog
    add sp,8
    mov [bp-24h],ax
    push 0
    push 0
    push 1
    push 0fde8h
    link_call _close_dialog
    push word ptr ds:[_level_number]
    push 0
    call _unload_interface
    push -1
    call _select_font
    add sp,0eh
    mov word ptr ds:[message_text_hi],0
    mov word ptr ds:[message_text],0
    or si,si
    jnz L1783
    or di,di
    jz L17a2
L1783:
    cmp word ptr [bp-24h],0fde9h
    jnz L1797
    or si,si
    jz L1793
    mov ax,1
    jmp short L1795
L1793:
    xor ax,ax
L1795:
    jmp short L17a5
L1797:
    cmp word ptr [bp-24h],0fdeah
    jnz L17a2
    xor ax,ax
    jmp short L17a5
L17a2:
    mov ax,0ffffh
L17a5:
    pop di
    pop si
    leave
    ret
_show_dialog endp

; 17A9. Choose the nearest integer square root, bounded by the screen width.
_nearest_root proc far
    push bp
    mov bp,sp
    sub sp,8
    push si
    push di
    mov di,[bp+6]
    mov word ptr [bp-6],0
    mov word ptr [bp-8],0
    mov si,1
    jmp short next_square
compare_square:
    mov bx,si
    xor cx,cx
    mov ax,si
    xor dx,dx
    call _multiply_long
    mov [bp-2],dx
    mov [bp-4],ax
    xor ax,ax
    cmp ax,[bp-2]
    jc L17f6
    ja L17e4
    cmp di,[bp-4]
    jna L17f6
L17e4:
    mov ax,di
    xor dx,dx
    sub ax,[bp-4]
    sbb dx,[bp-2]
    mov [bp-6],dx
    mov [bp-8],ax
    jmp short L1814
L17f6:
    sub [bp-4],di
    sbb word ptr [bp-2],0
    mov dx,[bp-2]
    mov ax,[bp-4]
    cmp dx,[bp-6]
    jc L181b
    ja L180f
    cmp ax,[bp-8]
    jna L181b
L180f:
    mov ax,si
    dec ax
    jmp short L181d
L1814:
    inc si
next_square:
    cmp si,ds:[_screen_width]
    jc compare_square
L181b:
    mov ax,si
L181d:
    pop di
    pop si
    leave
    ret
_nearest_root endp

; 1821. Merge widget and animation bounds and invalidate both display pages.
_close_dialog proc far
    push bp
    mov bp,sp
    sub sp,14h
    push si
    mov si,[bp+6]
    call _reset_clip
    or si,si
    jnz L186c
    xor ax,ax
    mov [bp-0ah],ax
    mov [bp-0ch],ax
    mov ax,ds:[_screen_width]
    mov [bp-8],ax
    mov ax,ds:[_screen_height]
    mov [bp-6],ax
    push 1
    push ss
    lea ax,[bp-0ch]
    push ax
    call _redraw_rect
    push 2
    push ss
    lea ax,[bp-0ch]
    push ax
    call _redraw_rect
    add sp,0ch
    mov word ptr ds:[_level_dirty],1
    jmp near ptr L1a20
L186c:
    push si
    call _find_widget
    add sp,2
    mov [bp-2],dx
    mov [bp-4],ax
    or ax,dx
    jnz L1882
    jmp near ptr L1a20
L1882:
    cmp word ptr [bp+8],0
    jz L18ad
    push 0
    les bx,dword ptr [bp-4]
    push word ptr es:[bx+W_GROUP]
    push 0
    call _find_widget
    add sp,2
    push dx
    push ax
    call _find_group
    add sp,8
    mov [bp-2],dx
    mov [bp-4],ax
    jmp short L18bc
L18ad:
    les bx,dword ptr [bp-4]
    mov word ptr es:[bx+W_SIBLING_HI],0
    mov word ptr es:[bx+W_SIBLING],0
L18bc:
    les bx,dword ptr [bp-4]
    mov ax,es:[bx+W_X]
    mov [bp-0ch],ax
    mov ax,es:[bx+W_Y]
    mov [bp-0ah],ax
    mov ax,es:[bx+W_WIDTH]
    mov [bp-8],ax
    mov ax,es:[bx+W_HEIGHT]
    mov [bp-6],ax
    jmp near ptr L19fa
merge_bounds:
    les bx,dword ptr [bp-4]
    mov ax,es:[bx+W_X]
    cmp ax,[bp-0ch]
    jnl L18fb
    mov ax,[bp-0ch]
    sub ax,es:[bx+W_X]
    add [bp-8],ax
    mov ax,es:[bx+W_X]
    mov [bp-0ch],ax
L18fb:
    les bx,dword ptr [bp-4]
    mov ax,es:[bx+W_Y]
    cmp ax,[bp-0ah]
    jnl L1918
    mov ax,[bp-0ah]
    sub ax,es:[bx+W_Y]
    add [bp-6],ax
    mov ax,es:[bx+W_Y]
    mov [bp-0ah],ax
L1918:
    les bx,dword ptr [bp-4]
    mov ax,es:[bx+W_X]
    add ax,es:[bx+W_WIDTH]
    mov dx,[bp-0ch]
    add dx,[bp-8]
    cmp ax,dx
    jng L193b
    mov ax,es:[bx+W_X]
    add ax,es:[bx+W_WIDTH]
    sub ax,[bp-0ch]
    mov [bp-8],ax
L193b:
    les bx,dword ptr [bp-4]
    mov ax,es:[bx+W_Y]
    add ax,es:[bx+W_HEIGHT]
    mov dx,[bp-0ah]
    add dx,[bp-6]
    cmp ax,dx
    jng L195e
    mov ax,es:[bx+W_Y]
    add ax,es:[bx+W_HEIGHT]
    sub ax,[bp-0ah]
    mov [bp-6],ax
L195e:
    cmp si,5208h
    jnz L1967
    jmp near ptr L19e9
L1967:
    push ss
    lea ax,[bp-14h]
    push ax
    push 1
    les bx,dword ptr [bp-4]
    push word ptr es:[bx+W_ID]
    call _widget_bounds
    add sp,8
    cmp word ptr [bp-10h],0
    jz L19e9
    cmp word ptr [bp-0eh],0
    jz L19e9
    mov ax,[bp-0ch]
    cmp ax,[bp-14h]
    jng L199d
    sub ax,[bp-14h]
    add [bp-8],ax
    mov ax,[bp-14h]
    mov [bp-0ch],ax
L199d:
    mov ax,[bp-0ah]
    cmp ax,[bp-12h]
    jng L19b1
    sub ax,[bp-12h]
    add [bp-6],ax
    mov ax,[bp-12h]
    mov [bp-0ah],ax
L19b1:
    mov ax,[bp-0ch]
    add ax,[bp-8]
    mov dx,[bp-14h]
    add dx,[bp-10h]
    cmp ax,dx
    jnl L19cd
    mov ax,[bp-14h]
    add ax,[bp-10h]
    sub ax,[bp-0ch]
    mov [bp-8],ax
L19cd:
    mov ax,[bp-0ah]
    add ax,[bp-6]
    mov dx,[bp-12h]
    add dx,[bp-0eh]
    cmp ax,dx
    jnl L19e9
    mov ax,[bp-12h]
    add ax,[bp-0eh]
    sub ax,[bp-0ah]
    mov [bp-6],ax
L19e9:
    les bx,dword ptr [bp-4]
    mov dx,es:[bx+W_SIBLING_HI]
    mov ax,es:[bx+W_SIBLING]
    mov [bp-2],dx
    mov [bp-4],ax
L19fa:
    mov ax,[bp-4]
    or ax,[bp-2]
    jz L1a05
    jmp near ptr merge_bounds
L1a05:
    push 1
    push ss
    lea ax,[bp-0ch]
    push ax
    call _redraw_rect
    push 2
    push ss
    lea ax,[bp-0ch]
    push ax
    call _redraw_rect
    add sp,0ch
L1a20:
    pop si
    leave
    ret
_close_dialog endp

; 1A23. Walk backward from the front widget and clear each dirty word.
_clear_widget_damage proc far
    push bp
    mov bp,sp
    sub sp,4
    push 0
    call _find_widget
    add sp,2
    jmp short L1a45
L1a35:
    les bx,dword ptr [bp-4]
    mov word ptr es:[bx+W_DIRTY],0
    mov dx,es:[bx+W_PREV_HI]
    mov ax,es:[bx]
L1a45:
    mov [bp-2],dx
    mov [bp-4],ax
    mov ax,[bp-4]
    or ax,[bp-2]
    jnz L1a35
    leave
    ret
_clear_widget_damage endp

; 1A55. Poll and dispatch until the caller supplies a result or the idle timer expires.
_run_dialog proc far
    push bp
    mov bp,sp
    push si
    push di
    mov si,[bp+6]
    mov di,[bp+0ch]
    or si,si
    jz L1aae
    mov ax,[bp+8]
    or ax,[bp+0ah]
    jz L1aae
    mov word ptr [si],0
    jmp short L1aa9
dispatch_modal:
    call _poll_input
    push word ptr [bp+0ah]
    push word ptr [bp+8]
    push di
    call _dispatch_events
    call _present_frame
    push 1
    call _finish_frame
    push word ptr ds:[dialog_delay]
    call _set_delay
    add sp,0ah
    cmp word ptr ds:[_idle_ticks],0
    jnz L1aa9
    cmp word ptr ds:[idle_exit],0
    jnz L1aae
L1aa9:
    cmp word ptr [si],0
    jz dispatch_modal
L1aae:
    pop di
    pop si
    pop bp
    ret
_run_dialog endp

; 1AB2. Set DISABLED on each sibling in a group.
_disable_group proc far
    push bp
    mov bp,sp
    sub sp,4
    push 0
    push word ptr [bp+6]
    push 0
    call _find_widget
    add sp,2
    push dx
    push ax
    call _find_group
    add sp,8
    jmp short L1ae3
disable_sibling:
    les bx,dword ptr [bp-4]
    or word ptr es:[bx+W_FLAGS],8
    mov dx,es:[bx+W_SIBLING_HI]
    mov ax,es:[bx+W_SIBLING]
L1ae3:
    mov [bp-2],dx
    mov [bp-4],ax
    mov ax,[bp-4]
    or ax,[bp-2]
    jnz disable_sibling
    leave
    ret
_disable_group endp

; 1AF3. Clear DISABLED while preserving all other widget flags.
_enable_group proc far
    push bp
    mov bp,sp
    sub sp,4
    push 0
    push word ptr [bp+6]
    push 0
    call _find_widget
    add sp,2
    push dx
    push ax
    call _find_group
    add sp,8
    jmp short L1b24
enable_sibling:
    les bx,dword ptr [bp-4]
    and word ptr es:[bx+W_FLAGS],-9
    mov dx,es:[bx+W_SIBLING_HI]
    mov ax,es:[bx+W_SIBLING]
L1b24:
    mov [bp-2],dx
    mov [bp-4],ax
    mov ax,[bp-4]
    or ax,[bp-2]
    jnz enable_sibling
    leave
    ret
_enable_group endp

; 1B34. Make a tab stop the unique default in its group.
_set_default_widget proc far
    push bp
    mov bp,sp
    sub sp,4
    push si
    mov si,[bp+6]
    push si
    call _in_tab_order
    add sp,2
    or ax,ax
    jz L1baa
    push si
    call _find_widget
    add sp,2
    mov [bp-2],dx
    mov [bp-4],ax
    or ax,[bp-2]
    jz L1baa
    les bx,dword ptr [bp-4]
    or word ptr es:[bx+W_FLAGS],10h
    push 10h
    push word ptr es:[bx+W_GROUP]
    push 0
    call _find_widget
    add sp,2
    push dx
    push ax
    call _find_group
    add sp,8
    jmp short L1b9c
clear_other_defaults:
    les bx,dword ptr [bp-4]
    cmp es:[bx+W_ID],si
    jz L1b91
    and word ptr es:[bx+W_FLAGS],-11h
L1b91:
    les bx,dword ptr [bp-4]
    mov dx,es:[bx+W_SIBLING_HI]
    mov ax,es:[bx+W_SIBLING]
L1b9c:
    mov [bp-2],dx
    mov [bp-4],ax
    mov ax,[bp-4]
    or ax,[bp-2]
    jnz clear_other_defaults
L1baa:
    pop si
    leave
    ret
_set_default_widget endp

DIALOG_TEXT ends
end
