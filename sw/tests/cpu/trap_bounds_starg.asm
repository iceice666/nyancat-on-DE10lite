; BOUNDS (cause 4) from starg 2 in a frame with argc = 2.
; Precise: the value 9 is not popped; EPC = the starg.
; Uses: jmp, pushnil, wrreg, pushi, call, rdreg, halt.
; tests: starg
; end: halt
; expect: cause  0x00000004
; expect: epc    0x00000030
; expect: stack  0x00000010 0x00000008 0x00000000 0x00000006 0x00000028 0x00000002 0x00000048 0x00000004 0x00000030
        .org 0x000
        jmp main                ; 0x00 reset
        .org 0x010
        jmp handler             ; 0x10 bounds
main:   pushnil                 ; 0x14
        wrreg env               ; 0x18
        pushi 2                 ; 0x1c  arg1
        pushi 1                 ; 0x20  arg0
        call func, 2            ; 0x24
        halt                    ; 0x28  not reached
func:   pushi 9                 ; 0x2c
        starg 2                 ; 0x30  -> BOUNDS
        halt
handler:
        rdreg cause
        rdreg epc
        halt
