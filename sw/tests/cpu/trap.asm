; trap user: an explicit trap. CAUSE = 0x80, EPC = the *next*
; instruction (PC + 4), jump to TVEC + 4*0x80 = 0x200, in_trap = 1.
; The handler pushes CAUSE and EPC, then iret goes back to 0x20c.
; After iret, in_trap is 0 again (STATUS = 0).
; Uses: jmp, pushi, rdreg, iret, halt.
; tests: trap, iret
; end: halt
; expect: halt at 0x00000210
; expect: cause  0x00000080
; expect: epc    0x0000020c
; expect: status 0x00000000
; expect: stack  0x00000008 0x00000080 0x0000020c 0x00000010
        .org 0x000
        jmp main                ; reset
        .org 0x200
        jmp handler             ; 0x200 user
main:   pushi 1                 ; 0x204
        trap user               ; 0x208
        pushi 2                 ; 0x20c
        halt                    ; 0x210
handler:
        rdreg cause
        rdreg epc
        iret
