; Overlay 49. Medium-model simulation and puzzle evaluation.
.286

; Leave the far call for TLINK to relax to NOP / PUSH CS / CALL NEAR.
link_call macro target
    db 09ah
    dd target
endm

extrn _accumulate_mass:far
extrn _adjust_edge:far
extrn _allow_overlap:far
extrn _between:far
extrn _blit_bitmap:far
extrn _carries_part:far
extrn _clear_dirty_regions:far
extrn _collect_contents:far
extrn _constrain_rope:far
extrn _divide_long:far
extrn _draw_parts:far
extrn _draw_widgets:far
extrn _finish_frame:far
extrn _finish_part:far
extrn _first_candidate:far
extrn _flag_damaged_parts:far
extrn _free_bitmap:far
extrn _get_bitmap:far
extrn _hide_pointer:far
extrn _intersect_edges:far
extrn _load_bitmap:far
extrn _mark_moving_part:far
extrn _mark_overlaps:far
extrn _move_contents:far
extrn _next_candidate:far
extrn _hints_visible:far
extrn _hide_hints:far
extrn _show_hints:far
extrn _rolling_frames:far
extrn _check_laser:far
extrn _part_angle:far
extrn _play_sound:far
extrn _poll_input:far
extrn _recycle_forces:far
extrn _release_cleared_regions:far
extrn _reset_clip:far
extrn _restore_machine:far
extrn _rotate_vector:far
extrn _save_frame_history:far
extrn _set_delay:far
extrn _set_edit_cursor:far
extrn _shift_left_long:far
extrn _shift_right_long:far
extrn _show_pointer:far
extrn _signed_product:far
extrn _trig_x:far
extrn _trig_y:far
extrn _update_joints:far
extrn _update_scoreboard:far
extrn _update_turn:far
extrn _use_clip:far
extrn _vector_angle:far
extrn f_scopy@:far

; Part field offsets (parts.h).
P_TYPE                   equ 8
P_FLAGS                  equ 0ah
P_FLAGS_HI               equ 0bh
P_FLAGS2                 equ 0ch
P_FLAGS2_HI              equ 0dh
P_FLAGS3                 equ 0eh
P_FLAGS3_HI              equ 0fh
P_FRAME                  equ 10h
P_PREV_FRAME             equ 12h
P_OLD_FRAME              equ 14h
P_STATE                  equ 16h
P_FIXED_X                equ 1ah
P_FIXED_X_HI             equ 1ch
P_FIXED_Y                equ 1eh
P_FIXED_Y_HI             equ 20h
P_X                      equ 22h
P_Y                      equ 24h
P_PREV_X                 equ 26h
P_PREV_Y                 equ 28h
P_OLD_X                  equ 2ah
P_OLD_Y                  equ 2ch
P_DRAW_X                 equ 2eh
P_DRAW_Y                 equ 30h
P_PREV_DRAW_X            equ 32h
P_PREV_DRAW_Y            equ 34h
P_VX                     equ 3ah
P_VY                     equ 3ch
P_MASS                   equ 3eh
P_FORCE                  equ 40h
P_FORCE_HI               equ 42h
P_DEFAULT_W              equ 54h
P_DEFAULT_H              equ 56h
P_LINK                   equ 5eh
P_ROPE                   equ 76h
P_VERTEX_COUNT           equ 96h
P_STORAGE                equ 98h
P_NEIGHBOR               equ 9ah
P_NEIGHBOR_HI            equ 9ch
P_CONTACT_FLAGS          equ 9eh
P_CONTACT_FLAGS_HI       equ 9fh
P_IMPACT_ANGLE           equ 0a0h
P_EDGE                   equ 0a2h
P_SPAN_B                 equ 0b4h

; A contact starts at Part.neighbor. Several helpers receive its address
; directly, so their displacements are relative to that field.
HIT_SIDE_A               equ P_CONTACT_FLAGS - P_NEIGHBOR
HIT_SIDE_B               equ P_CONTACT_FLAGS_HI - P_NEIGHBOR
HIT_ANGLE                equ P_IMPACT_ANGLE - P_NEIGHBOR
HIT_EDGE                 equ P_EDGE - P_NEIGHBOR

; DS offsets. The first five symbols are initialized in runstate.c.
run_frames               equ 458h
bin_filename             equ 45ch
corner_dx                equ 46ah
corner_dy                equ 472h
goal_ticks               equ 47ah
_part_types              equ 4bah
_bitmap_flags            equ 3fe8h
_game_page               equ 4562h
_draw_page               equ 4568h
run_frame                equ 676ah
run_status               equ 676bh
travel_direction         equ 676eh
previous_angle           equ 6770h
previous_quadrant        equ 6772h
moving_left              equ 6774h
moving_right             equ 6776h
moving_top               equ 6778h
moving_bottom            equ 677ah
moving_mid_x             equ 677ch
moving_mid_y             equ 677eh
travel_x                 equ 6780h
swept_left               equ 6782h
swept_top                equ 6784h
other_left               equ 6786h
other_right              equ 6788h
other_top                equ 678ah
other_bottom             equ 678ch
other_mid_x              equ 678eh
other_mid_y              equ 6790h
travel_y                 equ 6792h
moving_part              equ 6794h
moving_part_hi           equ 6796h
candidate_part           equ 6798h
candidate_part_hi        equ 679ah
previous_contact         equ 679ch
previous_contact_hi      equ 679eh
_render_flags            equ 6815h
_head_a                  equ 6845h
_head_a_hi               equ 6847h
_head_b                  equ 684dh
_head_b_hi               equ 684fh
_head_c                  equ 6855h
_head_c_hi               equ 6857h
_current_part            equ 685dh
_current_part_hi         equ 685fh
_air_density             equ 6a43h
_gravity                 equ 6a45h
_part_mode               equ 6c19h
_action                  equ 6c2dh
_pool_active             equ 6c61h
; Goal indices start at one. Indexed field bases precede the array by one record.
GOAL_SIZE                equ 18
goal_first_frame         equ 788ah
goal_last_frame          equ 788ch
goal_count               equ 788eh
goal_x                   equ 7890h
goal_y                   equ 7892h
goal_width               equ 7894h
goal_height              equ 7896h
goals_enabled            equ 7896h  ; unindexed word before the first record
goals                    equ 7898h
goals_hi                 equ 789ah
goal_delay               equ 7928h
_buttons                 equ 8058h
_key_code                equ 805eh
_modifiers               equ 8064h

MOTION_TEXT segment byte public 'CODE'
assume cs:MOTION_TEXT

; Publics in resident stub order, starting at 4521:0020.
public _end_run
public _begin_run
public _run_machine
public _goal_index
public _check_goals
public _reset_goal_timer
public _respond_to_contact
public _move_part
public _step_machine
public _test_moving_edges
public _test_candidate_edges
public _angle_quadrant
public _resolve_motion
public _collide_pair
public _bounce_contact
public _slide_contact
public _integrate_position
public _apply_acceleration
public _limit_velocity
public _update_part_forces
public _relative_acceleration
public _environment_forces

; 0000. Advance and redraw the machine while action is 2000h.
; The first win starts a 30-frame delay before the win action.
_run_machine proc far
    push bp
    mov bp,sp
    sub sp,2
    push si
    push di
    push word ptr ds:[_bitmap_flags]
    push bin_filename
    call _load_bitmap
    add sp,4
    mov di,ax
    mov byte ptr [bp-1],0
    link_call _begin_run
    link_call _reset_goal_timer
    call _hints_visible
    mov ds:[run_status],ax
    call _hide_hints
    jmp near ptr check_run_action
run_frame_loop:
    call _poll_input
    call _use_clip
    link_call _step_machine
    call _mark_overlaps
    call _flag_damaged_parts
    call _clear_dirty_regions
    call _update_scoreboard
    push 0
    call _draw_parts
    push 0
    call _draw_widgets
    add sp,4
    call _release_cleared_regions
    call _update_turn
    test byte ptr ds:[_render_flags],1
    jnz L0083
    cmp word ptr ds:[_part_mode],2
    jnl L00c5
L0083:
    call _reset_clip
    mov ax,ds:[_game_page]
    mov ds:[_draw_page],ax
    push 0
    push 6
    push 233h
    mov al,ds:[run_frame]
    cbw
    mov bx,ax
    mov al,[bx+run_frames]
    cbw
    push ax
    push di
    call _get_bitmap
    add sp,4
    push dx
    push ax
    call _blit_bitmap
    add sp,0ah
    mov al,ds:[run_frame]
    inc al
    mov ds:[run_frame],al
    cmp al,4
    jl L00c5
    mov byte ptr ds:[run_frame],0
L00c5:
    push 1
    call _finish_frame
    push 2
    call _set_delay
    add sp,4
    call _save_frame_history
    link_call _check_goals
    mov si,ax
    or ax,ax
    jz L0108
    cmp si,2
    jz L00f1
    cmp byte ptr [bp-1],0
    jz L0108
L00f1:
    cmp byte ptr [bp-1],1eh
    jnc L0102
    inc byte ptr [bp-1]
    mov word ptr ds:[_action],2000h
    jmp short L0108
L0102:
    mov word ptr ds:[_action],200h
L0108:
    cmp word ptr ds:[_modifiers],7
    jnz L011c
    cmp word ptr ds:[_key_code],16h
    jnz L011c
    mov word ptr ds:[_action],200h
L011c:
    test byte ptr ds:[_buttons],2
    jz L0129
    mov word ptr ds:[_action],1000h
L0129:
    inc word ptr ds:[_part_mode]
check_run_action:
    cmp word ptr ds:[_action],2000h
    jnz stop_run
    jmp near ptr run_frame_loop
stop_run:
    push di
    call _free_bitmap
    add sp,2
    call _hide_pointer
    pop di
    pop si
    leave
    ret
_run_machine endp

; 014A. Restore the machine and reset the simulation frame counter.
_begin_run proc far
    push bp
    mov bp,sp
    call _restore_machine
    push 0
    push 0
    call _update_joints
    push 0
    call _set_edit_cursor
    add sp,6
    call _show_pointer
    mov word ptr ds:[_current_part_hi],0
    mov word ptr ds:[_current_part],0
    mov word ptr ds:[_part_mode],0
    pop bp
    ret
_begin_run endp

; 017E. Release run state and prime both frames of drawing history.
_end_run proc far
    push bp
    mov bp,sp
    cmp word ptr ds:[run_status],0
    jz L0192
    push 2
    call _show_hints
    add sp,2
L0192:
    call _recycle_forces
    call _restore_machine
    push 0
    push 0
    call _update_joints
    add sp,4
    call _save_frame_history
    call _save_frame_history
    pop bp
    ret
_end_run endp

; 01B4. Rescale the two environment settings for the physics calculations.
_environment_forces proc far
    push bp
    mov bp,sp
    push si
    push di
    mov si,[bp+6]
    mov di,[bp+8]
    mov ax,ds:[_gravity]
    mov [si],ax
    cmp word ptr [si],8ch
    jnl L01d1
    sar word ptr [si],2
    inc word ptr [si]
    jmp short L01d9
L01d1:
    cmp word ptr [si],116h
    jng L01d9
    shl word ptr [si],1
L01d9:
    mov ax,ds:[_air_density]
    mov [di],ax
    cmp word ptr [di],46h
    jnl L01e7
    sar word ptr [di],1
    jmp short L01ea
L01e7:
    shl word ptr [di],4
L01ea:
    pop di
    pop si
    pop bp
    ret
_environment_forces endp

; 01EE. Compute signed acceleration from the density ratio and gravity.
_relative_acceleration proc far
    push bp
    mov bp,sp
    sub sp,4
    push si
    push di
    mov di,[bp+6]
    cmp di,[bp+8]
    jnz L0202
    xor si,si
    jmp short L026c
L0202:
    cmp di,[bp+8]
    jng L023d
    push word ptr [bp+0ah]
    push word ptr [bp+8]
    call _signed_product
    add sp,4
    mov [bp-2],dx
    mov [bp-4],ax
    mov ax,di
    cwd
    push dx
    push ax
    push word ptr [bp-2]
    push word ptr [bp-4]
    call _divide_long
    mov [bp-2],dx
    mov [bp-4],ax
    mov si,[bp-4]
    mov ax,[bp+0ah]
    sub ax,si
    mov si,ax
    jmp short L026c
L023d:
    push word ptr [bp+0ah]
    push di
    call _signed_product
    add sp,4
    mov [bp-2],dx
    mov [bp-4],ax
    mov ax,[bp+8]
    cwd
    push dx
    push ax
    push word ptr [bp-2]
    push word ptr [bp-4]
    call _divide_long
    mov [bp-2],dx
    mov [bp-4],ax
    mov si,[bp-4]
    sub si,[bp+0ah]
L026c:
    mov ax,si
    pop di
    pop si
    leave
    ret
_relative_acceleration endp

; 0272. Set acceleration and speed limits for all 281 type descriptors.
_update_part_forces proc far
    push bp
    mov bp,sp
    sub sp,4
    push si
    push di
    lea ax,[bp-4]
    push ax
    lea ax,[bp-2]
    push ax
    call _environment_forces
    add sp,4
    xor di,di
    jmp short check_type_count
set_type_forces:
    mov bx,di
    add bx,bx
    mov si,[bx+_part_types]
    push word ptr [bp-2]
    push word ptr [bp-4]
    push word ptr [si+36h]
    call _relative_acceleration
    add sp,6
    mov [si+3eh],ax
    cmp di,14h
    jz L02b2
    cmp di,2bh
    jnz L02c3
L02b2:
    mov word ptr [si+40h],3000h
    cmp di,14h
    jnz L02ea
    mov word ptr [si+3eh],0
    jmp short L02ea
L02c3:
    cmp di,3fh
    jz L02dc
    cmp di,4fh
    jz L02dc
    cmp di,6dh
    jz L02dc
    cmp di,20h
    jz L02dc
    cmp di,21h
    jnz L02e1
L02dc:
    mov word ptr [si+3eh],0
L02e1:
    mov ax,2600h
    sub ax,[bp-4]
    mov [si+40h],ax
L02ea:
    inc di
check_type_count:
    cmp di,119h
    jl set_type_forces
    pop di
    pop si
    leave
    ret
_update_part_forces endp

; 02F5. Clamp each velocity component to the signed limits of its type.
_limit_velocity proc far
    push bp
    mov bp,sp
    push si
    push di
    les bx,dword ptr [bp+6]
    mov bx,es:[bx+P_TYPE]
    add bx,bx
    mov di,[bx+_part_types]
    mov bx,[bp+6]
    mov ax,es:[bx+P_VY]
    cmp ax,[di+40h]
    jng L0318
    mov ax,[di+40h]
    jmp short L032b
L0318:
    les bx,dword ptr [bp+6]
    xor ax,ax
    sub ax,[di+40h]
    cmp es:[bx+P_VY],ax
    jnl L032f
    xor ax,ax
    sub ax,[di+40h]
L032b:
    mov es:[bx+P_VY],ax
L032f:
    les bx,dword ptr [bp+6]
    mov ax,es:[bx+P_VX]
    cmp ax,[di+40h]
    jng L0344
    mov ax,[di+40h]
    mov es:[bx+P_VX],ax
    jmp short L035b
L0344:
    les bx,dword ptr [bp+6]
    xor ax,ax
    sub ax,[di+40h]
    cmp es:[bx+P_VX],ax
    jnl L035b
    xor ax,ax
    sub ax,[di+40h]
    mov es:[bx+P_VX],ax
