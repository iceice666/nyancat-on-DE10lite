; ALIGNMENT (cause 7) from load_32 at 0x8002 (not a multiple of 4).
; Precise: the address stays on the stack.
; Uses: jmp, pushraw, rdreg, halt.
; tests: load_32
; end: halt
; expect: cause  0x00000007
; expect: epc    0x00000024
; expect: stack  0x00008002 0x00000007 0x00000024
        .org 0x000
        jmp main                ; 0x00 reset
        .org 0x01c
        jmp handler             ; 0x1c alignment
main:   pushraw 0x8002          ; 0x20
        load_32                 ; 0x24  -> ALIGNMENT
        halt
handler:
        rdreg cause
        rdreg epc
        halt
