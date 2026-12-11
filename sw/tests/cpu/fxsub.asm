; fxsub: ... a b -- ... a-b on FIXNUMs.
;   10 - 3 = 7 -> 0x38,  3 - 10 = -7 -> 0xffffffc8
; Uses: pushi, pushraw, halt.
; tests: fxsub
; end: halt
; expect: stack  0x00000038 0xffffffc8
        pushi 10
        pushi 3
        fxsub
        pushi 3
        pushi 10
        fxsub
        halt
