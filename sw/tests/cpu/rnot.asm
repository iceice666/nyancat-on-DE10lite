; rnot: ... a -- ... ~a
;   ~0 = 0xffffffff,  ~0x1234 = 0xffffedcb
; Uses: pushi, pushraw, halt.
; tests: rnot
; end: halt
; expect: stack  0xffffffff 0xffffedcb
        pushraw 0
        rnot
        pushraw 0x1234
        rnot
        halt
