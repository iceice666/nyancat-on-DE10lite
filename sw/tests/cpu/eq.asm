; eq: compare two whole tagged words, gives T or NIL.
;   5 = 5 -> T,  NIL = NIL -> T
;   FIXNUM 0 = NIL -> NIL (0x00 vs 0x06)
;   cons 0x40 = object 0x40 -> NIL (same address, other tag)
; Uses: pushi, pushnil, pushptr, halt.
; tests: eq
; end: halt
; expect: stack  0x0000000e 0x0000000e 0x00000006 0x00000006
        pushi 5
        pushi 5
        eq
        pushnil
        pushnil
        eq
        pushi 0
        pushnil
        eq
        pushptr cons, 0x40
        pushptr object, 0x40
        eq
        halt
