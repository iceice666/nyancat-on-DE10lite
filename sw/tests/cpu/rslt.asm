; rslt: raw signed a < b, gives T or NIL.
;   0xfffffff8 (-8) < 1 -> T (compare with rult.asm)
;   2 < 1 -> NIL,  3 < 3 -> NIL
; Uses: pushi, pushraw, halt.
; tests: rslt
; end: halt
; expect: stack  0x0000000e 0x00000006 0x00000006
        pushi -1
        pushraw 1
        rslt
        pushraw 2
        pushraw 1
        rslt
        pushraw 3
        pushraw 3
        rslt
        halt
