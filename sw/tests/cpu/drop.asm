; drop: ... a -- ...
; Uses: pushi, halt.
; tests: drop
; end: halt
; expect: sp     0x00010004
; expect: stack  0x00000008
        pushi 1
        pushi 2
        drop
        halt
