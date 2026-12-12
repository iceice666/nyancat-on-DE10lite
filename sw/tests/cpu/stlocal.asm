; stlocal n: pop a value into local n (FP + 16 + 4*n).
; local 1 = 5, local 0 = 4, then read both back.
; Uses: pushnil, wrreg, call, enter, pushi, ldlocal, halt.
; tests: stlocal
; end: halt
; expect: stack  0x00000000 0x00000006 0x0000000c 0x00000000 0x00000020 0x00000028 0x00000028 0x00000020
        pushnil                 ; 0x00
        wrreg env               ; 0x04
        call func, 0            ; 0x08  FP = 0x10000
        halt                    ; 0x0c  not reached
func:   enter 2
        pushi 5
        stlocal 1
        pushi 4
        stlocal 0
        ldlocal 1
        ldlocal 0
        halt
