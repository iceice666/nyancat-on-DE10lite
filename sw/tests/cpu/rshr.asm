; rshr: logical right shift, zeros come in from the left. Low 5 bits
; of shift count.
;   0xfffffff8 >> 4 = 0x0fffffff (not sign-extended)
;   0x8000 >> 36 = 0x8000 >> 4 = 0x800
; Uses: pushi, pushraw, halt.
; tests: rshr
; end: halt
; expect: stack  0x0fffffff 0x00000800
        pushi -1
        pushraw 4
        rshr
        pushraw 0x8000
        pushraw 36
        rshr
        halt
