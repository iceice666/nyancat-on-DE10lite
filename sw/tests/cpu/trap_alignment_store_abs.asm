; ALIGNMENT (cause 7) from store_abs 0x8002.
; Precise: the value is not popped.
; Uses: jmp, pushi, rdreg, halt.
; tests: store_abs
; end: halt
; expect: cause  0x00000007
; expect: epc    0x00000024
; expect: stack  0x00000028 0x00000007 0x00000024
        .org 0x000
        jmp main                ; 0x00 reset
        .org 0x01c
        jmp handler             ; 0x1c alignment
main:   pushi 5                 ; 0x20
        store_abs 0x8002        ; 0x24  -> ALIGNMENT
        halt
handler:
        rdreg cause
        rdreg epc
        halt
