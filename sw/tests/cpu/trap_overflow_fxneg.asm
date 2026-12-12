; OVERFLOW (cause 2) from fxneg on the smallest FIXNUM, -2^28 (tagged
; 0x80000000): +2^28 does not fit. rawfix of raw 0xf0000000 (= -2^28)
; still fits, so the trap comes from fxneg. Precise: the value stays.
; Uses: jmp, pushraw, rshl, rawfix, rdreg, halt.
; tests: fxneg
; end: halt
; expect: cause  0x00000002
; expect: epc    0x0000001c
; expect: stack  0x80000000 0x00000002 0x0000001c
        .org 0x000
        jmp main                ; 0x00 reset
        .org 0x008
        jmp handler             ; 0x08 overflow
main:   pushraw 0xf000          ; 0x0c
        pushraw 16              ; 0x10
        rshl                    ; 0x14  0xf0000000
        rawfix                  ; 0x18  0x80000000
        fxneg                   ; 0x1c  -> OVERFLOW
        halt
handler:
        rdreg cause
        rdreg epc
        halt
