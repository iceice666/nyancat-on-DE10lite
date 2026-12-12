; rxor: bitwise xor.  0xff00 ^ 0x0ff0 = 0xf0f0
;   0xfffffff8 ^ 0xffff = 0xffff0007
; Uses: pushi, pushraw, halt.
; tests: rxor
; end: halt
; expect: stack  0x0000f0f0 0xffff0007
        pushraw 0xff00
        pushraw 0x0ff0
        rxor
        pushi -1
        pushraw 0xffff
        rxor
        halt
