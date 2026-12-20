; Driver defaults, SSM chunk selectors and digital audio entry points.
_DATA segment word public 'DATA'
DGROUP group _DATA
public _patch_tag
public _driver_tag
public _driver_tags
public _score_mode
public _block_mode
public _patch_number
public _patch_data
public _sound_entries
public _timer_owned
public _music_timer
public _audio_timer
public _effect_options
public _music_driver
public _audio_driver
public _driver_error
public _track_device
public _play_mode
public _sound_index
public _sound_bank
public _bank_owned
public _dac_enabled
public _filter_tracks
public _music_device
public _sample_device
public _sample_rate
public _level_curve

_patch_tag   db 'SSM:000:',0,0
_driver_tag  db 'SSM:     ',0
_driver_tags label word
    dw offset DGROUP:tag_std
    dw offset DGROUP:tag_tan
    dw offset DGROUP:tag_adl
    dw offset DGROUP:tag_m32
    dw offset DGROUP:tag_sbp
    dw offset DGROUP:tag_ps1
    dw offset DGROUP:tag_pro
    dw offset DGROUP:tag_gmd
    dw offset DGROUP:tag_nld
    dw offset DGROUP:tag_asb
    dw offset DGROUP:tag_aps
    dw offset DGROUP:tag_atd
    dw offset DGROUP:tag_apa
    dw offset DGROUP:tag_ads
tag_std db 'STD:',0
tag_tan db 'TAN:',0
tag_adl db 'ADL:',0
tag_m32 db 'M32:',0
tag_sbp db 'SBP:',0
tag_ps1 db 'PS1:',0
tag_pro db 'PRO:',0
tag_gmd db 'GMD:',0
tag_nld db 'NLD:',0
tag_asb db 'ASB:',0
tag_aps db 'APS:',0
tag_atd db 'ATD:',0
tag_apa db 'APA:',0
tag_ads db 'ADS:',0

_score_mode db 'r',0
_block_mode db 'r',0
_patch_number        dw 0
_patch_data          dd 0
_sound_entries       dd 0
_timer_owned         dw 0
_music_timer         dw 0
_audio_timer         dw 0
_effect_options      dw 0
_music_driver        dd 0
_audio_driver        dd 0
_driver_error        dw 0
_track_device        dw 0
_play_mode           dw -4
_sound_index         dd 0
_sound_bank          dw 0
_bank_owned          dw 0
_dac_enabled         dw 0
_filter_tracks       dw 1
_music_device        dw -2
_sample_device       dw -2
_sample_rate         dw 11025

; The last entry is 127, but driver_level clamps the index to 63 (125).
_level_curve label byte
    db 0,5,10,13,16,19,22,25,28,31,34,37,40,43,46,47
    db 50,53,56,59,61,63,65,67,68,70,72,74,76,78,80,82
    db 84,86,88,90,92,94,98,100,101,102,103,104,105,106,107,108
    db 109,110,111,112,113,114,115,116,117,118,119,120,121,122,123,125
    db 127
_DATA ends

.286
DRIVER_TEXT segment byte public 'CODE'
assume cs:DRIVER_TEXT
assume ds:DGROUP
public _bind_audio, _audio_interrupt, _audio_command

dac_entry dd 0
dac_result dw 0

; 3C60:31AE
_bind_audio proc far
    push bp
    mov bp,sp
    push ax
    mov ax,[bp+6]
    mov word ptr cs:[dac_entry],ax
    mov ax,[bp+8]
    mov word ptr cs:[dac_entry+2],ax
    pop ax
    pop bp
    retf
_bind_audio endp

; Timer-side entry preserves the caller state and reloads DS.
; 3C60:31C3
_audio_interrupt proc far
    push bp
    mov bp,sp
    push ds
    push es
    pushf
    push ax
    push cx
    push dx
    push bx
    push bp
    push si
    push di
    mov ax,DGROUP
    mov ds,ax
    cmp word ptr [_dac_enabled],0
    jz save_result
    mov si,[bp+8]
    mov ax,[bp+6]
    call dword ptr cs:[dac_entry]
save_result:
    mov cs:[dac_result],ax
    pop di
    pop si
    pop bp
    pop bx
    pop dx
    pop cx
    pop ax
    popf
    mov ax,cs:[dac_result]
    pop es
    pop ds
    pop bp
    retf
_audio_interrupt endp

; 3C60:31FB
_audio_command proc far
    push bp
    mov bp,sp
    push si
    push di
    cmp word ptr [_dac_enabled],0
    jz done
    mov si,[bp+8]
    mov ax,[bp+6]
    call dword ptr cs:[dac_entry]
done:
    pop di
    pop si
    pop bp
    retf
_audio_command endp
DRIVER_TEXT ends
end
