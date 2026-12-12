; ret: return to the caller with one result.
; The callee changes ENV, pushes a temporary and the result 42, then ret:
;   - SP goes back to FP - 4*argc = 0x10004, then 42 is pushed
;     (args, header, temporaries are gone; the 9 under the args stays)
;   - FP goes back to 0, ENV back to NIL, PC to 0x18
; Uses: pushnil, wrreg, pushi, call, halt.
; tests: ret
; end: halt
; expect: halt at 0x00000018
; expect: sp     0x00010008
; expect: fp     0x00000000
; expect: env    0x00000006
; expect: stack  0x00000048 0x00000150
        pushnil                 ; 0x00
        wrreg env               ; 0x04
        pushi 9                 ; 0x08  under the args
        pushi 7                 ; 0x0c  arg1
        pushi 6                 ; 0x10  arg0
        call func, 2            ; 0x14
        halt                    ; 0x18
func:   pushi 5                 ; 0x1c
        wrreg env               ; 0x20  ENV = 5 inside the callee
        pushi 1                 ; 0x24  a temporary
        pushi 42                ; 0x28  the result
        ret                     ; 0x2c
