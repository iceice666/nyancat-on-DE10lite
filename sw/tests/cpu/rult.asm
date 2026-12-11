; rult: raw unsigned a < b, gives T or NIL.
;   1 < 2 -> T
;   0xfffffff8 < 1 -> NIL (as unsigned it is very large)
;   5 < 5 -> NIL
; Uses: pushi, pushraw, halt.
; tests: rult
; end: halt
; expect: stack  0x0000000e 0x00000006 0x00000006
        pushraw 1
        pushraw 2
        rult
        pushi -1
        pushraw 1
        rult
        pushraw 5
        pushraw 5
        rult
        halt
