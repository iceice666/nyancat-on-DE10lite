; fxlt: FIXNUM a < b (signed), gives T or NIL.
;   1<2 T,  2<1 NIL,  -1<1 T,  3<3 NIL
; Uses: pushi, pushraw, halt.
; tests: fxlt
; end: halt
; expect: stack  0x0000000e 0x00000006 0x0000000e 0x00000006
        pushi 1
        pushi 2
        fxlt
        pushi 2
        pushi 1
        fxlt
        pushi -1
        pushi 1
        fxlt
        pushi 3
        pushi 3
        fxlt
        halt
