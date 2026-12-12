; starg n: pop a value into argument n (FP - 4*(n+1)).
; arg1 (at 0x10000) is changed from 2 to 9; ldarg 1 reads it back.
; Uses: pushnil, wrreg, pushi, call, ldarg, halt.
; tests: starg
; end: halt
; expect: stack  0x00000048 0x00000008 0x00000000 0x00000006 0x00000014 0x00000002 0x00000048
        pushnil                 ; 0x00
        wrreg env               ; 0x04
        pushi 2                 ; 0x08  arg1
        pushi 1                 ; 0x0c  arg0
        call func, 2            ; 0x10
        halt                    ; 0x14  not reached
func:   pushi 9
        starg 1
        ldarg 1
        halt
