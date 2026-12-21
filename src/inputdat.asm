; DS:51AE..58F7. Packed drawing vector, input and image formats.
extrn _draw_packed_runs:far
DGROUP group _DATA
_DATA segment word public 'DATA'
assume ds:DGROUP

public _timer_ready, _cursor_ticks, _keyboard_ready, _mouse_ready
input_start label byte
zero_to macro address
    db (address - 51aeh - ($ - input_start)) dup (0)
endm

    dd _draw_packed_runs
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
