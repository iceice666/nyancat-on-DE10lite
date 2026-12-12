; INVALID (cause 6) from wrreg with a reserved register number (1011).
; 0x05b00000 = wrreg, register field 1011. Precise: the value is not popped.
; Uses: jmp, pushi, rdreg, halt.
; tests: wrreg
; end: halt
; expect: cause  0x00000006
; expect: epc    0x00000020
; expect: stack  0x00000008 0x00000006 0x00000020
        .org 0x000
        jmp main                ; 0x00 reset
        .org 0x018
        jmp handler             ; 0x18 invalid
main:   pushi 1                 ; 0x1c
        .word 0x05b00000        ; 0x20  wrreg (reserved 1011) -> INVALID
        halt
handler:
        rdreg cause
        rdreg epc
        halt
