; TYPE_ERROR (cause 1) from fxadd with a non-FIXNUM operand.
; The fault must be precise: both operands stay on the stack,
; EPC points at the fxadd itself, and the CPU jumps to TVEC + 4*1 = 0x04.
; The handler pushes CAUSE and EPC, then stops. STATUS shows in_trap = 1.
; Uses: jmp, pushi, pusht, rdreg, halt.
; tests: fxadd
; end: halt
; expect: cause  0x00000001
; expect: epc    0x00000010
; expect: status 0x00000002
; expect: stack  0x00000008 0x0000000e 0x00000001 0x00000010
        .org 0x000
        jmp main                ; 0x00 reset
        jmp handler             ; 0x04 type_error
main:   pushi 1                 ; 0x08
        pusht                   ; 0x0c  T = 0x0e, not a FIXNUM
        fxadd                   ; 0x10  -> TYPE_ERROR
        halt                    ; 0x14  not reached
handler:
        rdreg cause
        rdreg epc
        halt
