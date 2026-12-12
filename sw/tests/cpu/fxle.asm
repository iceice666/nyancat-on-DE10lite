; fxle: FIXNUM a <= b, gives T or NIL.
;   1<=2 T,  2<=1 NIL,  3<=3 T,  -1<=-2 NIL
; Uses: pushi, pushraw, halt.
; tests: fxle
; end: halt
; expect: stack  0x0000000e 0x00000006 0x0000000e 0x00000006
        pushi 1
        pushi 2
        fxle
        pushi 2
        pushi 1
        fxle
        pushi 3
        pushi 3
        fxle
        pushi -1
        pushi -2
        fxle
        halt
