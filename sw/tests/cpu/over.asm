; over: ... a b -- ... a b a
; Uses: pushi, halt.
; tests: over
; end: halt
; expect: stack  0x00000008 0x00000010 0x00000008
        pushi 1
        pushi 2
        over
        halt
