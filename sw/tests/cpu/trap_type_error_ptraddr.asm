; TYPE_ERROR (cause 1) from ptraddr on a CODE value (not a pointer).
; Precise: the CODE value 0x85 stays on the stack; EPC = the ptraddr.
; Uses: jmp, pushcode, rdreg, halt.
; tests: ptraddr
; end: halt
; expect: cause  0x00000001
; expect: epc    0x0000000c
; expect: stack  0x00000085 0x00000001 0x0000000c
        .org 0x000
        jmp main                ; 0x00 reset
        jmp handler             ; 0x04 type_error
main:   pushcode 0x0010         ; 0x08
        ptraddr                 ; 0x0c  -> TYPE_ERROR
        halt
handler:
        rdreg cause
        rdreg epc
        halt
