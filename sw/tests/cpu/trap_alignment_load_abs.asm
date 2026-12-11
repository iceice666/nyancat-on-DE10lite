; ALIGNMENT (cause 7) from load_abs 0x8001 (address in the instruction).
; Precise: nothing is pushed.
; Uses: jmp, rdreg, halt.
; tests: load_abs
; end: halt
; expect: cause  0x00000007
; expect: epc    0x00000020
; expect: stack  0x00000007 0x00000020
        .org 0x000
        jmp main                ; 0x00 reset
        .org 0x01c
        jmp handler             ; 0x1c alignment
main:   load_abs 0x8001         ; 0x20  -> ALIGNMENT
        halt
handler:
        rdreg cause
        rdreg epc
        halt
