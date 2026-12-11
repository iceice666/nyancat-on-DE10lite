; OVERFLOW (cause 2) from rawfix: raw 0x10000000 = 2^28 does not fit in
; the 29-bit signed FIXNUM payload. Precise: the raw value stays.
; Uses: jmp, pushraw, rshl, rdreg, halt.
; tests: rawfix
; end: halt
; expect: cause  0x00000002
; expect: epc    0x00000018
; expect: stack  0x10000000 0x00000002 0x00000018
        .org 0x000
        jmp main                ; 0x00 reset
        .org 0x008
        jmp handler             ; 0x08 overflow
main:   pushraw 1               ; 0x0c
        pushraw 28              ; 0x10
        rshl                    ; 0x14  0x10000000
        rawfix                  ; 0x18  -> OVERFLOW
        halt
handler:
        rdreg cause
        rdreg epc
        halt
