; INVALID (cause 6) from wrreg tvec: in this project TVEC is the
; read-only constant 0 (spec, "Reset"), so writing it traps.
; Precise: the value is not popped and TVEC stays 0.
; Uses: jmp, pushraw, rdreg, halt.
; tests: wrreg
; end: halt
; expect: cause  0x00000006
; expect: epc    0x00000020
; expect: tvec   0x00000000
; expect: stack  0x00000100 0x00000006 0x00000020
        .org 0x000
        jmp main                ; 0x00 reset
        .org 0x018
        jmp handler             ; 0x18 invalid
main:   pushraw 0x0100          ; 0x1c
        wrreg tvec              ; 0x20  -> INVALID
        halt
handler:
        rdreg cause
        rdreg epc
        halt
