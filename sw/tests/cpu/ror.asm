; ror: bitwise or.  0xf000 | 0x00f0 = 0xf0f0
;   0xfffc0000 (pushi -32768) | 0x0007 = 0xfffc0007
; Uses: pushi, pushraw, halt.
; tests: ror
; end: halt
; expect: stack  0x0000f0f0 0xfffc0007
        pushraw 0xf000
        pushraw 0x00f0
        ror
        pushi -32768
        pushraw 0x0007
        ror
        halt
