; Digital audio driver interface. AX selects the command and SS:SI
; points to the caller's arguments or to a local result buffer.
_DATA segment word public 'DATA'
DGROUP group _DATA
extrn _audio_driver:dword
_DATA ends

_TEXT segment byte public 'CODE'
assume cs:_TEXT, ds:DGROUP

    db 0                    ; word alignment after the resource routines

command macro entry, number
    public entry
entry label far
    mov ax, number
    call driver_call
    retf
endm

command _init_dac, 0
command _set_sample_rate, 6

public _pump_stream
_pump_stream label far
    mov al, 20h             ; acknowledge the timer interrupt
    out 20h, al
    mov ax, 1
    call driver_call
    retf

command _prepare_stream, 9
command _prime_stream, 10
command _play_stream, 11
command _stop_dac, 2
command _stop_stream, 12

driver_call:
    push bp
    mov bp, sp
    push di
    push si
    mov si, bp
    add si, 8               ; saved BP, near return, far return
    call dword ptr _audio_driver
    pop si
    pop di
    pop bp
    ret

public _sample_position
_sample_position label far
    mov ax, 13
    push bp
    mov bp, sp
    push di
    push si
    sub sp, 6
    mov si, sp
    call dword ptr _audio_driver
    pop ax                  ; skip first word and return DX:AX
    pop ax
    pop dx
    pop si
    pop di
    pop bp
    retf

_TEXT ends
end
