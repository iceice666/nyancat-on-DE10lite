; fxneg: ... a -- ... -a on a FIXNUM.
;   -(5) = -5 -> 0xffffffd8
;   -(-32768) = 32768 -> 0x00040000 (larger than any pushi can give)
; Uses: pushi, pushraw, halt.
; tests: fxneg
; end: halt
; expect: stack  0xffffffd8 0x00040000
        pushi 5
        fxneg
        pushi -32768
        fxneg
        halt
