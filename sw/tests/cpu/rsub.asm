; rsub: ... a b -- ... a-b (the deeper value minus the top). Wraps.
;   0x2224 - 0x1234 = 0x0ff0
;   0 - 1 = 0xffffffff (no trap)
; Uses: pushi, pushraw, halt.
; tests: rsub
; end: halt
; expect: stack  0x00000ff0 0xffffffff
        pushraw 0x2224
        pushraw 0x1234
        rsub
        pushraw 0
        pushraw 1
        rsub
        halt
