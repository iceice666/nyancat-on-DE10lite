; TYPE_ERROR (cause 1) from fxlt when the deeper operand is not a FIXNUM
; (trap_type_error_fxadd.asm has the bad value on top instead).
; Precise: NIL and 1 stay on the stack; EPC = the fxlt.
; Uses: jmp, pushnil, pushi, rdreg, halt.
; tests: fxlt
; end: halt
; expect: cause  0x00000001
; expect: epc    0x00000010
; expect: stack  0x00000006 0x00000008 0x00000001 0x00000010
        .org 0x000
        jmp main                ; 0x00 reset
        jmp handler             ; 0x04 type_error
main:   pushnil                 ; 0x08
        pushi 1                 ; 0x0c
        fxlt                    ; 0x10  -> TYPE_ERROR
        halt
handler:
        rdreg cause
        rdreg epc
        halt
