; rand: bitwise and.  0xff0f & 0x0ff0 = 0x0f00
;   0xfffffff8 & 0xffff = 0xfff8 (upper bits of a raw value count too)
; Uses: pushi, pushraw, halt.
; tests: rand
; end: halt
; expect: stack  0x00000f00 0x0000fff8
        pushraw 0xff0f
        pushraw 0x0ff0
        rand
        pushi -1
        pushraw 0xffff
        rand
        halt
