; radd: ... a b -- ... a+b, 32-bit raw add. No overflow trap: it wraps.
;   0x1234 + 0x0ff0 = 0x2224
;   0xfffffff8 (pushi -1) + 8 = 0 (wraps, no trap)
; Uses: pushi, pushraw, halt.
; tests: radd
; end: halt
; expect: stack  0x00002224 0x00000000
        pushraw 0x1234
        pushraw 0x0ff0
        radd
        pushi -1
        pushraw 8
        radd
        halt
