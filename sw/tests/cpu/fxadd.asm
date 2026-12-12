; fxadd: FIXNUM add on the tagged words.
;   2 + 3 = 5 -> 0x28,  -7 + 3 = -4 -> 0xffffffe0
; Overflow and type error have their own trap_* tests.
; Uses: pushi, pushraw, halt.
; tests: fxadd
; end: halt
; expect: stack  0x00000028 0xffffffe0
        pushi 2
        pushi 3
        fxadd
        pushi -7
        pushi 3
        fxadd
        halt
