; ALIGNMENT (cause 7) from store_32 to 0x8006.
; Precise: address and value both stay on the stack.
; Uses: jmp, pushraw, pushi, rdreg, halt.
; tests: store_32
; end: halt
; expect: cause  0x00000007
; expect: epc    0x00000028
; expect: stack  0x00008006 0x00000028 0x00000007 0x00000028
        .org 0x000
        jmp main                ; 0x00 reset
        .org 0x01c
        jmp handler             ; 0x1c alignment
main:   pushraw 0x8006          ; 0x20
        pushi 5                 ; 0x24
        store_32                ; 0x28  -> ALIGNMENT
        halt
handler:
        rdreg cause
        rdreg epc
        halt
