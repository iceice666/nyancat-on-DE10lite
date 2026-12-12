; fxgt: FIXNUM a > b, gives T or NIL.
;   2>1 T,  1>2 NIL,  3>3 NIL,  1>-1 T
; Uses: pushi, pushraw, halt.
; tests: fxgt
; end: halt
; expect: stack  0x0000000e 0x00000006 0x00000006 0x0000000e
        pushi 2
        pushi 1
        fxgt
        pushi 1
        pushi 2
        fxgt
        pushi 3
        pushi 3
        fxgt
        pushi 1
        pushi -1
        fxgt
        halt
