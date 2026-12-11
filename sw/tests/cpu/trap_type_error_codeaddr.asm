; TYPE_ERROR (cause 1) from codeaddr on a FIXNUM (not a CODE value).
; Precise: the FIXNUM 3 stays on the stack; EPC = the codeaddr.
; Uses: jmp, pushi, rdreg, halt.
; tests: codeaddr
; end: halt
; expect: cause  0x00000001
; expect: epc    0x0000000c
; expect: stack  0x00000018 0x00000001 0x0000000c
        .org 0x000
        jmp main                ; 0x00 reset
        jmp handler             ; 0x04 type_error
main:   pushi 3                 ; 0x08
        codeaddr                ; 0x0c  -> TYPE_ERROR
        halt
handler:
        rdreg cause
        rdreg epc
        halt
