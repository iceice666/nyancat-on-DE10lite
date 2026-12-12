; req: raw bit equality, gives T (0x0e) or NIL (0x06).
;   0x1234 = 0x1234 -> T,  0x1234 = 0x1235 -> NIL
;   pushi 1 (0x08) = pushraw 8 -> T (only the bits count, not the tag)
; Uses: pushi, pushraw, halt.
; tests: req
; end: halt
; expect: stack  0x0000000e 0x00000006 0x0000000e
        pushraw 0x1234
        pushraw 0x1234
        req
        pushraw 0x1234
        pushraw 0x1235
        req
        pushi 1
        pushraw 8
        req
        halt