L035b:
    pop di
    pop si
    pop bp
    ret
_limit_velocity endp

; 035F. Apply gravity, clamp speed and multiply the Manhattan speed by mass.
_apply_acceleration proc far
    push bp
    mov bp,sp
    push si
    les bx,dword ptr [bp+6]
    cmp word ptr es:[bx+P_TYPE],57h
    jnz L0376
    mov bx,es:[bx+P_LINK]
    mov si,[bx+6]
    jmp short L0386
L0376:
    les bx,dword ptr [bp+6]
    mov bx,es:[bx+P_TYPE]
    add bx,bx
    mov bx,[bx+_part_types]
    mov si,[bx+3eh]
L0386:
    les bx,dword ptr [bp+6]
    test byte ptr es:[bx+P_FLAGS3_HI],8
    jz L0396
    sub es:[bx+P_VY],si
    jmp short L039d
L0396:
    les bx,dword ptr [bp+6]
    add es:[bx+P_VY],si
L039d:
    push word ptr [bp+8]
    push word ptr [bp+6]
    call _limit_velocity
    add sp,4
    les bx,dword ptr [bp+6]
    push word ptr es:[bx+P_MASS]
    mov ax,es:[bx+P_VX]
    cwd
    xor ax,dx
    sub ax,dx
    push ax
    mov ax,es:[bx+P_VY]
    cwd
    xor ax,dx
    sub ax,dx
    pop dx
    add dx,ax
    push dx
    call _signed_product
    add sp,4
    les bx,dword ptr [bp+6]
    mov es:[bx+P_FORCE_HI],dx
    mov es:[bx+P_FORCE],ax
    pop si
    pop bp
    ret
_apply_acceleration endp

; 03DE. Integrate fixed coordinates (nine fraction bits), then update the
; integer position and mark parts that leave the simulation bounds.
_integrate_position proc far
    push bp
    mov bp,sp
    push si
    les bx,dword ptr [bp+6]
    mov ax,es:[bx+P_VX]
    cwd
    add es:[bx+P_FIXED_X],ax
    adc es:[bx+P_FIXED_X_HI],dx
    mov ax,es:[bx+P_VY]
    cwd
    add es:[bx+P_FIXED_Y],ax
    adc es:[bx+P_FIXED_Y_HI],dx
    test byte ptr es:[bx+P_FLAGS],1
    jz L045f
    test byte ptr es:[bx+P_FLAGS2],4
    jnz L045f
    cmp word ptr es:[bx+P_TYPE],57h
    jnz L041d
    mov bx,es:[bx+P_LINK]
    mov si,[bx+6]
    jmp short L042d
L041d:
    les bx,dword ptr [bp+6]
    mov bx,es:[bx+P_TYPE]
    add bx,bx
    mov bx,[bx+_part_types]
    mov si,[bx+3eh]
L042d:
    les bx,dword ptr [bp+6]
    test byte ptr es:[bx+P_FLAGS3_HI],8
    jz L043d
    xor ax,ax
    sub ax,si
    mov si,ax
L043d:
    or si,si
    jng L0451
    les bx,dword ptr [bp+6]
    add word ptr es:[bx+P_FIXED_Y],400h
    adc word ptr es:[bx+P_FIXED_Y_HI],0
    jmp short L045f
L0451:
    les bx,dword ptr [bp+6]
    sub word ptr es:[bx+P_FIXED_Y],400h
    sbb word ptr es:[bx+P_FIXED_Y_HI],0
L045f:
    les bx,dword ptr [bp+6]
    and word ptr es:[bx+P_FLAGS3],0f7ffh
    mov dx,es:[bx+P_FIXED_X_HI]
    mov ax,es:[bx+P_FIXED_X]
    mov cl,9
    call _shift_right_long
    les bx,dword ptr [bp+6]
    mov es:[bx+P_X],ax
    mov dx,es:[bx+P_FIXED_Y_HI]
    mov ax,es:[bx+P_FIXED_Y]
    mov cl,9
    call _shift_right_long
    les bx,dword ptr [bp+6]
    mov es:[bx+P_Y],ax
    cmp word ptr es:[bx+P_X],0fc18h
    jl L04b4
    cmp word ptr es:[bx+P_X],7d0h
    jg L04b4
    cmp word ptr es:[bx+P_Y],0fc18h
    jl L04b4
    cmp word ptr es:[bx+P_Y],7d0h
    jng L04bd
L04b4:
    les bx,dword ptr [bp+6]
    or word ptr es:[bx+P_FLAGS2],2000h
L04bd:
    push word ptr [bp+8]
    push word ptr [bp+6]
    call _finish_part
    add sp,4
    pop si
    pop bp
    ret
_integrate_position endp

; 04CE. Type 87 keeps its material coefficients on the instance.
_material_properties proc far
    push bp
    mov bp,sp
    push si
    push di
    mov si,[bp+0ah]
    mov di,[bp+0ch]
    les bx,dword ptr [bp+6]
    cmp word ptr es:[bx+P_TYPE],57h
    jnz L04fa
    mov bx,es:[bx+P_LINK]
    mov ax,[bx+2]
    mov [si],ax
    mov bx,[bp+6]
    mov bx,es:[bx+P_LINK]
    mov ax,[bx+4]
    mov [di],ax
    jmp short L051e
L04fa:
    les bx,dword ptr [bp+6]
    mov bx,es:[bx+P_TYPE]
    add bx,bx
    mov bx,[bx+_part_types]
    mov ax,[bx+3ah]
    mov [si],ax
    mov bx,[bp+6]
    mov bx,es:[bx+P_TYPE]
    add bx,bx
    mov bx,[bx+_part_types]
    mov ax,[bx+3ch]
    mov [di],ax
L051e:
    pop di
    pop si
    pop bp
    ret
_material_properties endp

; 0522. Resolve sustained contact using the surface angle and material pair.
_slide_contact proc far
    push bp
    mov bp,sp
    sub sp,34h
    push si
    push di
    mov dx,[bp+8]
    mov ax,[bp+6]
    add ax,P_NEIGHBOR
    mov [bp-32h],dx
    mov [bp-34h],ax
    les bx,dword ptr [bp-34h]
    mov dx,es:[bx+2]
    mov ax,es:[bx]
    mov [bp-2eh],dx
    mov [bp-30h],ax
    lea ax,[bp-0ah]
    push ax
    lea ax,[bp-4]
    push ax
    push word ptr [bp+8]
    push word ptr [bp+6]
    call _material_properties
    lea ax,[bp-0ch]
    push ax
    lea ax,[bp-6]
    push ax
    push word ptr [bp-2eh]
    push word ptr [bp-30h]
    call _material_properties
    add sp,10h
    les bx,dword ptr [bp+6]
    cmp word ptr es:[bx+P_TYPE],57h
    jnz L0583
    mov bx,es:[bx+P_LINK]
    mov ax,[bx+6]
    jmp short L0593
L0583:
    les bx,dword ptr [bp+6]
    mov bx,es:[bx+P_TYPE]
    add bx,bx
    mov bx,[bx+_part_types]
    mov ax,[bx+3eh]
L0593:
    mov [bp-12h],ax
    les bx,dword ptr [bp-34h]
    mov di,es:[bx+HIT_ANGLE]
    or di,di
    jnz L05af
    les bx,dword ptr [bp-30h]
    cmp word ptr es:[bx+P_TYPE],88h
    jnz L05af
    mov di,0f000h
L05af:
    les bx,dword ptr [bp+6]
    mov ax,es:[bx+P_VX]
    cwd
    xor ax,dx
    sub ax,dx
    cmp ax,400h
    jnl L05e8
    or di,di
    jz L05ca
    cmp di,8000h
    jnz L05e8
L05ca:
    les bx,dword ptr [bp-34h]
    cmp byte ptr es:[bx+HIT_SIDE_A],0
    jnz L05da
    add di,1000h
    jmp short L05e8
L05da:
    les bx,dword ptr [bp-34h]
    cmp byte ptr es:[bx+HIT_SIDE_B],0
    jnz L05e8
    sub di,1000h
L05e8:
    les bx,dword ptr [bp+6]
    mov si,es:[bx+P_VX]
    les bx,dword ptr [bp-30h]
    cmp word ptr es:[bx+P_TYPE],5
    jnz L0607
    cmp word ptr es:[bx+P_STATE],0
    jz L0607
    mov word ptr [bp-8],100h
    jmp short L0626
L0607:
    les bx,dword ptr [bp+6]
    cmp word ptr es:[bx+P_TYPE],57h
    jnz L0616
    mov ax,[bp-0ah]
    jmp short L0623
L0616:
    mov ax,[bp-0ah]
    cmp ax,[bp-0ch]
    jng L0620
    jmp short L0623
L0620:
    mov ax,[bp-0ch]
L0623:
    mov [bp-8],ax
L0626:
    xor ax,ax
    sub ax,di
    push ax
    call _trig_y
    add sp,2
    mov [bp-0eh],ax
    xor ax,ax
    sub ax,di
    push ax
    call _trig_x
    add sp,2
    mov [bp-10h],ax
    mov ax,[bp-12h]
    cwd
    xor ax,dx
    sub ax,dx
    mov [bp-14h],ax
    push ax
    push word ptr [bp-0eh]
    call _signed_product
    add sp,4
    mov cl,0eh
    call _shift_right_long
    mov [bp-16h],ax
    or si,si
    jng L066f
    or di,di
    jg L0677
L066f:
    or si,si
    jnl L068f
    or di,di
    jnl L068f
L0677:
    push si
    push word ptr [bp-10h]
    call _signed_product
    add sp,4
    mov cl,0eh
    call _shift_right_long
    mov [bp-18h],ax
    jmp short L0694
L068f:
    mov word ptr [bp-18h],0
L0694:
    push word ptr [bp-8]
    mov ax,[bp-16h]
    cwd
    xor ax,dx
    sub ax,dx
    push ax
    mov ax,[bp-18h]
    cwd
    xor ax,dx
    sub ax,dx
    pop dx
    add dx,ax
    push dx
    call _signed_product
    add sp,4
    mov [bp-2ah],dx
    mov [bp-2ch],ax
    mov cl,8
    call _shift_right_long
    mov [bp-1ah],ax
    push ax
    push word ptr [bp-0eh]
    call _signed_product
    add sp,4
    mov cl,0eh
    call _shift_right_long
    mov [bp-1ch],ax
    cmp word ptr [bp-8],0
    jz L0702
    les bx,dword ptr [bp+6]
    test byte ptr es:[bx+P_FLAGS],20h
    jz L06f4
    cwd
    xor ax,dx
    sub ax,dx
    add ax,20h
    jmp short L06ff
L06f4:
    mov ax,[bp-1ch]
    cwd
    xor ax,dx
    sub ax,dx
    add ax,2
L06ff:
    mov [bp-1ch],ax
L0702:
    push word ptr [bp-14h]
    push word ptr [bp-10h]
    call _signed_product
    add sp,4
    mov cl,0eh
    call _shift_right_long
    mov [bp-1eh],ax
    push ax
    mov ax,[bp-0eh]
    cwd
    xor ax,dx
    sub ax,dx
    push ax
    call _signed_product
    add sp,4
    mov cl,0eh
    call _shift_right_long
    mov [bp-20h],ax
    add si,[bp-20h]
    or si,si
    jnl L074d
    mov ax,si
    add ax,[bp-1ch]
    mov [bp-2],ax
    cmp word ptr [bp-2],0
    jnl L0760
    jmp short L075b
L074d:
    mov ax,si
    sub ax,[bp-1ch]
    mov [bp-2],ax
    cmp word ptr [bp-2],0
    jng L0760
L075b:
    mov si,[bp-2]
    jmp short L0762
L0760:
    xor si,si
L0762:
    les bx,dword ptr [bp+6]
    mov es:[bx+P_VX],si
    lea ax,[di+4000h]
    test ah,80h
    jz L0779
    xor ax,ax
    sub ax,si
    push ax
    jmp short L077a
L0779:
    push si
L077a:
    xor ax,ax
    sub ax,di
    push ax
    call _trig_x
    add sp,2
    push ax
    call _signed_product
    add sp,4
    mov cl,0eh
    call _shift_right_long
    les bx,dword ptr [bp+6]
    mov es:[bx+P_VY],ax
    push word ptr [bp+8]
    push word ptr [bp+6]
    call _limit_velocity
    add sp,4
    les bx,dword ptr [bp+6]
    mov ax,es:[bx+P_X]
    cwd
    mov [bp-22h],dx
    mov [bp-24h],ax
    mov cl,9
    call _shift_left_long
    les bx,dword ptr [bp+6]
    cmp dx,es:[bx+P_FIXED_X_HI]
    jnz L07cf
    cmp ax,es:[bx+P_FIXED_X]
    jz L0806
L07cf:
    or si,si
    jl L07ee
    mov dx,[bp-22h]
    mov ax,[bp-24h]
    add ax,1
    adc dx,0
    mov cl,9
    call _shift_left_long
    add ax,0ffffh
    adc dx,-1
    jmp short L07fb
L07ee:
    mov dx,[bp-22h]
    mov ax,[bp-24h]
    mov cl,9
    call _shift_left_long
L07fb:
    les bx,dword ptr [bp+6]
    mov es:[bx+P_FIXED_X_HI],dx
    mov es:[bx+P_FIXED_X],ax
L0806:
    les bx,dword ptr [bp+6]
    mov ax,es:[bx+P_Y]
    cwd
    mov [bp-26h],dx
    mov [bp-28h],ax
    cmp word ptr [bp-12h],0
    jl L082f
    add ax,1
    adc dx,0
    mov cl,9
    call _shift_left_long
    add ax,0ffffh
    adc dx,-1
    jmp short L083c
L082f:
    mov dx,[bp-26h]
    mov ax,[bp-28h]
    mov cl,9
    call _shift_left_long
L083c:
    les bx,dword ptr [bp+6]
    mov es:[bx+P_FIXED_Y_HI],dx
    mov es:[bx+P_FIXED_Y],ax
    pop di
    pop si
    leave
    ret
_slide_contact endp

; 084B. Rotate velocity into the contact frame, reflect and rotate back.
_bounce_contact proc far
    push bp
    mov bp,sp
    sub sp,20h
    push si
    push di
    mov dx,[bp+8]
    mov ax,[bp+6]
    add ax,P_NEIGHBOR
    mov [bp-1eh],dx
    mov [bp-20h],ax
    les bx,dword ptr [bp-20h]
    mov dx,es:[bx+2]
    mov ax,es:[bx]
    mov [bp-1ah],dx
    mov [bp-1ch],ax
    lea ax,[bp-0ch]
    push ax
    lea ax,[bp-8]
    push ax
    push word ptr [bp+8]
    push word ptr [bp+6]
    call _material_properties
    lea ax,[bp-0eh]
    push ax
    lea ax,[bp-0ah]
    push ax
    push word ptr [bp-1ah]
    push word ptr [bp-1ch]
    call _material_properties
    add sp,10h
    les bx,dword ptr [bp-20h]
    mov si,es:[bx+HIT_ANGLE]
    or si,si
    jnz L08b2
    les bx,dword ptr [bp-1ch]
    cmp word ptr es:[bx+P_TYPE],88h
    jnz L08b2
    mov si,0f000h
