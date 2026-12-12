; ldarg n: push argument n, read from FP - 4*(n+1).
; Args are pushed right to left (3, 2, 1), so arg0 = 1, arg1 = 2, arg2 = 3.
; Every ldarg also reads argc from [FP+12] to check n < argc.
; Stack: args 3 2 1 | header 0, NIL, 0x18, argc 3 | ldarg 0,1,2 -> 1 2 3
; Uses: pushnil, wrreg, pushi, call, halt.
; tests: ldarg
; end: halt
; expect: fp     0x0001000c
; expect: stack  0x00000018 0x00000010 0x00000008 0x00000000 0x00000006 0x00000018 0x00000003 0x00000008 0x00000010 0x00000018
        pushnil                 ; 0x00
        wrreg env               ; 0x04
        pushi 3                 ; 0x08  arg2
        pushi 2                 ; 0x0c  arg1
        pushi 1                 ; 0x10  arg0
        call func, 3            ; 0x14
        halt                    ; 0x18  not reached
func:   ldarg 0
        ldarg 1
        ldarg 2
        halt
