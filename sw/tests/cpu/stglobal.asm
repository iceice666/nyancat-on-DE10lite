; stglobal n: pop a value into GB + 4*n.
; GB = 0x8000: slot 3 = 5, slot 0 = 6. Read back with ldglobal, and
; slot 3 also with load_abs 0x800c to check the address really is GB + 12.
; Uses: pushraw, wrreg, pushi, ldglobal, load_abs, halt.
; tests: stglobal
; end: halt
; expect: stack  0x00000028 0x00000030 0x00000028
        pushraw 0x8000
        wrreg gb
        pushi 5
        stglobal 3
        pushi 6
        stglobal 0
        ldglobal 3
        ldglobal 0
        load_abs 0x800c
        halt