L08b2:
    or si,si
    jz L08bc
    cmp si,8000h
    jnz L08da
L08bc:
    les bx,dword ptr [bp-20h]
    cmp byte ptr es:[bx+HIT_SIDE_A],0
    jnz L08cc
    add si,1000h
    jmp short L08da
L08cc:
    les bx,dword ptr [bp-20h]
    cmp byte ptr es:[bx+HIT_SIDE_B],0
    jnz L08da
    sub si,1000h
L08da:
    les bx,dword ptr [bp+6]
    mov ax,es:[bx+P_VX]
    mov [bp-2],ax
    mov ax,es:[bx+P_VY]
    mov [bp-4],ax
    push si
    lea ax,[bp-4]
    push ax
    lea ax,[bp-2]
    push ax
    call _rotate_vector
    add sp,6
    mov ax,[bp-8]
    cmp ax,[bp-0ah]
    jnl L0906
    jmp short L0909
L0906:
    mov ax,[bp-0ah]
L0909:
    mov [bp-6],ax
    les bx,dword ptr [bp+6]
    cmp word ptr es:[bx+P_TYPE],3bh
    jnz L0923
    cmp word ptr [bp-6],80h
    jl L0923
    mov ax,[bp-8]
    mov [bp-6],ax
L0923:
    cmp word ptr [bp-0ch],0
    jz L0978
    push word ptr [bp-6]
    push word ptr [bp-4]
    call _signed_product
    add sp,4
    mov [bp-16h],dx
    mov [bp-18h],ax
    mov cl,8
    call _shift_right_long
    mov [bp-4],ax
    xor ax,ax
    sub ax,[bp-4]
    mov [bp-4],ax
    cmp word ptr [bp-4],0
    jnl L0960
    add ax,40h
    mov di,ax
    or di,di
    jnl L0971
    jmp short L096c
L0960:
    mov ax,[bp-4]
    add ax,0ffc0h
    mov di,ax
    or di,di
    jng L0971
L096c:
    mov [bp-4],di
    jmp short L0980
L0971:
    mov word ptr [bp-4],0
    jmp short L0980
L0978:
    xor ax,ax
    sub ax,[bp-4]
    mov [bp-4],ax
L0980:
    xor ax,ax
    sub ax,si
    push ax
    lea ax,[bp-4]
    push ax
    lea ax,[bp-2]
    push ax
    call _rotate_vector
    les bx,dword ptr [bp+6]
    mov ax,[bp-2]
    mov es:[bx+P_VX],ax
    mov ax,[bp-4]
    mov es:[bx+P_VY],ax
    push word ptr [bp+8]
    push bx
    call _limit_velocity
    add sp,0ah
    les bx,dword ptr [bp+6]
    mov ax,es:[bx+P_X]
    cwd
    mov [bp-12h],dx
    mov [bp-14h],ax
    cmp word ptr [bp-2],0
    jl L09d7
    add ax,1
    adc dx,0
    mov cl,9
    call _shift_left_long
    add ax,0ffffh
    adc dx,-1
    jmp short L09e4
L09d7:
    mov dx,[bp-12h]
    mov ax,[bp-14h]
    mov cl,9
    call _shift_left_long
L09e4:
    les bx,dword ptr [bp+6]
    mov es:[bx+P_FIXED_X_HI],dx
    mov es:[bx+P_FIXED_X],ax
    les bx,dword ptr [bp+6]
    mov ax,es:[bx+P_Y]
    cwd
    mov [bp-16h],dx
    mov [bp-18h],ax
    cmp word ptr es:[bx+P_TYPE],57h
    jnz L0a0d
    mov bx,es:[bx+P_LINK]
    mov ax,[bx+6]
    jmp short L0a1d
L0a0d:
    les bx,dword ptr [bp+6]
    mov bx,es:[bx+P_TYPE]
    add bx,bx
    mov bx,[bx+_part_types]
    mov ax,[bx+3eh]
L0a1d:
    mov [bp-10h],ax
    cmp word ptr [bp-10h],0
    jl L0a41
    mov dx,[bp-16h]
    mov ax,[bp-18h]
    add ax,1
    adc dx,0
    mov cl,9
    call _shift_left_long
    add ax,0ffffh
    adc dx,-1
    jmp short L0a4e
L0a41:
    mov dx,[bp-16h]
    mov ax,[bp-18h]
    mov cl,9
    call _shift_left_long
L0a4e:
    les bx,dword ptr [bp+6]
    mov es:[bx+P_FIXED_Y_HI],dx
    mov es:[bx+P_FIXED_Y],ax
    pop di
    pop si
    leave
    ret
_bounce_contact endp

; 0A5D. Exchange momentum between moving parts and resynchronize their
; fixed coordinates at the corresponding edges of the pixel cells.
_collide_pair proc far
    push bp
    mov bp,sp
    sub sp,52h
    push si
    push di
    les bx,dword ptr [bp+6]
    mov dx,es:[bx+P_NEIGHBOR_HI]
    mov ax,es:[bx+P_NEIGHBOR]
    mov [bp-40h],dx
    mov [bp-42h],ax
    mov word ptr [bp-0ch],0c0h
    cmp word ptr es:[bx+P_TYPE],3fh
    jnz L0a9f
    les bx,dword ptr [bp-42h]
    cmp word ptr es:[bx+P_TYPE],3fh
    jnz L0a9f
    push 1
    push 1
    push 0
    push 0bf7h
    call _play_sound
    add sp,8
L0a9f:
    les bx,dword ptr [bp+6]
    cmp word ptr es:[bx+P_TYPE],11h
    jz L0ab7
    cmp word ptr es:[bx+P_TYPE],6ch
    jz L0ab7
    cmp word ptr es:[bx+P_TYPE],0bh
    jnz L0ad1
L0ab7:
    mov dx,[bp+8]
    mov ax,[bp+6]
    mov [bp-4ch],dx
    mov [bp-4eh],ax
    mov dx,[bp-40h]
    mov ax,[bp-42h]
    mov [bp-50h],dx
    mov [bp-52h],ax
    jmp short L0b0d
L0ad1:
    les bx,dword ptr [bp-42h]
    cmp word ptr es:[bx+P_TYPE],11h
    jz L0ae9
    cmp word ptr es:[bx+P_TYPE],6ch
    jz L0ae9
    cmp word ptr es:[bx+P_TYPE],0bh
    jnz L0b03
L0ae9:
    mov dx,[bp-40h]
    mov ax,[bp-42h]
    mov [bp-4ch],dx
    mov [bp-4eh],ax
    mov dx,[bp+8]
    mov ax,[bp+6]
    mov [bp-50h],dx
    mov [bp-52h],ax
    jmp short L0b0d
L0b03:
    mov word ptr [bp-4ch],0
    mov word ptr [bp-4eh],0
L0b0d:
    mov ax,[bp-4eh]
    or ax,[bp-4ch]
    jz L0b5b
    mov word ptr [bp-4ah],0
    les bx,dword ptr [bp-4eh]
    cmp word ptr es:[bx+P_TYPE],0bh
    jnz L0b3f
    les bx,dword ptr [bp-52h]
    mov ax,es:[bx+P_Y]
    add ax,es:[bx+P_DEFAULT_H]
    les bx,dword ptr [bp-4eh]
    mov dx,es:[bx+P_Y]
    add dx,1eh
    cmp ax,dx
    jnl L0b5b
    jmp short L0b56
L0b3f:
    les bx,dword ptr [bp-4eh]
    mov ax,es:[bx+P_Y]
    add ax,es:[bx+P_DEFAULT_H]
    add ax,0fff2h
    les bx,dword ptr [bp-52h]
    cmp ax,es:[bx+P_Y]
    jnl L0b5b
L0b56:
    mov word ptr [bp-4ah],1
L0b5b:
    les bx,dword ptr [bp+6]
    mov ax,es:[bx+P_VX]
    mov [bp-12h],ax
    mov ax,es:[bx+P_VY]
    mov [bp-14h],ax
    les bx,dword ptr [bp-42h]
    mov ax,es:[bx+P_VX]
    mov [bp-16h],ax
    mov ax,es:[bx+P_VY]
    mov [bp-18h],ax
    push word ptr [bp-40h]
    push bx
    push word ptr [bp+8]
    push word ptr [bp+6]
    call _part_angle
    add sp,8
    mov si,ax
    sub si,4000h
    push si
    lea ax,[bp-14h]
    push ax
    lea ax,[bp-12h]
    push ax
    call _rotate_vector
    push si
    lea ax,[bp-18h]
    push ax
    lea ax,[bp-16h]
    push ax
    call _rotate_vector
    add sp,0ch
    cmp word ptr [bp-12h],0
    jg L0bbf
    mov ax,1
    jmp short L0bc1
L0bbf:
    xor ax,ax
L0bc1:
    mov [bp-2],ax
    or ax,ax
    jz L0bd0
    xor ax,ax
    sub ax,[bp-12h]
    mov [bp-12h],ax
L0bd0:
    les bx,dword ptr [bp+6]
    mov ax,es:[bx+P_MASS]
    mov [bp-4],ax
    les bx,dword ptr [bp-42h]
    mov ax,es:[bx+P_MASS]
    mov [bp-6],ax
    push word ptr [bp-0ch]
    push word ptr [bp-4]
    call _signed_product
    add sp,4
    mov [bp-3ch],dx
    mov [bp-3eh],ax
    mov cl,8
    call _shift_right_long
    mov [bp-8],ax
    push word ptr [bp-0ch]
    push word ptr [bp-6]
    call _signed_product
    add sp,4
    mov [bp-3ch],dx
    mov [bp-3eh],ax
    mov cl,8
    call _shift_right_long
    mov [bp-0ah],ax
    mov ax,[bp-4]
    cwd
    mov [bp-0eh],dx
    mov [bp-10h],ax
    mov ax,[bp-6]
    cwd
    add [bp-10h],ax
    adc [bp-0eh],dx
    push word ptr [bp-12h]
    push word ptr [bp-4]
    call _signed_product
    add sp,4
    mov [bp-1ch],dx
    mov [bp-1eh],ax
    push word ptr [bp-16h]
    push word ptr [bp-6]
    call _signed_product
    add sp,4
    mov [bp-20h],dx
    mov [bp-22h],ax
    push word ptr [bp-12h]
    push word ptr [bp-8]
    call _signed_product
    add sp,4
    mov [bp-24h],dx
    mov [bp-26h],ax
    push word ptr [bp-16h]
    push word ptr [bp-0ah]
    call _signed_product
    add sp,4
    mov [bp-28h],dx
    mov [bp-2ah],ax
    push word ptr [bp-12h]
    push word ptr [bp-0ah]
    call _signed_product
    add sp,4
    mov [bp-2ch],dx
    mov [bp-2eh],ax
    push word ptr [bp-16h]
    push word ptr [bp-8]
    call _signed_product
    add sp,4
    mov [bp-30h],dx
    mov [bp-32h],ax
    push word ptr [bp-0eh]
    push word ptr [bp-10h]
    mov dx,[bp-1ch]
    mov ax,[bp-1eh]
    add ax,[bp-22h]
    adc dx,[bp-20h]
    add ax,[bp-2ah]
    adc dx,[bp-28h]
    sub ax,[bp-2eh]
    sbb dx,[bp-2ch]
    push dx
    push ax
    call _divide_long
    mov [bp-12h],ax
    push word ptr [bp-0eh]
    push word ptr [bp-10h]
    mov dx,[bp-1ch]
    mov ax,[bp-1eh]
    add ax,[bp-26h]
    adc dx,[bp-24h]
    add ax,[bp-22h]
    adc dx,[bp-20h]
    sub ax,[bp-32h]
    sbb dx,[bp-30h]
    push dx
    push ax
    call _divide_long
    mov [bp-16h],ax
    xor ax,ax
    sub ax,si
    push ax
    lea ax,[bp-14h]
    push ax
    lea ax,[bp-12h]
    push ax
    call _rotate_vector
    xor ax,ax
    sub ax,si
    push ax
    lea ax,[bp-18h]
    push ax
    lea ax,[bp-16h]
    push ax
    call _rotate_vector
    add sp,0ch
    cmp word ptr [bp-2],0
    jz L0d31
    mov ax,[bp-4eh]
    or ax,[bp-4ch]
    jz L0d42
L0d31:
    les bx,dword ptr [bp+6]
    mov ax,[bp-12h]
    mov es:[bx+P_VX],ax
    mov ax,[bp-14h]
    mov es:[bx+P_VY],ax
L0d42:
    les bx,dword ptr [bp-42h]
    mov ax,[bp-16h]
    mov es:[bx+P_VX],ax
    mov ax,[bp-18h]
    mov es:[bx+P_VY],ax
    mov ax,[bp-4eh]
    or ax,[bp-4ch]
    jnz L0d5e
    jmp near ptr L0e30
L0d5e:
    les bx,dword ptr [bp-4eh]
    mov ax,es:[bx+P_X]
    mov [bp-44h],ax
    mov ax,es:[bx+P_DEFAULT_W]
    add ax,[bp-44h]
    add ax,0fffah
    mov [bp-46h],ax
    mov ax,es:[bx+P_DEFAULT_W]
    sar ax,1
    add ax,[bp-44h]
    mov [bp-48h],ax
    add word ptr [bp-44h],5
    les bx,dword ptr [bp-52h]
    mov ax,es:[bx+P_X]
    mov dx,es:[bx+P_DEFAULT_W]
    sar dx,1
    add ax,dx
    mov di,ax
    cmp word ptr [bp-4ah],0
    jz L0dc2
    cmp di,[bp-48h]
    jnl L0db0
    mov ax,es:[bx+P_VX]
    cwd
    xor ax,dx
    sub ax,dx
    xor dx,dx
    sub dx,ax
    jmp short L0e2c
L0db0:
    les bx,dword ptr [bp-52h]
    mov ax,es:[bx+P_VX]
    cwd
    xor ax,dx
    sub ax,dx
    mov es:[bx+P_VX],ax
    jmp short L0e30
L0dc2:
    cmp di,[bp-44h]
    jng L0dd1
    cmp di,[bp-48h]
    jl L0dfc
    cmp di,[bp-46h]
    jnl L0dfc
L0dd1:
    les bx,dword ptr [bp-52h]
    mov ax,es:[bx+P_VX]
    cwd
    xor ax,dx
    sub ax,dx
    xor dx,dx
    sub dx,ax
    mov es:[bx+P_VX],dx
    cmp di,[bp-44h]
    jg L0e11
    les bx,dword ptr [bp-4eh]
    mov ax,es:[bx+P_VX]
    cwd
    xor ax,dx
    sub ax,dx
    mov es:[bx+P_VX],ax
    jmp short L0e30
L0dfc:
    les bx,dword ptr [bp-52h]
    mov ax,es:[bx+P_VX]
    cwd
    xor ax,dx
    sub ax,dx
    mov es:[bx+P_VX],ax
    cmp di,[bp-46h]
    jnl L0e1c
L0e11:
    les bx,dword ptr [bp-4eh]
    mov word ptr es:[bx+P_VX],0
    jmp short L0e30
L0e1c:
    les bx,dword ptr [bp-4eh]
    mov ax,es:[bx+P_VX]
    cwd
    xor ax,dx
    sub ax,dx
    xor dx,dx
    sub dx,ax
L0e2c:
    mov es:[bx+P_VX],dx
