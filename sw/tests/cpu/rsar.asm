; rsar: arithmetic right shift, bit 31 is copied in. Low 5 bits of
; shift count.
;   0xfffffff8 >> 4 = 0xffffffff (sign kept)
;   0x8000 >> 4 = 0x800 (positive: zeros come in)
;   0xfffc0000 >> 32 = shift 0 = 0xfffc0000
; Uses: pushi, pushraw, halt.
; tests: rsar
; end: halt
; expect: stack  0xffffffff 0x00000800 0xfffc0000
        pushi -1
        pushraw 4
        rsar
        pushraw 0x8000
        pushraw 4
        rsar
        pushi -32768
        pushraw 32
        rsar
        halt
