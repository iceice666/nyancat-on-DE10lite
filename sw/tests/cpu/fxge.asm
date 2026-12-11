; fxge: FIXNUM a >= b, gives T or NIL.
;   2>=1 T,  1>=2 NIL,  3>=3 T,  -2>=-1 NIL
; Uses: pushi, pushraw, halt.
; tests: fxge
; end: halt
; expect: stack  0x0000000e 0x00000006 0x0000000e 0x00000006
        pushi 2
        pushi 1
        fxge
        pushi 1
        pushi 2
        fxge
        pushi 3
        pushi 3
        fxge
        pushi -2
        pushi -1
        fxge
        halt