L0e30:
    push word ptr [bp+8]
    push word ptr [bp+6]
    call _limit_velocity
    push word ptr [bp-40h]
    push word ptr [bp-42h]
    call _limit_velocity
    add sp,8
    les bx,dword ptr [bp+6]
    mov ax,es:[bx+P_X]
    cwd
    mov [bp-34h],dx
    mov [bp-36h],ax
    cmp word ptr es:[bx+P_VX],0
    jl L0e71
    add ax,1
    adc dx,0
    mov cl,9
    call _shift_left_long
    add ax,0ffffh
    adc dx,-1
    jmp short L0e7e
L0e71:
    mov dx,[bp-34h]
    mov ax,[bp-36h]
    mov cl,9
    call _shift_left_long
L0e7e:
    les bx,dword ptr [bp+6]
    mov es:[bx+P_FIXED_X_HI],dx
    mov es:[bx+P_FIXED_X],ax
    les bx,dword ptr [bp+6]
    mov ax,es:[bx+P_Y]
    cwd
    mov [bp-38h],dx
    mov [bp-3ah],ax
    cmp word ptr es:[bx+P_TYPE],57h
    jnz L0ea7
    mov bx,es:[bx+P_LINK]
    mov ax,[bx+6]
    jmp short L0eb7
L0ea7:
    les bx,dword ptr [bp+6]
    mov bx,es:[bx+P_TYPE]
    add bx,bx
    mov bx,[bx+_part_types]
    mov ax,[bx+3eh]
L0eb7:
    mov [bp-1ah],ax
    cmp word ptr [bp-1ah],0
    jl L0edb
    mov dx,[bp-38h]
    mov ax,[bp-3ah]
    add ax,1
    adc dx,0
    mov cl,9
    call _shift_left_long
    add ax,0ffffh
    adc dx,-1
    jmp short L0ee8
L0edb:
    mov dx,[bp-38h]
    mov ax,[bp-3ah]
    mov cl,9
    call _shift_left_long
L0ee8:
    les bx,dword ptr [bp+6]
    mov es:[bx+P_FIXED_Y_HI],dx
    mov es:[bx+P_FIXED_Y],ax
    les bx,dword ptr [bp-42h]
    mov ax,es:[bx+P_X]
    cwd
    mov [bp-34h],dx
    mov [bp-36h],ax
    cmp word ptr es:[bx+P_VX],0
    jl L0f1d
    add ax,1
    adc dx,0
    mov cl,9
    call _shift_left_long
    add ax,0ffffh
    adc dx,-1
    jmp short L0f2a
L0f1d:
    mov dx,[bp-34h]
    mov ax,[bp-36h]
    mov cl,9
    call _shift_left_long
L0f2a:
    les bx,dword ptr [bp-42h]
    mov es:[bx+P_FIXED_X_HI],dx
    mov es:[bx+P_FIXED_X],ax
    les bx,dword ptr [bp-42h]
    mov ax,es:[bx+P_Y]
    cwd
    mov [bp-38h],dx
    mov [bp-3ah],ax
    cmp word ptr es:[bx+P_TYPE],57h
    jnz L0f53
    mov bx,es:[bx+P_LINK]
    mov ax,[bx+6]
    jmp short L0f63
L0f53:
    les bx,dword ptr [bp-42h]
    mov bx,es:[bx+P_TYPE]
    add bx,bx
    mov bx,[bx+_part_types]
    mov ax,[bx+3eh]
L0f63:
    mov [bp-1ah],ax
    cmp word ptr [bp-1ah],0
    jl L0f87
    mov dx,[bp-38h]
    mov ax,[bp-3ah]
    add ax,1
    adc dx,0
    mov cl,9
    call _shift_left_long
    add ax,0ffffh
    adc dx,-1
    jmp short L0f94
L0f87:
    mov dx,[bp-38h]
    mov ax,[bp-3ah]
    mov cl,9
    call _shift_left_long
L0f94:
    les bx,dword ptr [bp-42h]
    mov es:[bx+P_FIXED_Y_HI],dx
    mov es:[bx+P_FIXED_Y],ax
    pop di
    pop si
    leave
    ret
_collide_pair endp

; 0FA3. Displacement since the previous frame.
_motion_delta_xy proc far
    push bp
    mov bp,sp
    les bx,dword ptr ds:[moving_part]
    mov ax,ds:[moving_left]
    sub ax,es:[bx+P_PREV_X]
    mov ds:[travel_x],ax
    mov ax,ds:[moving_top]
    sub ax,es:[bx+P_PREV_Y]
    mov ds:[travel_y],ax
    pop bp
    ret
_motion_delta_xy endp

; 0FC0. Include the previous position when testing the swept rectangle.
_swept_bounds proc far
    push bp
    mov bp,sp
    les bx,dword ptr ds:[moving_part]
    mov ax,es:[bx+P_X]
    mov ds:[moving_left],ax
    mov ds:[swept_left],ax
    mov ax,es:[bx+P_Y]
    mov ds:[moving_top],ax
    mov ds:[swept_top],ax
    mov ax,es:[bx+P_DEFAULT_W]
    add ax,ds:[moving_left]
    mov ds:[moving_right],ax
    mov ax,es:[bx+P_DEFAULT_H]
    add ax,ds:[moving_top]
    mov ds:[moving_bottom],ax
    mov ax,es:[bx+P_DEFAULT_W]
    sar ax,1
    add ax,ds:[moving_left]
    mov ds:[moving_mid_x],ax
    mov ax,es:[bx+P_DEFAULT_H]
    sar ax,1
    add ax,ds:[moving_top]
    mov ds:[moving_mid_y],ax
    call _motion_delta_xy
    les bx,dword ptr ds:[moving_part]
    mov ax,es:[bx+P_PREV_X]
    cmp ax,ds:[moving_left]
    jnl L1020
    mov ds:[swept_left],ax
L1020:
    les bx,dword ptr ds:[moving_part]
    mov ax,es:[bx+P_PREV_Y]
    cmp ax,ds:[moving_top]
    jnl L1031
    mov ds:[swept_top],ax
L1031:
    mov ax,ds:[travel_x]
    cwd
    xor ax,dx
    sub ax,dx
    add ds:[moving_right],ax
    mov ax,ds:[travel_y]
    cwd
    xor ax,dx
    sub ax,dx
    add ds:[moving_bottom],ax
    pop bp
    ret
_swept_bounds endp

; 104B. Bound the candidate using the unrotated width and height.
_candidate_bounds proc far
    push bp
    mov bp,sp
    les bx,dword ptr ds:[candidate_part]
    mov ax,es:[bx+P_X]
    mov ds:[other_left],ax
    mov ax,es:[bx+P_Y]
    mov ds:[other_top],ax
    mov ax,es:[bx+P_DEFAULT_W]
    add ax,ds:[other_left]
    mov ds:[other_right],ax
    mov ax,es:[bx+P_DEFAULT_H]
    add ax,ds:[other_top]
    mov ds:[other_bottom],ax
    mov ax,es:[bx+P_DEFAULT_W]
    sar ax,1
    add ax,ds:[other_left]
    mov ds:[other_mid_x],ax
    mov ax,es:[bx+P_DEFAULT_H]
    sar ax,1
    add ax,ds:[other_top]
    mov ds:[other_mid_y],ax
    pop bp
    ret
_candidate_bounds endp

; 1092. Check continuity with the previous contact and its angle sector.
_continuous_contact proc far
    push bp
    mov bp,sp
    sub sp,6
    push si
    push di
    mov ax,ds:[previous_contact]
    or ax,ds:[previous_contact_hi]
    jnz L10a6
    jmp near ptr L1175
L10a6:
    mov ax,[bp+6]
    mov [bp-6],ax
    cmp word ptr [bp-6],2000h
    jna L10bd
    cmp word ptr [bp-6],6000h
    jnc L10bd
    jmp near ptr L1175
L10bd:
    cmp word ptr [bp-6],0a000h
    jna L10ce
    cmp word ptr [bp-6],0e000h
    jnc L10ce
    jmp near ptr L1175
L10ce:
    mov ax,[bp+6]
    cmp ax,ds:[previous_angle]
    jnz L10dd
    mov ax,1
    jmp near ptr L1177
L10dd:
    push word ptr [bp+6]
    link_call _angle_quadrant
    add sp,2
    mov [bp-2],ax
    cmp ax,ds:[previous_quadrant]
    jz L10f4
    jmp near ptr L1175
L10f4:
    mov word ptr [bp-4],0
    mov ax,[bp+6]
    add ax,2000h
    mov si,ax
    mov ax,ds:[previous_angle]
    add ax,2000h
    mov di,ax
    or si,si
    jl L111d
    cmp si,4000h
    jg L111d
    or di,di
    jl L111d
    cmp di,4000h
    jng L1141
L111d:
    mov ax,[bp+6]
    add ax,0a000h
    mov si,ax
    mov ax,ds:[previous_angle]
    add ax,0a000h
    mov di,ax
    or si,si
    jl L1146
    cmp si,4000h
    jg L1146
    or di,di
    jl L1146
    cmp di,4000h
    jg L1146
L1141:
    mov word ptr [bp-4],1
L1146:
    cmp word ptr [bp-4],0
    jz L1175
    cmp si,2000h
    jz L1170
    cmp di,2000h
    jz L1170
    cmp si,2000h
    jnl L1164
    cmp di,2000h
    jl L1170
L1164:
    cmp si,2000h
    jng L1175
    cmp di,2000h
    jng L1175
L1170:
    mov ax,1
    jmp short L1177
L1175:
    xor ax,ax
L1177:
    pop di
    pop si
    leave
    ret
_continuous_contact endp

; 117B. Return the direction of travel in the collision coordinate system.
_travel_angle proc far
    push bp
    mov bp,sp
    les bx,dword ptr [bp+6]
    mov ax,es:[bx+P_Y]
    sub ax,es:[bx+P_PREV_Y]
    cwd
    push dx
    push ax
    mov ax,es:[bx+P_PREV_X]
    sub ax,es:[bx+P_X]
    cwd
    push dx
    push ax
    call _vector_angle
    add sp,8
    pop bp
    ret
_travel_angle endp

; 11A1. Classify a normal, with explicit ties at 2000h and A000h.
_angle_quadrant proc far
    push bp
    mov bp,sp
    mov dx,[bp+6]
    cmp dx,2000h
    jnz L11b1
    xor ax,ax
    jmp short L11c8
L11b1:
    cmp dx,0a000h
    jnz L11bc
    mov ax,2
    jmp short L11c8
L11bc:
    add dx,2000h
    sar dx,0eh
    and dx,3
    mov ax,dx
L11c8:
    pop bp
    ret
_angle_quadrant endp

; 11CA. Record which side of an edge the center lies on.
_classify_edge proc far
    push bp
    mov bp,sp
    push si
    push di
    mov si,[bp+6]
    mov di,[bp+8]
    push word ptr [si+4]
    push word ptr [si]
    push di
    call _between
    add sp,6
    or ax,ax
    jz L11f1
    les bx,dword ptr [bp+0ah]
    mov byte ptr es:[bx+HIT_SIDE_A],1
    jmp short L120d
L11f1:
    mov ax,[si]
    cmp ax,[si+4]
    jnl L11fe
    cmp [si],di
    jng L1203
    jmp short L120d
L11fe:
    cmp [si+4],di
    jng L120d
L1203:
    les bx,dword ptr [bp+0ah]
    mov byte ptr es:[bx+HIT_SIDE_A],1
    jmp short L1215
L120d:
    les bx,dword ptr [bp+0ah]
    mov byte ptr es:[bx+HIT_SIDE_B],1
L1215:
    pop di
    pop si
    pop bp
    ret
_classify_edge endp

; 1219. Try the previous contact first, then scan eligible candidates.
; Test both sets of edges and keep the resulting contact on the part.
_resolve_motion proc far
    push bp
    mov bp,sp
    sub sp,4
    push si
    mov dx,[bp+8]
    mov ax,[bp+6]
    mov ds:[moving_part_hi],dx
    mov ds:[moving_part],ax
    les bx,dword ptr ds:[moving_part]
    cmp word ptr es:[bx+P_STORAGE],0
    jz L12a8
    mov dx,ds:[moving_part_hi]
    mov ax,ds:[moving_part]
    add ax,P_NEIGHBOR
    mov [bp-2],dx
    mov [bp-4],ax
    les bx,dword ptr ds:[moving_part]
    mov dx,es:[bx+P_NEIGHBOR_HI]
    mov ax,es:[bx+P_NEIGHBOR]
    mov ds:[previous_contact_hi],dx
    mov ds:[previous_contact],ax
    or ax,dx
    jz L1277
    les bx,dword ptr [bp-4]
    mov ax,es:[bx+HIT_ANGLE]
    mov ds:[previous_angle],ax
    push ax
    call _angle_quadrant
    add sp,2
    mov ds:[previous_quadrant],ax
L1277:
    les bx,dword ptr [bp-4]
    mov al,0
    mov es:[bx+HIT_SIDE_B],al
    mov es:[bx+HIT_SIDE_A],al
    push word ptr ds:[moving_part_hi]
    push word ptr ds:[moving_part]
    call _travel_angle
    add sp,4
    mov ds:[travel_direction],ax
    call _swept_bounds
    cmp word ptr ds:[travel_x],0
    jnz L12ad
    cmp word ptr ds:[travel_y],0
    jnz L12ad
L12a8:
    xor ax,ax
    jmp near ptr L151d
L12ad:
    xor si,si
    mov ax,ds:[previous_contact]
    or ax,ds:[previous_contact_hi]
    jnz L12bb
    jmp near ptr L139d
L12bb:
    push word ptr ds:[previous_contact_hi]
    push word ptr ds:[previous_contact]
    push word ptr ds:[moving_part_hi]
    push word ptr ds:[moving_part]
    call _carries_part
    add sp,8
    or ax,ax
    jz L12da
    jmp near ptr L139d
L12da:
    mov dx,ds:[previous_contact_hi]
    mov ax,ds:[previous_contact]
    mov ds:[candidate_part_hi],dx
    mov ds:[candidate_part],ax
    les bx,dword ptr ds:[candidate_part]
    cmp word ptr es:[bx+P_STORAGE],0
    jnz L12f7
    jmp near ptr L139d
L12f7:
    test byte ptr es:[bx+P_FLAGS2_HI],20h
    jz L1301
    jmp near ptr L139d
L1301:
    test byte ptr es:[bx+P_FLAGS3_HI],40h
    jz L130b
    jmp near ptr L139d
L130b:
    call _candidate_bounds
    mov ax,ds:[other_left]
    cmp ax,ds:[moving_right]
    jnl L1356
    mov ax,ds:[other_right]
    cmp ax,ds:[swept_left]
    jng L1356
    mov ax,ds:[other_top]
    cmp ax,ds:[moving_bottom]
    jnl L1356
    mov ax,ds:[other_bottom]
    cmp ax,ds:[swept_top]
    jng L1356
    push 0
    link_call _test_candidate_edges
    add sp,2
    or ax,ax
    jz L1356
    mov si,1
    push word ptr ds:[moving_part_hi]
    push word ptr ds:[moving_part]
    call _travel_angle
    add sp,4
    mov ds:[travel_direction],ax
