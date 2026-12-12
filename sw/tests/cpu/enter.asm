; enter n: make n local slots at FP+16, each set to NIL.
; call with 0 args puts FP at 0x10000; enter 3 fills 0x10010..0x10018
; with NIL and moves SP to 0x1001c.
; Uses: pushnil, wrreg, call, rdreg, halt.
; tests: enter
; end: halt
; expect: halt at 0x00000018
; expect: fp     0x00010000
; expect: stack  0x00000000 0x00000006 0x0000000c 0x00000000 0x00000006 0x00000006 0x00000006 0x0001001c
        pushnil                 ; 0x00
        wrreg env               ; 0x04
        call func, 0            ; 0x08
        halt                    ; 0x0c  not reached
func:   enter 3                 ; 0x10
        rdreg sp                ; 0x14
        halt                    ; 0x18
