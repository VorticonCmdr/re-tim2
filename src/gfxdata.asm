; DS:42A0..58F7. Compression, display drivers, input and image formats.
extrn _video_noop:far, _alloc_pixels:far, _free_pixels:far, _video_395e:far
extrn _read_descriptor:far, _resource_seek:far, _resource_tell:far
extrn _resource_write:far, _write_byte:far, _resource_rewind:far, _close_descriptor:far
extrn _open_output:far, _resource_read:far, _close_output:far
extrn _game_malloc:far, _game_calloc:far, _read_byte:far, _game_free:far
extrn _append_tag:far, _copy_tag:far, _find_tag_char:far

DGROUP group _DATA
_DATA segment word public 'DATA'
assume ds:DGROUP

public _text_color, _text_background, _text_mode, _port_enabled
public _port_left, _port_right, _port_top, _port_bottom
public _fill_style, _fill_color, _pen_color, _color_mask
public _third_page, _game_page, _page_base, _work_page, _draw_page, _video_mode
public _screen_width, _screen_height, _screen_rows, _solid_span, _frame_bytes
public _fast_pixel, _timer_ready, _cursor_ticks, _keyboard_ready, _mouse_ready

gfx_start label byte
zero_to macro address
    db (address - 42a0h - ($ - gfx_start)) dup (0)
endm

    db 0,1,3,7,15,31,63,127,255,0,12 dup (12)
    db 0,1,3,7,15,31,63,127,255,11 dup (0)

; Position prefix codes. Each code covers 2^(8-length) entries of
; the inverse table, one for each possible suffix of the first byte.
position_lengths db 3,3 dup (4),8 dup (5),12 dup (6),24 dup (7),16 dup (8)
prefix_run macro count, stride
    rept count
        db prefix_value
        prefix_value = prefix_value + stride
    endm
endm
position_codes label byte
prefix_value = 0
    prefix_run 1,32
    prefix_run 3,16
    prefix_run 8,8
    prefix_run 12,4
    prefix_run 24,2
    prefix_run 16,1

decode_run macro count, width
    rept count
        db width dup (symbol_index)
        symbol_index = symbol_index + 1
    endm
endm
decode_positions label byte
symbol_index = 0
    decode_run 1,32
    decode_run 3,16
    decode_run 8,8
    decode_run 12,4
    decode_run 24,2
    decode_run 16,1
decode_lengths db 32 dup (3),48 dup (4),64 dup (5),48 dup (6),48 dup (7),16 dup (8)

    zero_to 4550h
_text_color      db 0
_text_background db 0
_text_mode       db 0
_port_enabled    db 0
_port_left       dw 0
_port_right      dw 319
_port_top        dw 0
_port_bottom     dw 199
_fill_style      db 1
_fill_color      db 0
_pen_color       dw 0
_third_page      dw 0
_game_page       dw 0
_page_base       dw 0
_work_page       dw 0
_draw_page       dw 0
    zero_to 456dh
_video_mode      db 0
    zero_to 4571h
_color_mask      db 0
    zero_to 4c3ah
_screen_width    dw 320
_screen_height   dw 200
    dw 0,0
_screen_rows label word
    zero_to 5002h
    dw 1,0

; The video driver replaces these no-op entries when a mode is selected.
    rept 10
        dd _video_noop
    endm
_solid_span label dword
    rept 3
        dd _video_noop
    endm
_frame_bytes label dword
    rept 9
        dd _video_noop
    endm
_fast_pixel label dword
    rept 29
        dd _video_noop
    endm
    dd _alloc_pixels, _free_pixels
    dd _read_descriptor, _resource_seek, _resource_tell, _resource_write
    dd _write_byte, _resource_rewind, _close_descriptor, _open_output
    dd _resource_read, _close_output, _game_malloc, _game_calloc
    dd _read_byte, _game_free, _append_tag, _copy_tag, _find_tag_char

    dw 0,63,0,768,0,258,17,17,258,768,0,768,768,768,768,48,48,48,48,768,768