L1356:
    mov ax,ds:[other_left]
    cmp ax,ds:[moving_right]
    jnl L139d
    mov ax,ds:[other_right]
    cmp ax,ds:[swept_left]
    jng L139d
    mov ax,ds:[other_top]
    cmp ax,ds:[moving_bottom]
    jnl L139d
    mov ax,ds:[other_bottom]
    cmp ax,ds:[swept_top]
    jng L139d
    push 0
    link_call _test_moving_edges
    add sp,2
    or ax,ax
    jz L139d
    mov si,1
    push word ptr ds:[moving_part_hi]
    push word ptr ds:[moving_part]
    call _travel_angle
    add sp,4
    mov ds:[travel_direction],ax
L139d:
    push 3000h
    call _first_candidate
    add sp,2
    jmp near ptr store_candidate
check_candidate:
    push word ptr ds:[candidate_part_hi]
    push word ptr ds:[candidate_part]
    push word ptr ds:[moving_part_hi]
    push word ptr ds:[moving_part]
    call _carries_part
    add sp,8
    or ax,ax
    jz L13ca
    jmp near ptr advance_candidate
L13ca:
    mov dx,ds:[moving_part_hi]
    mov ax,ds:[moving_part]
    cmp dx,ds:[candidate_part_hi]
    jnz L13e0
    cmp ax,ds:[candidate_part]
    jnz L13e0
    jmp near ptr advance_candidate
L13e0:
    mov dx,ds:[previous_contact_hi]
    mov ax,ds:[previous_contact]
    cmp dx,ds:[candidate_part_hi]
    jnz L13f6
    cmp ax,ds:[candidate_part]
    jnz L13f6
    jmp near ptr advance_candidate
L13f6:
    les bx,dword ptr ds:[candidate_part]
    cmp word ptr es:[bx+P_STORAGE],0
    jnz L1405
    jmp near ptr advance_candidate
L1405:
    test byte ptr es:[bx+P_FLAGS2_HI],20h
    jz L140f
    jmp near ptr advance_candidate
L140f:
    test byte ptr es:[bx+P_FLAGS3_HI],40h
    jz L1419
    jmp near ptr advance_candidate
L1419:
    push word ptr es:[bx+P_TYPE]
    les bx,dword ptr ds:[moving_part]
    push word ptr es:[bx+P_TYPE]
    call _allow_overlap
    add sp,4
    or ax,ax
    jz L1434
    jmp near ptr advance_candidate
L1434:
    call _candidate_bounds
    mov ax,ds:[other_left]
    cmp ax,ds:[moving_right]
    jnl L147f
    mov ax,ds:[other_right]
    cmp ax,ds:[swept_left]
    jng L147f
    mov ax,ds:[other_top]
    cmp ax,ds:[moving_bottom]
    jnl L147f
    mov ax,ds:[other_bottom]
    cmp ax,ds:[swept_top]
    jng L147f
    push 0
    link_call _test_candidate_edges
    add sp,2
    or ax,ax
    jz L147f
    mov si,1
    push word ptr ds:[moving_part_hi]
    push word ptr ds:[moving_part]
    call _travel_angle
    add sp,4
    mov ds:[travel_direction],ax
L147f:
    mov ax,ds:[other_left]
    cmp ax,ds:[moving_right]
    jnl advance_candidate
    mov ax,ds:[other_right]
    cmp ax,ds:[swept_left]
    jng advance_candidate
    mov ax,ds:[other_top]
    cmp ax,ds:[moving_bottom]
    jnl advance_candidate
    mov ax,ds:[other_bottom]
    cmp ax,ds:[swept_top]
    jng advance_candidate
    push 0
    link_call _test_moving_edges
    add sp,2
    or ax,ax
    jz advance_candidate
    mov si,1
    push word ptr ds:[moving_part_hi]
    push word ptr ds:[moving_part]
    call _travel_angle
    add sp,4
    mov ds:[travel_direction],ax
advance_candidate:
    push 1000h
    push word ptr ds:[candidate_part_hi]
    push word ptr ds:[candidate_part]
    call _next_candidate
    add sp,6
store_candidate:
    mov ds:[candidate_part_hi],dx
    mov ds:[candidate_part],ax
    mov ax,ds:[candidate_part]
    or ax,ds:[candidate_part_hi]
    jz finish_contacts
    jmp near ptr check_candidate
finish_contacts:
    or si,si
    jnz L1500
    les bx,dword ptr [bp-4]
    mov word ptr es:[bx+2],0
    mov word ptr es:[bx],0
    jmp short L151b
L1500:
    les bx,dword ptr [bp-4]
    push word ptr es:[bx+HIT_ANGLE]
    call _continuous_contact
    add sp,2
    or ax,ax
    jz L151b
    les bx,dword ptr ds:[moving_part]
    or word ptr es:[bx+P_FLAGS],1
L151b:
    mov ax,si
L151d:
    pop si
    leave
    ret
_resolve_motion endp

; 1520. Sweep moving vertices against edges of the candidate polygon.
_test_candidate_edges proc far
    push bp
    mov bp,sp
    sub sp,42h
    push si
    push di
    mov word ptr [bp-2],0
    mov word ptr [bp-6],1
    les bx,dword ptr ds:[candidate_part]
    mov ax,es:[bx+P_STORAGE]
    mov [bp-42h],ax
    mov bx,[bp-42h]
    mov ax,[bx]
    add ax,ds:[other_left]
    mov [bp-0eh],ax
    mov [bp-12h],ax
    mov ax,[bx+2]
    add ax,ds:[other_top]
    mov [bp-14h],ax
    mov [bp-18h],ax
    mov ax,[bx+6]
    add ax,ds:[other_left]
    mov [bp-10h],ax
    mov ax,[bx+8]
    add ax,ds:[other_top]
    mov [bp-16h],ax
    mov ax,[bx+4]
    mov [bp-0ah],ax
    jmp near ptr L189c
L1577:
    push word ptr [bp-0ah]
    call _angle_quadrant
    add sp,2
    mov [bp-1eh],ax
    mov ax,ds:[travel_direction]
    sub ax,[bp-0ah]
    add ax,4000h
    mov di,ax
    or di,di
    jg L1596
    jmp near ptr L183b
L1596:
    les bx,dword ptr ds:[moving_part]
    mov si,es:[bx+P_STORAGE]
    mov ax,[si+4]
    mov [bp-0ch],ax
    add si,6
    mov word ptr [bp-8],1
    jmp near ptr L1834
L15b0:
    mov ax,[bp-0ch]
    sub ax,[bp-0ah]
    add ax,8000h
    mov di,ax
    or di,di
    jnl L15c8
    cmp di,8000h
    jz L15c8
    jmp near ptr L1801
L15c8:
    mov ax,[si+4]
    sub ax,[bp-0ah]
    add ax,8000h
    mov di,ax
    or di,di
    jng L15da
    jmp near ptr L1801
L15da:
    cmp word ptr ds:[travel_x],0
    jnz L15eb
    cmp word ptr ds:[travel_y],0
    jnz L15eb
    jmp near ptr L1801
L15eb:
    les bx,dword ptr ds:[moving_part]
    mov ax,es:[bx+P_PREV_X]
    add ax,[si]
    sub ax,[bp-0eh]
    mov [bp-3ch],ax
    mov ax,es:[bx+P_PREV_Y]
    add ax,[si+2]
    sub ax,[bp-14h]
    mov [bp-3ah],ax
    mov ax,[bp-3ch]
    add ax,ds:[travel_x]
    mov [bp-38h],ax
    mov [bp-1ah],ax
    mov ax,[bp-3ah]
    add ax,ds:[travel_y]
    mov [bp-36h],ax
    mov [bp-1ch],ax
    mov word ptr [bp-34h],0
    mov word ptr [bp-32h],0
    mov ax,[bp-10h]
    sub ax,[bp-0eh]
    mov [bp-30h],ax
    mov ax,[bp-16h]
    sub ax,[bp-14h]
    mov [bp-2eh],ax
    lea ax,[bp-34h]
    push ax
    call _adjust_edge
    add sp,2
    lea ax,[bp-40h]
    push ax
    lea ax,[bp-34h]
    push ax
    lea ax,[bp-3ch]
    push ax
    call _intersect_edges
    add sp,6
    or ax,ax
    jnz L1665
    jmp near ptr L1801
L1665:
    mov ax,[bp-3eh]
    cmp ax,[bp-2eh]
    jnz L1678
    mov ax,[bp-40h]
    cmp ax,[bp-30h]
    jnz L1678
    jmp near ptr L1801
L1678:
    cmp word ptr [bp+6],0
    jz L1684
    mov ax,1
    jmp near ptr L18a8
L1684:
    mov bx,[bp-1eh]
    add bx,bx
    mov ax,[bx+corner_dx]
    mov [bp-34h],ax
    mov bx,[bp-1eh]
    add bx,bx
    mov ax,[bx+corner_dy]
    mov [bp-32h],ax
    mov bx,[bp-1eh]
    add bx,bx
    mov ax,[bx+corner_dx]
    add [bp-30h],ax
    mov bx,[bp-1eh]
    add bx,bx
    mov ax,[bx+corner_dy]
    add [bp-2eh],ax
    push word ptr [bp-0ah]
    call _continuous_contact
    add sp,2
    mov [bp-4],ax
    cmp word ptr [bp-4],0
    jnz L16f9
    lea ax,[bp-40h]
    push ax
    lea ax,[bp-34h]
    push ax
    lea ax,[bp-3ch]
    push ax
    call _intersect_edges
    add sp,6
    or ax,ax
    jz L1753
    les bx,dword ptr ds:[moving_part]
    mov ax,[bp-40h]
    sub ax,[bp-1ah]
    add es:[bx+P_X],ax
    mov ax,[bp-3eh]
    sub ax,[bp-1ch]
    add es:[bx+P_Y],ax
    jmp short L1767
L16f9:
    mov ax,[bp-38h]
    mov [bp-20h],ax
    mov ax,[bp-2eh]
    sub ax,[bp-32h]
    mov [bp-22h],ax
    mov ax,[bp-30h]
    sub ax,[bp-34h]
    mov [bp-24h],ax
    mov ax,[bp-22h]
    imul word ptr [bp-34h]
    push ax
    mov ax,[bp-24h]
    imul word ptr [bp-32h]
    pop dx
    sub dx,ax
    mov [bp-26h],dx
    xor ax,ax
    sub ax,[bp-24h]
    mov [bp-28h],ax
    cmp word ptr [bp-28h],0
    jz L1753
    mov ax,[bp-22h]
    imul word ptr [bp-20h]
    push ax
    mov ax,[bp-26h]
    pop dx
    sub ax,dx
    cwd
    idiv word ptr [bp-28h]
    mov [bp-3eh],ax
    les bx,dword ptr ds:[moving_part]
    sub ax,[bp-1ch]
    add es:[bx+P_Y],ax
    jmp short L1767
L1753:
    les bx,dword ptr ds:[moving_part]
    mov ax,es:[bx+P_PREV_X]
    mov es:[bx+P_X],ax
    mov ax,es:[bx+P_PREV_Y]
    mov es:[bx+P_Y],ax
L1767:
    push word ptr ds:[moving_part_hi]
    push word ptr ds:[moving_part]
    call _finish_part
    add sp,4
    call _swept_bounds
    les bx,dword ptr ds:[moving_part]
    and word ptr es:[bx+P_FLAGS],-7
    and word ptr es:[bx+P_FLAGS2],0efffh
    mov ax,es:[bx+P_FLAGS2]
    les bx,dword ptr ds:[candidate_part]
    or ax,es:[bx+P_FLAGS2]
    test ah,80h
    jnz L17a2
    test byte ptr es:[bx+P_FLAGS_HI],40h
    jz L17ad
L17a2:
    les bx,dword ptr ds:[moving_part]
    or word ptr es:[bx+P_FLAGS],2
    jmp short L17b6
L17ad:
    les bx,dword ptr ds:[moving_part]
    or word ptr es:[bx+P_FLAGS],4
L17b6:
    mov dx,ds:[moving_part_hi]
    mov ax,ds:[moving_part]
    add ax,P_NEIGHBOR
    mov [bp-2ah],dx
    mov [bp-2ch],ax
    les bx,dword ptr [bp-2ch]
    mov dx,ds:[candidate_part_hi]
    mov ax,ds:[candidate_part]
    mov es:[bx+2],dx
    mov es:[bx],ax
    mov ax,[bp-0ah]
    mov es:[bx+HIT_ANGLE],ax
    mov ax,[bp-6]
    dec ax
    mov es:[bx+HIT_EDGE],ax
    push word ptr [bp-2ah]
    push bx
    mov ax,ds:[moving_mid_x]
    sub ax,[bp-0eh]
    push ax
    lea ax,[bp-34h]
    push ax
    call _classify_edge
    add sp,8
    mov word ptr [bp-2],1
L1801:
    inc word ptr [bp-8]
    les bx,dword ptr ds:[moving_part]
    mov ax,es:[bx+P_VERTEX_COUNT]
    cmp ax,[bp-8]
    jnl L1816
    xor si,si
    jmp short L1834
L1816:
    mov ax,[si+4]
    mov [bp-0ch],ax
    les bx,dword ptr ds:[moving_part]
    mov ax,es:[bx+P_VERTEX_COUNT]
    cmp ax,[bp-8]
    jnz L1831
    mov si,es:[bx+P_STORAGE]
    jmp short L1834
L1831:
    add si,6
L1834:
    or si,si
    jz L183b
    jmp near ptr L15b0
L183b:
    inc word ptr [bp-6]
    les bx,dword ptr ds:[candidate_part]
    mov ax,es:[bx+P_VERTEX_COUNT]
    cmp ax,[bp-6]
    jnl L1853
    mov word ptr [bp-42h],0
    jmp short L189c
L1853:
    add word ptr [bp-42h],6
    mov ax,[bp-10h]
    mov [bp-0eh],ax
    mov ax,[bp-16h]
    mov [bp-14h],ax
    mov bx,[bp-42h]
    mov ax,[bx+4]
    mov [bp-0ah],ax
    les bx,dword ptr ds:[candidate_part]
    mov ax,es:[bx+P_VERTEX_COUNT]
    cmp ax,[bp-6]
    jnz L1885
    mov ax,[bp-12h]
    mov [bp-10h],ax
    mov ax,[bp-18h]
    jmp short L1899
L1885:
    mov bx,[bp-42h]
    mov ax,[bx+6]
    add ax,ds:[other_left]
    mov [bp-10h],ax
    mov ax,[bx+8]
    add ax,ds:[other_top]
L1899:
    mov [bp-16h],ax
L189c:
    cmp word ptr [bp-42h],0
    jz L18a5
    jmp near ptr L1577
L18a5:
    mov ax,[bp-2]
L18a8:
    pop di
    pop si
    leave
    ret
_test_candidate_edges endp

; 18AC. Reverse the roles and flip the contact normal by half a turn.
_test_moving_edges proc far
    push bp
    mov bp,sp
    sub sp,40h
    push si
    push di
    mov word ptr [bp-2],0
    mov word ptr [bp-6],1
    les bx,dword ptr ds:[moving_part]
    mov ax,es:[bx+P_STORAGE]
    mov [bp-40h],ax
    mov bx,[bp-40h]
    mov ax,[bx]
    add ax,ds:[moving_left]
    mov [bp-0eh],ax
    mov [bp-12h],ax
    mov ax,[bx+2]
    add ax,ds:[moving_top]
    mov [bp-14h],ax
    mov [bp-18h],ax
    mov ax,[bx+6]
    add ax,ds:[moving_left]
    mov [bp-10h],ax
    mov ax,[bx+8]
    add ax,ds:[moving_top]
    mov [bp-16h],ax
    mov ax,[bx+4]
    mov [bp-0ah],ax
    jmp near ptr L1c5b
