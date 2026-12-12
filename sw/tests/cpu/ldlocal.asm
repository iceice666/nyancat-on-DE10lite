; ldlocal n: push local n, read from FP + 16 + 4*n.
; enter 2 sets both locals to NIL; then local 1 (FP+20) is written
; with a plain store_32, so ldlocal 1 and ldlocal 0 must give 5 and NIL.
; Uses: pushnil, wrreg, call, enter, rdreg, pushraw, radd, pushi,
;       store_32, halt.
; tests: ldlocal
; end: halt
; expect: stack  0x00000000 0x00000006 0x0000000c 0x00000000 0x00000006 0x00000028 0x00000028 0x00000006
        pushnil                 ; 0x00
        wrreg env               ; 0x04
        call func, 0            ; 0x08  FP = 0x10000
        halt                    ; 0x0c  not reached
func:   enter 2
        rdreg fp
        pushraw 20
        radd                    ; address of local 1
        pushi 5
        store_32
        ldlocal 1
        ldlocal 0
        halt