pal_vga db 'PAL:VGA:',0
pal_ega db 'PAL:EGA:',0
pal_cga db 'PAL:CGA:',0
pal_none db 0
    dw offset DGROUP:pal_none
    dw offset DGROUP:pal_cga
    dw offset DGROUP:pal_ega
    dw offset DGROUP:pal_ega
    dw offset DGROUP:pal_cga
    dw offset DGROUP:pal_vga
    dw offset DGROUP:pal_none
    dw offset DGROUP:pal_vga
    dw offset DGROUP:pal_vga
    dw offset DGROUP:pal_vga
    dw offset DGROUP:pal_vga
    dw offset DGROUP:pal_ega
    dw offset DGROUP:pal_vga
    dw offset DGROUP:pal_vga
    dw offset DGROUP:pal_vga
    dw offset DGROUP:pal_vga
    dw offset DGROUP:pal_vga
    dw 0
    dw 0
    db 'PAL:AMG:',0
    zero_to 51aeh
    dd _video_395e
_timer_ready db 0
_cursor_ticks dw 0
    dw -1
    zero_to 523eh
    db -1,2,3,1,-1,0,-1,0,0,3,1,3,3,3,3,3
    db 'andy'
_keyboard_ready db 0
    zero_to 5258h
    dw 1
    zero_to 52a2h

scan_normal db 0,27,'1234567890-=',8,9,'qwertyuiop[]',13,84h
    db 'asdfghjkl;',39,96,82h,92,'zxcvbnm,./',81h,'*',88h,' ',0c0h
    zero_to 52fbh
scan_shift db 0,27,'!@#$%^&*()_+',8,0,'QWERTYUIOP{}',13,84h
    db 'ASDFGHJKL:"~',82h,'|ZXCVBNM<>?',81h,0,88h,' ',0c0h
    zero_to 5342h
    db '789-456+1230.'
    zero_to 5364h
    db 6eh,7eh,8eh,7 dup (6),2,2,0,0
    db 5eh,9eh,1eh,6 dup (6),0,0,0,0,2
    db 4eh,3eh,2eh,4 dup (6)
    zero_to 539bh
    db 60h,70h,80h,0,50h,90h,10h,0,40h,30h,20h
    zero_to 53b5h
    dw 1,1,3
    db 80h,0a0h,40h,0e0h,0c0h,0f0h,60h,0b0h,0
    db 8,10,2,6,4,5,1,9,0
    db 59h,5ah,55h,54h,29h,58h,2bh,4ah,4eh,56h,57h,57h
    db 58h,52h,46h,48h,47h,4bh,50h,4dh,53h,1ch,0,0,0
    db 0,1,2,3,4
    zero_to 581eh
    db 2,40h,2,1,41h,1
_mouse_ready db 0
    zero_to 582eh
    dw -1,0,0
    db 'rb',0,0,':XFNT:',0,'r',0
    zero_to 5846h

tag_bad db 'BAD:',0
    dw offset DGROUP:tag_cga
    dw offset DGROUP:tag_ega
    dw offset DGROUP:tag_tan
    dw offset DGROUP:tag_her
    dw offset DGROUP:tag_mcg
    dw offset DGROUP:tag_bad
    dw offset DGROUP:tag_eva
    dw offset DGROUP:tag_vga
    dw offset DGROUP:tag_evg
    dw offset DGROUP:tag_hvg
    dw offset DGROUP:tag_heg
    dw offset DGROUP:tag_new
    db 'OVL:     ',0
tag_cga db 'CGA:',0
tag_ega db 'EGA:',0
tag_tan db 'TAN:',0
tag_her db 'HER:',0
tag_mcg db 'MCG:',0
tag_eva db 'EVA:',0
tag_vga db 'VGA:',0
tag_evg db 'EVG:',0
tag_hvg db 'HVG:',0
tag_heg db 'HEG:',0
tag_new db 'NEW:',0
    db 'r',0,6,0
    db 'SCR:DIM:',0,'SCR:BIN:',0,'r',0,'SCR:VGA:',0,'SCR:AMG:',0,'r',0
    db 'BMP:INF:',0,'BMP:BIN:',0,'r',0,'BMP:VGA:',0,'BMP:AMG:',0,'r',0

_DATA ends
end