L1903:
    mov ax,[bp-0ah]
    add ax,8000h
    push ax
    call _angle_quadrant
    add sp,2
    mov [bp-20h],ax
    mov ax,ds:[travel_direction]
    add ax,8000h
    sub ax,[bp-0ah]
    add ax,4000h
    mov di,ax
    or di,di
    jg L1929
    jmp near ptr L1bfa
L1929:
    les bx,dword ptr ds:[candidate_part]
    mov si,es:[bx+P_STORAGE]
    mov ax,[si+4]
    mov [bp-0ch],ax
    add si,6
    mov word ptr [bp-8],1
    jmp near ptr L1bf3
L1943:
    mov ax,[bp-0ch]
    sub ax,[bp-0ah]
    add ax,8000h
    mov di,ax
    or di,di
    jnl L195b
    cmp di,8000h
    jz L195b
    jmp near ptr L1bc0
L195b:
    mov ax,[si+4]
    sub ax,[bp-0ah]
    add ax,8000h
    mov di,ax
    or di,di
    jng L196d
    jmp near ptr L1bc0
L196d:
    cmp word ptr ds:[travel_x],0
    jnz L197e
    cmp word ptr ds:[travel_y],0
    jnz L197e
    jmp near ptr L1bc0
L197e:
    les bx,dword ptr ds:[candidate_part]
    mov ax,es:[bx+P_X]
    add ax,[si]
    sub ax,[bp-0eh]
    mov [bp-36h],ax
    mov [bp-1ah],ax
    mov ax,es:[bx+P_Y]
    add ax,[si+2]
    sub ax,[bp-14h]
    mov [bp-34h],ax
    mov [bp-1ch],ax
    mov ax,[bp-36h]
    add ax,ds:[travel_x]
    mov [bp-3ah],ax
    mov ax,[bp-34h]
    add ax,ds:[travel_y]
    mov [bp-38h],ax
    mov word ptr [bp-32h],0
    mov word ptr [bp-30h],0
    mov ax,[bp-10h]
    sub ax,[bp-0eh]
    mov [bp-2eh],ax
    mov ax,[bp-16h]
    sub ax,[bp-14h]
    mov [bp-2ch],ax
    lea ax,[bp-32h]
    push ax
    call _adjust_edge
    add sp,2
    lea ax,[bp-3eh]
    push ax
    lea ax,[bp-32h]
    push ax
    lea ax,[bp-3ah]
    push ax
    call _intersect_edges
    add sp,6
    or ax,ax
    jnz L19f8
    jmp near ptr L1bc0
L19f8:
    mov ax,[bp-3ch]
    cmp ax,[bp-2ch]
    jnz L1a0b
    mov ax,[bp-3eh]
    cmp ax,[bp-2eh]
    jnz L1a0b
    jmp near ptr L1bc0
L1a0b:
    cmp word ptr [bp+6],0
    jz L1a17
    mov ax,1
    jmp near ptr L1c67
L1a17:
    mov bx,[bp-20h]
    add bx,bx
    xor ax,ax
    sub ax,[bx+corner_dx]
    mov [bp-32h],ax
    mov bx,[bp-20h]
    add bx,bx
    xor ax,ax
    sub ax,[bx+corner_dy]
    mov [bp-30h],ax
    mov bx,[bp-20h]
    add bx,bx
    xor ax,ax
    sub ax,[bx+corner_dx]
    add [bp-2eh],ax
    mov bx,[bp-20h]
    add bx,bx
    xor ax,ax
    sub ax,[bx+corner_dy]
    add [bp-2ch],ax
    mov ax,[bp-0ah]
    add ax,8000h
    push ax
    call _continuous_contact
    add sp,2
    mov [bp-4],ax
    cmp word ptr [bp-4],0
    jnz L1a98
    lea ax,[bp-3eh]
    push ax
    lea ax,[bp-32h]
    push ax
    lea ax,[bp-3ah]
    push ax
    call _intersect_edges
    add sp,6
    or ax,ax
    jz L1af2
    les bx,dword ptr ds:[moving_part]
    mov ax,[bp-3eh]
    sub ax,[bp-1ah]
    sub es:[bx+P_X],ax
    mov ax,[bp-3ch]
    sub ax,[bp-1ch]
    sub es:[bx+P_Y],ax
    jmp short L1b06
L1a98:
    mov ax,[bp-36h]
    mov [bp-22h],ax
    mov ax,[bp-2ch]
    sub ax,[bp-30h]
    mov [bp-24h],ax
    mov ax,[bp-2eh]
    sub ax,[bp-32h]
    mov [bp-26h],ax
    mov ax,[bp-24h]
    imul word ptr [bp-32h]
    push ax
    mov ax,[bp-26h]
    imul word ptr [bp-30h]
    pop dx
    sub dx,ax
    mov [bp-28h],dx
    xor ax,ax
    sub ax,[bp-26h]
    mov [bp-2ah],ax
    cmp word ptr [bp-2ah],0
    jz L1af2
    mov ax,[bp-24h]
    imul word ptr [bp-22h]
    push ax
    mov ax,[bp-28h]
    pop dx
    sub ax,dx
    cwd
    idiv word ptr [bp-2ah]
    mov [bp-3ch],ax
    les bx,dword ptr ds:[moving_part]
    sub ax,[bp-1ch]
    sub es:[bx+P_Y],ax
    jmp short L1b06
L1af2:
    les bx,dword ptr ds:[moving_part]
    mov ax,es:[bx+P_PREV_X]
    mov es:[bx+P_X],ax
    mov ax,es:[bx+P_PREV_Y]
    mov es:[bx+P_Y],ax
L1b06:
    mov ax,ds:[moving_mid_x]
    sub ax,[bp-0eh]
    mov [bp-1eh],ax
    push word ptr ds:[moving_part_hi]
    push word ptr ds:[moving_part]
    call _finish_part
    add sp,4
    call _swept_bounds
    les bx,dword ptr ds:[moving_part]
    and word ptr es:[bx+P_FLAGS],-7
    or word ptr es:[bx+P_FLAGS2],1000h
    mov ax,es:[bx+P_FLAGS2]
    les bx,dword ptr ds:[candidate_part]
    or ax,es:[bx+P_FLAGS2]
    test ah,80h
    jnz L1b4a
    test byte ptr es:[bx+P_FLAGS_HI],40h
    jz L1b55
L1b4a:
    les bx,dword ptr ds:[moving_part]
    or word ptr es:[bx+P_FLAGS],2
    jmp short L1b5e
L1b55:
    les bx,dword ptr ds:[moving_part]
    or word ptr es:[bx+P_FLAGS],4
L1b5e:
    les bx,dword ptr ds:[moving_part]
    mov dx,ds:[candidate_part_hi]
    mov ax,ds:[candidate_part]
    mov es:[bx+P_NEIGHBOR_HI],dx
    mov es:[bx+P_NEIGHBOR],ax
    mov ax,[bp-0ah]
    add ax,8000h
    mov es:[bx+P_IMPACT_ANGLE],ax
    mov ax,[bp-0eh]
    cmp ax,[bp-10h]
    jng L1b90
    mov ax,[bp-1eh]
    cmp ax,[bp-3eh]
    jng L1b98
    jmp short L1ba4
L1b90:
    mov ax,[bp-1eh]
    cmp ax,[bp-3eh]
    jng L1ba4
L1b98:
    les bx,dword ptr ds:[moving_part]
    mov byte ptr es:[bx+P_CONTACT_FLAGS_HI],1
    jmp short L1bae
L1ba4:
    les bx,dword ptr ds:[moving_part]
    mov byte ptr es:[bx+P_CONTACT_FLAGS],1
L1bae:
    les bx,dword ptr ds:[moving_part]
    mov ax,[bp-8]
    dec ax
    mov es:[bx+P_EDGE],ax
    mov word ptr [bp-2],1
L1bc0:
    inc word ptr [bp-8]
    les bx,dword ptr ds:[candidate_part]
    mov ax,es:[bx+P_VERTEX_COUNT]
    cmp ax,[bp-8]
    jnl L1bd5
    xor si,si
    jmp short L1bf3
L1bd5:
    mov ax,[si+4]
    mov [bp-0ch],ax
    les bx,dword ptr ds:[candidate_part]
    mov ax,es:[bx+P_VERTEX_COUNT]
    cmp ax,[bp-8]
    jnz L1bf0
    mov si,es:[bx+P_STORAGE]
    jmp short L1bf3
L1bf0:
    add si,6
L1bf3:
    or si,si
    jz L1bfa
    jmp near ptr L1943
L1bfa:
    inc word ptr [bp-6]
    les bx,dword ptr ds:[moving_part]
    mov ax,es:[bx+P_VERTEX_COUNT]
    cmp ax,[bp-6]
    jnl L1c12
    mov word ptr [bp-40h],0
    jmp short L1c5b
L1c12:
    add word ptr [bp-40h],6
    mov ax,[bp-10h]
    mov [bp-0eh],ax
    mov ax,[bp-16h]
    mov [bp-14h],ax
    mov bx,[bp-40h]
    mov ax,[bx+4]
    mov [bp-0ah],ax
    les bx,dword ptr ds:[moving_part]
    mov ax,es:[bx+P_VERTEX_COUNT]
    cmp ax,[bp-6]
    jnz L1c44
    mov ax,[bp-12h]
    mov [bp-10h],ax
    mov ax,[bp-18h]
    jmp short L1c58
L1c44:
    mov bx,[bp-40h]
    mov ax,[bx+6]
    add ax,ds:[moving_left]
    mov [bp-10h],ax
    mov ax,[bx+8]
    add ax,ds:[moving_top]
L1c58:
    mov [bp-16h],ax
L1c5b:
    cmp word ptr [bp-40h],0
    jz L1c64
    jmp near ptr L1903
L1c64:
    mov ax,[bp-2]
L1c67:
    pop di
    pop si
    leave
    ret
_test_moving_edges endp

; 1C6B. Dispatch updates in passes. Forces, motion, container contents
; and contact responses have distinct traversal orders.
_step_machine proc far
    push bp
    mov bp,sp
    sub sp,8
    push si
    push di
    mov dx,ds:[_head_a_hi]
    mov ax,ds:[_head_a]
    jmp short L1c8c
L1c7c:
    les bx,dword ptr [bp-6]
    and word ptr es:[bx+P_FLAGS2],0f9bfh
    mov dx,es:[bx+2]
    mov ax,es:[bx]
L1c8c:
    mov [bp-4],dx
    mov [bp-6],ax
    mov ax,[bp-6]
    or ax,[bp-4]
    jnz L1c7c
    mov ax,ds:[_pool_active]
    jmp short L1ccf
L1c9f:
    mov bx,[bp-8]
    mov dx,[bx+4]
    mov ax,[bx+2]
    mov [bp-4],dx
    mov [bp-6],ax
    les bx,dword ptr [bp-6]
    test byte ptr es:[bx+P_FLAGS2],40h
    jnz L1cca
    push dx
    push ax
    mov bx,es:[bx+P_TYPE]
    add bx,bx
    mov bx,[bx+_part_types]
    call dword ptr [bx+4]
    add sp,4
L1cca:
    mov bx,[bp-8]
    mov ax,[bx]
L1ccf:
    mov [bp-8],ax
    cmp word ptr [bp-8],0
    jnz L1c9f
    call _recycle_forces
    mov dx,ds:[_head_a_hi]
    mov ax,ds:[_head_a]
    jmp short L1d1b
L1ce6:
    les bx,dword ptr [bp-6]
    mov ax,es:[bx+P_FLAGS2]
    mov [bp-2],ax
    test byte ptr [bp-1],8
    jz L1d11
    test word ptr [bp-2],2040h
    jnz L1d11
    push word ptr [bp-4]
    push bx
    mov bx,es:[bx+P_TYPE]
    add bx,bx
    mov bx,[bx+_part_types]
    call dword ptr [bx+4]
    add sp,4
L1d11:
    les bx,dword ptr [bp-6]
    mov dx,es:[bx+2]
    mov ax,es:[bx]
L1d1b:
    mov [bp-4],dx
    mov [bp-6],ax
    mov ax,[bp-6]
    or ax,[bp-4]
    jnz L1ce6
    mov dx,ds:[_head_a_hi]
    mov ax,ds:[_head_a]
    jmp short L1d6c
L1d32:
    les bx,dword ptr [bp-6]
    cmp word ptr es:[bx+P_TYPE],0eh
    jz L1d43
    cmp word ptr es:[bx+P_TYPE],56h
    jnz L1d62
L1d43:
    les bx,dword ptr [bp-6]
    test word ptr es:[bx+P_FLAGS2],2040h
    jnz L1d62
    push word ptr [bp-4]
    push bx
    mov bx,es:[bx+P_TYPE]
    add bx,bx
    mov bx,[bx+_part_types]
    call dword ptr [bx+4]
    add sp,4
L1d62:
    les bx,dword ptr [bp-6]
    mov dx,es:[bx+2]
    mov ax,es:[bx]
L1d6c:
    mov [bp-4],dx
    mov [bp-6],ax
    mov ax,[bp-6]
    or ax,[bp-4]
    jnz L1d32
    mov dx,ds:[_head_a_hi]
    mov ax,ds:[_head_a]
    jmp short L1db2
L1d83:
    les bx,dword ptr [bp-6]
    mov ax,es:[bx+P_FLAGS2]
    mov [bp-2],ax
    test word ptr [bp-2],2840h
    jnz L1da8
    push word ptr [bp-4]
    push bx
    mov bx,es:[bx+P_TYPE]
    add bx,bx
    mov bx,[bx+_part_types]
    call dword ptr [bx+4]
    add sp,4
L1da8:
    les bx,dword ptr [bp-6]
    mov dx,es:[bx+2]
    mov ax,es:[bx]
L1db2:
    mov [bp-4],dx
    mov [bp-6],ax
    mov ax,[bp-6]
    or ax,[bp-4]
    jnz L1d83
    mov dx,ds:[_head_b_hi]
    mov ax,ds:[_head_b]
    jmp short L1df1
L1dc9:
    les bx,dword ptr [bp-6]
    cmp word ptr es:[bx+P_TYPE],3eh
    jnz L1de7
    push word ptr [bp-4]
    push bx
    mov bx,es:[bx+P_TYPE]
    add bx,bx
    mov bx,[bx+_part_types]
    call dword ptr [bx+4]
    add sp,4
L1de7:
    les bx,dword ptr [bp-6]
    mov dx,es:[bx+2]
    mov ax,es:[bx]
L1df1:
    mov [bp-4],dx
    mov [bp-6],ax
    mov ax,[bp-6]
    or ax,[bp-4]
    jnz L1dc9
    mov dx,ds:[_head_b_hi]
    mov ax,ds:[_head_b]
    jmp short L1e39
accelerate_part:
    les bx,dword ptr [bp-6]
    test byte ptr es:[bx+P_FLAGS2_HI],20h
    jnz L1e25
    test byte ptr es:[bx+P_FLAGS3_HI],40h
    jnz L1e25
    push word ptr [bp-4]
    push bx
    link_call _apply_acceleration
    add sp,4
