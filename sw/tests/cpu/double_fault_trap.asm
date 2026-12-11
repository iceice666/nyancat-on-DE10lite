; A trap instruction while in_trap = 1 also stops the CPU (spec v0.2.4:
; one rule for everything that would enter a trap again, except interrupts).
; CAUSE = the trap's operand (0x80), EPC keeps the first fault's address.
; Uses: jmp, pushi, pusht, fxadd, trap.
; tests: trap
; end: double fault
; expect: double fault at 0x00000018
; expect: cause  0x00000080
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
        trap user               ; 0x18  -> HALT
