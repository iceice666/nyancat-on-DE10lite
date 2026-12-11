; rot: ... a b c -- ... b c a
; With 9 1 2 3 the result is 9 2 3 1. The 9 under the three must not move.
; Uses: pushi, halt.
; tests: rot
; end: halt
; expect: stack  0x00000048 0x00000010 0x00000018 0x00000008
        pushi 9
        pushi 1
        pushi 2
        pushi 3
        rot
        halt