L1e25:
    les bx,dword ptr [bp-6]
    and word ptr es:[bx+P_FLAGS],-49h
    and word ptr es:[bx+P_FLAGS3],-11h
    mov dx,es:[bx+2]
    mov ax,es:[bx]
L1e39:
    mov [bp-4],dx
    mov [bp-6],ax
    mov ax,[bp-6]
    or ax,[bp-4]
    jnz accelerate_part
    mov dx,ds:[_head_b_hi]
    mov ax,ds:[_head_b]
    jmp short L1e85
L1e50:
    les bx,dword ptr [bp-6]
    cmp word ptr es:[bx+P_TYPE],11h
    jz L1e7b
    cmp word ptr es:[bx+P_TYPE],6ch
    jz L1e7b
    test byte ptr es:[bx+P_FLAGS2_HI],20h
    jnz L1e7b
    test byte ptr es:[bx+P_FLAGS3_HI],40h
    jnz L1e7b
    push word ptr [bp-4]
    push bx
    link_call _move_part
    add sp,4
L1e7b:
    les bx,dword ptr [bp-6]
    mov dx,es:[bx+2]
    mov ax,es:[bx]
L1e85:
    mov [bp-4],dx
    mov [bp-6],ax
    mov ax,[bp-6]
    or ax,[bp-4]
    jnz L1e50
    mov dx,ds:[_head_b_hi]
    mov ax,ds:[_head_b]
    jmp short L1ef3
L1e9c:
    les bx,dword ptr [bp-6]
    cmp word ptr es:[bx+P_TYPE],11h
    jz L1ead
    cmp word ptr es:[bx+P_TYPE],6ch
    jnz L1ee9
L1ead:
    les bx,dword ptr [bp-6]
    test byte ptr es:[bx+P_FLAGS2_HI],20h
    jnz L1ee9
    test byte ptr es:[bx+P_FLAGS3_HI],40h
    jnz L1ee9
    mov bx,es:[bx+P_TYPE]
    add bx,bx
    mov bx,[bx+_part_types]
    mov ax,[bx+38h]
    mov bx,[bp-6]
    mov es:[bx+P_MASS],ax
    push word ptr [bp-4]
    push bx
    call _collect_contents
    push word ptr [bp-4]
    push word ptr [bp-6]
    call _accumulate_mass
    add sp,8
L1ee9:
    les bx,dword ptr [bp-6]
    mov dx,es:[bx+2]
    mov ax,es:[bx]
L1ef3:
    mov [bp-4],dx
    mov [bp-6],ax
    mov ax,[bp-6]
    or ax,[bp-4]
    jnz L1e9c
    mov dx,ds:[_head_b_hi]
    mov ax,ds:[_head_b]
    jmp short L1f4d
L1f0a:
    les bx,dword ptr [bp-6]
    cmp word ptr es:[bx+P_TYPE],11h
    jz L1f1b
    cmp word ptr es:[bx+P_TYPE],6ch
    jnz L1f43
L1f1b:
    les bx,dword ptr [bp-6]
    test byte ptr es:[bx+P_FLAGS2_HI],20h
    jnz L1f43
    test byte ptr es:[bx+P_FLAGS3_HI],40h
    jnz L1f43
    push word ptr [bp-4]
    push bx
    call _collect_contents
    push word ptr [bp-4]
    push word ptr [bp-6]
    link_call _move_part
    add sp,8
L1f43:
    les bx,dword ptr [bp-6]
    mov dx,es:[bx+2]
    mov ax,es:[bx]
L1f4d:
    mov [bp-4],dx
    mov [bp-6],ax
    mov ax,[bp-6]
    or ax,[bp-4]
    jnz L1f0a
    mov dx,ds:[_head_b_hi]
    mov ax,ds:[_head_b]
    jmp short L1fa7
L1f64:
    les bx,dword ptr [bp-6]
    cmp word ptr es:[bx+P_TYPE],11h
    jz L1f75
    cmp word ptr es:[bx+P_TYPE],6ch
    jnz L1f9d
L1f75:
    les bx,dword ptr [bp-6]
    test byte ptr es:[bx+P_FLAGS2_HI],20h
    jnz L1f9d
    test byte ptr es:[bx+P_FLAGS3_HI],40h
    jnz L1f9d
    push word ptr [bp-4]
    push bx
    call _collect_contents
    push word ptr [bp-4]
    push word ptr [bp-6]
    call _move_contents
    add sp,8
L1f9d:
    les bx,dword ptr [bp-6]
    mov dx,es:[bx+2]
    mov ax,es:[bx]
L1fa7:
    mov [bp-4],dx
    mov [bp-6],ax
    mov ax,[bp-6]
    or ax,[bp-4]
    jnz L1f64
    mov dx,ds:[_head_b_hi]
    mov ax,ds:[_head_b]
    jmp short L1fde
handle_collision:
    les bx,dword ptr [bp-6]
    test byte ptr es:[bx+P_FLAGS],8
    jnz L1fd4
    push word ptr [bp-4]
    push bx
    link_call _respond_to_contact
    add sp,4
L1fd4:
    les bx,dword ptr [bp-6]
    mov dx,es:[bx+2]
    mov ax,es:[bx]
L1fde:
    mov [bp-4],dx
    mov [bp-6],ax
    mov ax,[bp-6]
    or ax,[bp-4]
    jnz handle_collision
    mov dx,ds:[_head_a_hi]
    mov ax,ds:[_head_a]
    jmp short L202c
L1ff5:
    les bx,dword ptr [bp-6]
    cmp word ptr es:[bx+P_TYPE],5bh
    jz L2014
    cmp word ptr es:[bx+P_TYPE],5ch
    jz L2014
    cmp word ptr es:[bx+P_TYPE],5dh
    jz L2014
    cmp word ptr es:[bx+P_TYPE],5fh
    jnz L2022
L2014:
    push word ptr [bp-4]
    push word ptr [bp-6]
    call _check_laser
    add sp,4
L2022:
    les bx,dword ptr [bp-6]
    mov dx,es:[bx+2]
    mov ax,es:[bx]
L202c:
    mov [bp-4],dx
    mov [bp-6],ax
    mov ax,[bp-6]
    or ax,[bp-4]
    jnz L1ff5
    push 3000h
    call _first_candidate
    add sp,2
    jmp near ptr L20fe
L2048:
    les bx,dword ptr [bp-6]
    test byte ptr es:[bx+P_FLAGS2_HI],20h
    jz L2055
    jmp near ptr L20ed
L2055:
    test byte ptr es:[bx+P_FLAGS3_HI],10h
    jz L205f
    jmp near ptr L20ed
L205f:
    test byte ptr es:[bx+P_FLAGS3_HI],40h
    jz L2069
    jmp near ptr L20ed
L2069:
    mov ax,es:[bx+P_X]
    cmp ax,es:[bx+P_OLD_X]
    jnz L2087
    mov ax,es:[bx+P_Y]
    cmp ax,es:[bx+P_OLD_Y]
    jnz L2087
    mov ax,es:[bx+P_FRAME]
    cmp ax,es:[bx+P_OLD_FRAME]
    jz L2097
L2087:
    push word ptr [bp-4]
    push word ptr [bp-6]
    call _mark_moving_part
    add sp,4
    jmp short L20ed
L2097:
    les bx,dword ptr [bp-6]
    mov ax,es:[bx+P_X]
    cmp ax,es:[bx+P_PREV_X]
    jnz L20b8
    mov ax,es:[bx+P_Y]
    cmp ax,es:[bx+P_PREV_Y]
    jnz L20b8
    mov ax,es:[bx+P_FRAME]
    cmp ax,es:[bx+P_PREV_FRAME]
    jz L20ed
L20b8:
    xor di,di
    jmp short L20e8
L20bc:
    mov ax,di
    add ax,ax
    les bx,dword ptr [bp-6]
    add bx,ax
    mov ax,es:[bx+P_ROPE]
    mov si,ax
    or ax,ax
    jz L20e7
    mov dx,[si+30h]
    mov ax,[si+2eh]
    mov [si+20h],dx
    mov [si+1eh],ax
    mov dx,[si+34h]
    mov ax,[si+32h]
    mov [si+24h],dx
    mov [si+22h],ax
L20e7:
    inc di
L20e8:
    cmp di,2
    jl L20bc
L20ed:
    push 1000h
    push word ptr [bp-4]
    push word ptr [bp-6]
    call _next_candidate
    add sp,6
L20fe:
    mov [bp-4],dx
    mov [bp-6],ax
    mov ax,[bp-6]
    or ax,[bp-4]
    jz L210f
    jmp near ptr L2048
L210f:
    pop di
    pop si
    leave
    ret
_step_machine endp

; 2113. Save the initial position and contact before moving. Recheck
; collisions after a recursive move or rope constraint.
_move_part proc far
    push bp
    mov bp,sp
    sub sp,26h
    push si
    push di
    les bx,dword ptr [bp+6]
    or word ptr es:[bx+P_FLAGS],40h
    test byte ptr es:[bx+P_FLAGS2_HI],20h
    jz L212d
    jmp near ptr L234f
L212d:
    test byte ptr es:[bx+P_FLAGS3_HI],40h
    jz L2137
    jmp near ptr L234f
L2137:
    cmp word ptr es:[bx+P_TYPE],3eh
    jz L2167
    push word ptr [bp+8]
    push bx
    call _rolling_frames
    add sp,4
    or ax,ax
    jnz L2167
    push word ptr [bp+8]
    push word ptr [bp+6]
    les bx,dword ptr [bp+6]
    mov bx,es:[bx+P_TYPE]
    add bx,bx
    mov bx,[bx+_part_types]
    call dword ptr [bx+4]
    add sp,4
L2167:
    lea ax,[bp-10h]
    push ss
    push ax
    mov ax,[bp+6]
    add ax,P_FIXED_X
    push word ptr [bp+8]
    push ax
    mov cx,8
    call f_scopy@
    les bx,dword ptr [bp+6]
    mov ax,es:[bx+P_FLAGS]
    mov [bp-4],ax
    mov ax,es:[bx+P_FLAGS3]
    mov [bp-6],ax
    lea ax,[bp-1ah]
    push ss
    push ax
    mov ax,[bp+6]
    add ax,P_NEIGHBOR
    push word ptr [bp+8]
    push ax
    mov cx,0ah
    call f_scopy@
    push word ptr [bp+8]
    push word ptr [bp+6]
    link_call _integrate_position
    add sp,4
    les bx,dword ptr [bp+6]
    and word ptr es:[bx+P_FLAGS],-10h
    push word ptr [bp+8]
    push bx
    link_call _resolve_motion
    add sp,4
    or ax,ax
    jnz L21cf
    jmp near ptr check_rope
L21cf:
    les bx,dword ptr [bp+6]
    mov dx,es:[bx+P_NEIGHBOR_HI]
    mov ax,es:[bx+P_NEIGHBOR]
    mov [bp-24h],dx
    mov [bp-26h],ax
    les bx,dword ptr [bp-26h]
    test byte ptr es:[bx+P_FLAGS_HI],10h
    jnz L21ef
    jmp near ptr check_rope
L21ef:
    test byte ptr es:[bx+P_FLAGS],40h
    jz L21f9
    jmp near ptr check_rope
L21f9:
    cmp word ptr es:[bx+P_TYPE],11h
    jnz L2203
    jmp near ptr check_rope
L2203:
    cmp word ptr es:[bx+P_TYPE],6ch
    jnz L220d
    jmp near ptr check_rope
L220d:
    les bx,dword ptr [bp+6]
    mov ax,[bp-10h]
    mov es:[bx+P_FIXED_X],ax
    mov ax,[bp-0eh]
    mov es:[bx+P_FIXED_X_HI],ax
    mov ax,[bp-0ch]
    mov es:[bx+P_FIXED_Y],ax
    mov ax,[bp-0ah]
    mov es:[bx+P_FIXED_Y_HI],ax
    mov ax,[bp-4]
    mov es:[bx+P_FLAGS],ax
    mov ax,[bp-6]
    mov es:[bx+P_FLAGS3],ax
    lea si,[bp-1ah]
    mov ax,ss
    mov di,[bp+6]
    add di,9ah
    push ds
    mov ds,ax
    mov cx,5
    rep movsw
    pop ds
    mov dx,es:[bx+P_PREV_Y]
    mov ax,es:[bx+P_PREV_X]
    mov es:[bx+P_Y],dx
    mov es:[bx+P_X],ax
    mov dx,es:[bx+P_PREV_DRAW_Y]
    mov ax,es:[bx+P_PREV_DRAW_X]
    mov es:[bx+P_DRAW_Y],dx
    mov es:[bx+P_DRAW_X],ax
    push word ptr [bp-24h]
    push word ptr [bp-26h]
    call _move_part
    add sp,4
    push word ptr [bp+8]
    push word ptr [bp+6]
    link_call _integrate_position
    add sp,4
    les bx,dword ptr [bp+6]
    and word ptr es:[bx+P_FLAGS],-10h
    push word ptr [bp+8]
    push bx
    link_call _resolve_motion
    add sp,4
check_rope:
    les bx,dword ptr [bp+6]
    cmp word ptr es:[bx+P_ROPE],0
    jnz L22ab
    jmp near ptr L234f
L22ab:
    push word ptr [bp+8]
    push bx
    call _constrain_rope
    add sp,4
    mov [bp-2],ax
    cmp word ptr [bp-2],0
    jz L22d4
    les bx,dword ptr [bp+6]
    and word ptr es:[bx+P_FLAGS],-10h
    mov word ptr [bp-1ch],0
    mov word ptr [bp-1eh],0
    jmp short recheck_contact
L22d4:
    mov dx,[bp+8]
    mov ax,[bp+6]
    add ax,P_NEIGHBOR
    mov [bp-1ch],dx
    mov [bp-1eh],ax
    les bx,dword ptr [bp-1eh]
    mov dx,es:[bx+2]
    mov ax,es:[bx]
    mov [bp-20h],dx
    mov [bp-22h],ax
    mov al,es:[bx+HIT_SIDE_A]
    mov [bp-7],al
    mov al,es:[bx+HIT_SIDE_B]
    mov [bp-8],al
    mov word ptr es:[bx+2],0
    mov word ptr es:[bx],0
recheck_contact:
    push word ptr [bp+8]
    push word ptr [bp+6]
    link_call _resolve_motion
    add sp,4
    mov ax,[bp-1eh]
    or ax,[bp-1ch]
    jz L234f
    les bx,dword ptr [bp-1eh]
    mov ax,es:[bx]
    or ax,es:[bx+2]
    jnz L234f
    cmp word ptr [bp-2],0
    jnz L234f
    mov dx,[bp-20h]
    mov ax,[bp-22h]
    mov es:[bx+2],dx
    mov es:[bx],ax
    mov al,[bp-7]
    mov es:[bx+HIT_SIDE_A],al
    mov al,[bp-8]
    mov es:[bx+HIT_SIDE_B],al
L234f:
    pop di
    pop si
    leave
    ret
_move_part endp

