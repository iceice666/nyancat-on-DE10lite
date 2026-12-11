; nop: do nothing. Only PC moves on.
; Uses: pushi, halt.
; tests: nop
; end: halt
; expect: halt at 0x0000000c
; expect: sp     0x00010004
; expect: stack  0x00000008
        pushi 1
        nop
        nop
        halt
