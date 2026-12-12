; BOUNDS (cause 4) from ldarg 2 in a frame with argc = 2.
; The check reads argc from [FP+12]. Precise: the frame is unchanged
; and nothing is pushed; EPC = the ldarg.
; Uses: jmp, pushnil, wrreg, pushi, call, rdreg, halt.
; tests: ldarg
; end: halt
; expect: cause  0x00000004
; expect: epc    0x0000002c
; expect: stack  0x00000010 0x00000008 0x00000000 0x00000006 0x00000028 0x00000002 0x00000004 0x0000002c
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
func:   ldarg 2                 ; 0x2c  -> BOUNDS
        halt
handler:
        rdreg cause
        rdreg epc
        halt
