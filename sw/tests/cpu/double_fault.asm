; Nested fault: a fault while in_trap = 1 stops the CPU (HALT).
; fxadd on T gives TYPE_ERROR; the handler then runs ret with FP = 0,
; which is BAD_FRAME inside the trap. CAUSE keeps the second cause (8),
; EPC keeps the first fault's address (the fxadd at 0x10).
; Uses: jmp, pushi, pusht, fxadd, ret.
; tests: ret
; end: double fault
; expect: double fault at 0x00000018
; expect: cause  0x00000008
; expect: epc    0x00000010
; expect: status 0x00000002
; expect: stack  0x00000008 0x0000000e
        .org 0x000
        jmp main                ; 0x00 reset
        jmp handler             ; 0x04 type_error
main:   pushi 1                 ; 0x08
        pusht                   ; 0x0c
        fxadd                   ; 0x10  -> TYPE_ERROR
        halt                    ; 0x14
handler:
        ret                     ; 0x18  -> BAD_FRAME while in_trap -> HALT
