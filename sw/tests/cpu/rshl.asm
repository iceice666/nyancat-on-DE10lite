; rshl: ... value shift -- ... value << shift. Only the low 5 bits of
; shift count.
;   1 << 4 = 0x10,  0x1234 << 16 = 0x12340000,  1 << 33 = 1 << 1 = 2
; Uses: pushi, pushraw, halt.
; tests: rshl
; end: halt
; expect: stack  0x00000010 0x12340000 0x00000002
        pushraw 1
        pushraw 4
        rshl
        pushraw 0x1234
        pushraw 16
        rshl
        pushraw 1
        pushraw 33
        rshl
        halt
