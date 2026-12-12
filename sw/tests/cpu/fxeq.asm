; fxeq: FIXNUM a = b, gives T or NIL.  5 = 5 -> T,  5 = 6 -> NIL
; Uses: pushi, pushraw, halt.
; tests: fxeq
; end: halt
; expect: stack  0x0000000e 0x00000006
        pushi 5
        pushi 5
        fxeq
        pushi 5
        pushi 6
        fxeq
        halt
