; call target, argc: build a frame and jump. The callee halts at once,
; so the whole frame is left on the stack for the dump:
;
;   0x10000  arg1 = 7      0x38
;   0x10004  arg0 = 6      0x30
;   0x10008  saved FP      0          <- new FP
;   0x1000c  saved ENV     NIL 0x06
;   0x10010  return PC     0x14
;   0x10014  argc          2 (raw)
;   0x10018  rdreg fp      0x10008    (SP was FP + 16 after call)
;   0x1001c  rdreg sp      0x1001c
;
; ENV is set to NIL first because call saves it (reading an unset ENV
; stops the emulator).
; Uses: pushnil, wrreg, pushi, rdreg, halt.
; tests: call
; end: halt
; expect: halt at 0x00000020
; expect: fp     0x00010008
; expect: stack  0x00000038 0x00000030 0x00000000 0x00000006 0x00000014 0x00000002 0x00010008 0x0001001c
        pushnil                 ; 0x00
        wrreg env               ; 0x04
        pushi 7                 ; 0x08  arg1
        pushi 6                 ; 0x0c  arg0
        call func, 2            ; 0x10
        halt                    ; 0x14  not reached
func:   rdreg fp                ; 0x18
        rdreg sp                ; 0x1c
        halt                    ; 0x20
