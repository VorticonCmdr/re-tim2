; DS:42A0..51AD. Compression, display drivers and palette formats.
extrn _video_noop:far, _alloc_pixels:far, _free_pixels:far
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
public _fast_pixel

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

_DATA ends
end
