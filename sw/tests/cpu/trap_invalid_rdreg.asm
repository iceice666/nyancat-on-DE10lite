; INVALID (cause 6) from rdreg with a reserved register number (1010).
; The assembler has no name for it, so the word is written by hand:
; 0x04a00000 = rdreg, register field 1010. Precise: nothing pushed.
; Uses: jmp, pushi, rdreg, halt.
; tests: rdreg
; end: halt
; expect: cause  0x00000006
; expect: epc    0x00000020
; expect: stack  0x00000008 0x00000006 0x00000020
        .org 0x000
        jmp main                ; 0x00 reset
        .org 0x018
        jmp handler             ; 0x18 invalid
main:   pushi 1                 ; 0x1c
        .word 0x04a00000        ; 0x20  rdreg (reserved 1010) -> INVALID
        halt
handler:
        rdreg cause
        rdreg epc
        halt
