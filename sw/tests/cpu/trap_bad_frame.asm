; BAD_FRAME (cause 8) from ret when FP = 0.
; A call/ret pair first: after the outermost function returns, FP is 0
; again, so a second ret has no frame (spec: the OS can use this to see
; that a task's outermost function ended). Precise: the result 7 stays.
; Uses: jmp, pushnil, wrreg, call, pushi, ret, rdreg, halt.
; tests: ret
; end: halt
; expect: cause  0x00000008
; expect: epc    0x00000030
; expect: fp     0x00000000
; expect: stack  0x00000038 0x00000008 0x00000030
        .org 0x000
        jmp main                ; 0x00 reset
        .org 0x020
        jmp handler             ; 0x20 bad_frame
main:   pushnil                 ; 0x24
        wrreg env               ; 0x28
        call func, 0            ; 0x2c
        ret                     ; 0x30  FP = 0 -> BAD_FRAME
        halt
func:   pushi 7
        ret
handler:
        rdreg cause
        rdreg epc
        halt