; 2353. Resolve the neighbor first, then dispatch by contact flags.
_respond_to_contact proc far
    push bp
    mov bp,sp
    sub sp,4
    les bx,dword ptr [bp+6]
    or word ptr es:[bx+P_FLAGS],8
    test byte ptr es:[bx+P_FLAGS],4
    jz L238b
    mov dx,es:[bx+P_NEIGHBOR_HI]
    mov ax,es:[bx+P_NEIGHBOR]
    mov [bp-2],dx
    mov [bp-4],ax
    les bx,dword ptr [bp-4]
    test byte ptr es:[bx+P_FLAGS],8
    jnz L238b
    push dx
    push ax
    call _respond_to_contact
    add sp,4
L238b:
    les bx,dword ptr [bp+6]
    test byte ptr es:[bx+P_FLAGS3_HI],40h
    jz L23a8
    dec word ptr es:[bx+P_SPAN_B]
    jz L239f
    jmp near ptr L249f
L239f:
    and word ptr es:[bx+P_FLAGS3],0bfffh
    jmp near ptr L249f
L23a8:
    les bx,dword ptr [bp+6]
    test byte ptr es:[bx+P_FLAGS2_HI],20h
    jz L23b5
    jmp near ptr L246c
L23b5:
    test byte ptr es:[bx+P_FLAGS],6
    jz L23f0
    cmp word ptr es:[bx+P_TYPE],36h
    jz L23d8
    cmp word ptr es:[bx+P_TYPE],6dh
    jz L23d8
    cmp word ptr es:[bx+P_TYPE],3bh
    jz L23d8
    cmp word ptr es:[bx+P_TYPE],21h
    jnz L23f0
L23d8:
    push word ptr [bp+8]
    push word ptr [bp+6]
    les bx,dword ptr [bp+6]
    mov bx,es:[bx+P_TYPE]
    add bx,bx
    mov bx,[bx+_part_types]
    call dword ptr [bx]
    add sp,4
L23f0:
    les bx,dword ptr [bp+6]
    test byte ptr es:[bx+P_FLAGS],2
    jz L2438
    push word ptr [bp+8]
    push bx
    les bx,dword ptr es:[bx+P_NEIGHBOR]
    mov bx,es:[bx+P_TYPE]
    add bx,bx
    mov bx,[bx+_part_types]
    call dword ptr [bx]
    add sp,4
    or ax,ax
    jz L246c
    les bx,dword ptr [bp+6]
    test byte ptr es:[bx+P_FLAGS],1
    jz L242b
    push word ptr [bp+8]
    push bx
    link_call _slide_contact
    jmp short L2469
L242b:
    push word ptr [bp+8]
    push word ptr [bp+6]
    link_call _bounce_contact
    jmp short L2469
L2438:
    les bx,dword ptr [bp+6]
    test byte ptr es:[bx+P_FLAGS],4
    jz L246c
    push word ptr [bp+8]
    push bx
    les bx,dword ptr es:[bx+P_NEIGHBOR]
    mov bx,es:[bx+P_TYPE]
    add bx,bx
    mov bx,[bx+_part_types]
    call dword ptr [bx]
    add sp,4
    or ax,ax
    jz L246c
    push word ptr [bp+8]
    push word ptr [bp+6]
    link_call _collide_pair
L2469:
    add sp,4
L246c:
    les bx,dword ptr [bp+6]
    test byte ptr es:[bx+P_FLAGS3_HI],40h
    jnz L249f
    push word ptr [bp+8]
    push bx
    call _rolling_frames
    add sp,4
    or ax,ax
    jz L249f
    push word ptr [bp+8]
    push word ptr [bp+6]
    les bx,dword ptr [bp+6]
    mov bx,es:[bx+P_TYPE]
    add bx,bx
    mov bx,[bx+_part_types]
    call dword ptr [bx+4]
    add sp,4
L249f:
    leave
    ret
_respond_to_contact endp

; 24A1. Find a goal by far part pointer. Zero denotes no match.
_goal_index proc far
    push bp
    mov bp,sp
    sub sp,4
    push si
    xor cx,cx
    xor si,si
    jmp short read_goal_slot
L24ae:
    inc cx
    mov dx,[bp-2]
    mov ax,[bp-4]
    cmp dx,[bp+8]
    jnz L24bf
    cmp ax,[bp+6]
    jz L24e9
L24bf:
    cmp cx,8
    jnz read_goal_slot
    mov word ptr [bp-2],0
    mov word ptr [bp-4],0
read_goal_slot:
    mov bx,cx
    imul bx,bx,GOAL_SIZE
    mov dx,[bx+goals_hi]
    mov ax,[bx+goals]
    mov [bp-2],dx
    mov [bp-4],ax
    mov ax,[bp-4]
    or ax,[bp-2]
    jnz L24ae
L24e9:
    mov ax,[bp-4]
    or ax,[bp-2]
    jz L24f3
    mov si,cx
L24f3:
    mov ax,si
    pop si
    leave
    ret
_goal_index endp

; 24F8. Reset elapsed goal time at the beginning of a run.
_reset_goal_timer proc far
    push bp
    mov bp,sp
    mov word ptr ds:[goal_ticks],0
    pop bp
    ret
_reset_goal_timer endp

; 2503. Check part counts, target rectangles and frame ranges. Return
; zero for no goals, one for pending and two for satisfied.
_check_goals proc far
    push bp
    mov bp,sp
    sub sp,1eh
    push si
    push di
    mov word ptr [bp-18h],0
    mov word ptr [bp-1ah],0
    cmp word ptr ds:[goals_enabled],0
    jnz L251f
    jmp near ptr no_goals
L251f:
    mov dx,ds:[_head_c_hi]
    mov ax,ds:[_head_c]
    jmp short L2549
L2528:
    push word ptr [bp-14h]
    push word ptr [bp-16h]
    call _goal_index
    add sp,4
    or ax,ax
    jz L253f
    mov ax,1
    jmp near ptr L289e
L253f:
    les bx,dword ptr [bp-16h]
    mov dx,es:[bx+2]
    mov ax,es:[bx]
L2549:
    mov [bp-14h],dx
    mov [bp-16h],ax
    mov ax,[bp-16h]
    or ax,[bp-14h]
    jnz L2528
    mov word ptr [bp-2],1
    xor di,di
    mov dx,ds:[_head_b_hi]
    mov ax,ds:[_head_b]
    mov [bp-14h],dx
    mov [bp-16h],ax
    mov word ptr [bp-4],0
    jmp near ptr L2868
L2573:
    mov word ptr [bp-0eh],0ffffh
    jmp near ptr L2847
check_goal_part:
    cmp word ptr [bp-0eh],-1
    jnz L2590
    push word ptr [bp-14h]
    push word ptr [bp-16h]
    call _goal_index
    add sp,4
    mov si,ax
L2590:
    or si,si
    jnz L2597
    jmp near ptr next_goal_part
L2597:
    mov bx,si
    imul bx,bx,GOAL_SIZE
    mov ax,goals
    add ax,-GOAL_SIZE
    add bx,ax
    les bx,dword ptr [bx]
    mov ax,es:[bx+P_TYPE]
    les bx,dword ptr [bp-16h]
    cmp ax,es:[bx+P_TYPE]
    jz L25b6
    jmp near ptr next_goal_part
L25b6:
    mov bx,si
    imul bx,bx,GOAL_SIZE
    cmp word ptr [bx+goal_count],0
    jz L2617
    cmp word ptr [bp-0eh],-1
    jnz L2617
    mov bx,[bp-16h]
    mov dx,es:[bx+2]
    mov ax,es:[bx]
    mov [bp-18h],dx
    mov [bp-1ah],ax
    mov ax,es:[bx+P_TYPE]
    mov [bp-0eh],ax
    cmp word ptr [bp-4],0
    jnz L25fe
    lea ax,[bp-1eh]
    mov [bp-14h],ss
    mov [bp-16h],ax
    mov dx,ds:[_head_b_hi]
    mov ax,ds:[_head_b]
    mov [bp-1ch],dx
    mov [bp-1eh],ax
    jmp near ptr next_goal_part
L25fe:
    lea ax,[bp-1eh]
    mov [bp-14h],ss
    mov [bp-16h],ax
    mov dx,ds:[_head_a_hi]
    mov ax,ds:[_head_a]
    mov [bp-1ch],dx
    mov [bp-1eh],ax
    jmp near ptr next_goal_part
L2617:
    mov bx,si
    imul bx,bx,GOAL_SIZE
    cmp word ptr [bx+goal_width],0
    jnz L2626
    jmp near ptr check_goal_frame
L2626:
    cmp word ptr [bp-4],0
    jz L262f
    jmp near ptr check_goal_frame
L262f:
    mov bx,si
    imul bx,bx,GOAL_SIZE
    mov ax,[bx+goal_x]
    mov [bp-6],ax
    mov bx,si
    imul bx,bx,GOAL_SIZE
    mov ax,[bx+goal_y]
    mov [bp-8],ax
    mov bx,si
    imul bx,bx,GOAL_SIZE
    mov ax,[bx+goal_x]
    mov bx,si
    imul bx,bx,GOAL_SIZE
    add ax,[bx+goal_width]
    mov [bp-0ah],ax
    mov bx,si
    imul bx,bx,GOAL_SIZE
    mov ax,[bx+goal_y]
    mov bx,si
    imul bx,bx,GOAL_SIZE
    add ax,[bx+goal_height]
    mov [bp-0ch],ax
    les bx,dword ptr [bp-16h]
    mov ax,es:[bx+P_X]
    mov dx,es:[bx+P_DEFAULT_W]
    sar dx,1
    add ax,dx
    mov [bp-10h],ax
    mov ax,es:[bx+P_Y]
    mov dx,es:[bx+P_DEFAULT_H]
    sar dx,1
    add ax,dx
    mov [bp-12h],ax
    mov bx,si
    imul bx,bx,GOAL_SIZE
    cmp word ptr [bx+goal_width],-1
    jnz L2719
    cmp word ptr [bp-10h],0
    jl L26b8
    cmp word ptr [bp-10h],280h
    jg L26b8
    cmp word ptr [bp-12h],190h
    jg L26b8
    cmp word ptr [bp-12h],0
    jnl L26f7
L26b8:
    inc di
    mov bx,si
    imul bx,bx,GOAL_SIZE
    mov ax,goals
    add ax,-10
    add bx,ax
    cmp word ptr [bx],0
    jnz L26da
    mov word ptr [bp-0eh],0ffffh
    mov word ptr [bp-2],2
    xor di,di
    jmp near ptr next_goal_part
L26da:
    mov bx,si
    imul bx,bx,GOAL_SIZE
    cmp [bx+goal_count],di
    jz L26e8
    jmp near ptr next_goal_part
L26e8:
    mov word ptr [bp-0eh],0ffffh
    mov word ptr [bp-2],2
    xor di,di
    jmp near ptr L27eb
L26f7:
    mov bx,si
    imul bx,bx,GOAL_SIZE
    mov ax,goals
    add ax,-10
    add bx,ax
    cmp word ptr [bx],0
    jz L270c
    jmp near ptr next_goal_part
L270c:
    mov word ptr [bp-0eh],0ffffh
    mov word ptr [bp-2],3
    jmp near ptr L2852
L2719:
    mov ax,[bp-10h]
    cmp ax,[bp-6]
    jng L2771
    cmp ax,[bp-0ah]
    jnl L2771
    mov ax,[bp-12h]
    cmp ax,[bp-8]
    jng L2771
    cmp ax,[bp-0ch]
    jnl L2771
    inc di
    mov bx,si
    imul bx,bx,GOAL_SIZE
    mov ax,goals
    add ax,-10
    add bx,ax
    cmp word ptr [bx],0
    jnz L2755
    mov word ptr [bp-0eh],0ffffh
    mov word ptr [bp-2],2
    xor di,di
    jmp near ptr next_goal_part
L2755:
    mov bx,si
    imul bx,bx,GOAL_SIZE
    cmp [bx+goal_count],di
    jz L2763
    jmp near ptr next_goal_part
L2763:
    mov word ptr [bp-0eh],0ffffh
    mov word ptr [bp-2],2
    xor di,di
    jmp short L27eb
L2771:
    mov bx,si
    imul bx,bx,GOAL_SIZE
    mov ax,goals
    add ax,-10
    add bx,ax
    cmp word ptr [bx],0
    jz L2786
    jmp near ptr next_goal_part
L2786:
    mov word ptr [bp-0eh],0ffffh
    mov word ptr [bp-2],3
    jmp near ptr L2852
check_goal_frame:
    les bx,dword ptr [bp-16h]
    mov ax,es:[bx+P_FRAME]
    mov bx,si
    imul bx,bx,GOAL_SIZE
    cmp ax,[bx+goal_first_frame]
    jl L2803
    mov bx,[bp-16h]
    mov bx,si
    imul bx,bx,GOAL_SIZE
    cmp ax,[bx+goal_last_frame]
    jg L2803
    inc di
    mov bx,si
    imul bx,bx,GOAL_SIZE
    mov ax,goals
    add ax,-10
    add bx,ax
    cmp word ptr [bx],0
    jnz L27d4
    mov word ptr [bp-0eh],0ffffh
    mov word ptr [bp-2],2
    xor di,di
    jmp short next_goal_part
L27d4:
    mov bx,si
    imul bx,bx,GOAL_SIZE
    cmp [bx+goal_count],di
    jnz next_goal_part
    mov word ptr [bp-2],2
    xor di,di
    mov word ptr [bp-0eh],0ffffh
L27eb:
    mov dx,[bp-18h]
    mov ax,[bp-1ah]
    mov [bp-14h],dx
    mov [bp-16h],ax
    mov word ptr [bp-18h],0
    mov word ptr [bp-1ah],0
    jmp short L2847
L2803:
    mov bx,si
    imul bx,bx,GOAL_SIZE
    mov ax,goals
    add ax,-10
    add bx,ax
    cmp word ptr [bx],0
    jnz next_goal_part
    mov word ptr [bp-2],3
    xor di,di
    mov word ptr [bp-0eh],0ffffh
    jmp short L2852
next_goal_part:
    les bx,dword ptr [bp-16h]
    mov dx,es:[bx+2]
    mov ax,es:[bx]
    mov [bp-14h],dx
    mov [bp-16h],ax
    or ax,[bp-14h]
    jnz L2847
    mov ax,[bp-1ah]
    or ax,[bp-18h]
    jz L2847
    mov word ptr [bp-2],3
    jmp short L2852
L2847:
    mov ax,[bp-16h]
    or ax,[bp-14h]
    jz L2852
    jmp near ptr check_goal_part
L2852:
    cmp word ptr [bp-2],3
    jz L2878
    mov dx,ds:[_head_a_hi]
    mov ax,ds:[_head_a]
    mov [bp-14h],dx
    mov [bp-16h],ax
    inc word ptr [bp-4]
L2868:
    cmp word ptr [bp-4],2
    jnl L2871
    jmp near ptr L2573
L2871:
    jmp short L2878
no_goals:
    mov word ptr [bp-2],0
L2878:
    cmp word ptr [bp-2],3
    jnz tick_goals
    mov word ptr [bp-2],1
tick_goals:
    inc word ptr ds:[goal_ticks]
    cmp word ptr [bp-2],2
    jnz L289b
    mov ax,ds:[goal_ticks]
    cmp ax,ds:[goal_delay]
    jnl L289b
    mov word ptr [bp-2],1
L289b:
    mov ax,[bp-2]
L289e:
    pop di
    pop si
    leave
    ret
_check_goals endp

MOTION_TEXT ends
end
