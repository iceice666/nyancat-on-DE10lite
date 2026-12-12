; swap: ... a b -- ... b a
; The value under the two (1) must not move.
; Uses: pushi, halt.
; tests: swap
; end: halt
; expect: stack  0x00000008 0x00000018 0x00000010
        pushi 1
        pushi 2
        pushi 3
        swap
        halt
