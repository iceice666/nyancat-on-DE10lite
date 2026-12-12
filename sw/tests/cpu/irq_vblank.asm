; vblank interrupt (cause 16): with IE = 1, a vblank must enter
; TVEC + 4*16 = 0x40. The program waits in a loop for a flag; the handler
; saves CAUSE, sets the flag and returns with iret.
; Afterwards STATUS = 1 (IE still on, in_trap cleared by iret).
; When the interrupt comes depends on timing, so EPC is not kept: only
; the final state is checked, not a trace (see README).
; The emulator raises vblank after 84,000 instructions.
; Uses: jmp, pushraw, wrreg, ldglobal, brnil, stglobal, pusht, rdreg, iret, halt.
; tests: iret
; max-steps: 200000
; end: halt
; expect: cause  0x00000010
; expect: status 0x00000000
; expect: stack  0x00000001 0x00000010
        .org 0x000
        jmp main                ; reset
        .org 0x040
        jmp handler             ; vblank
main:   pushraw vars
        wrreg gb
        pushraw 1
        wrreg status            ; IE = 1
loop:   ldglobal 0
        brnil loop              ; wait for the flag
        rdreg status            ; 1
        pushraw 0
        wrreg status            ; IE = 0
        ldglobal 1              ; the CAUSE the handler saw
        halt
handler:
        rdreg cause
        stglobal 1
        pusht
        stglobal 0
        iret
vars:   .word 6, 0              ; flag = NIL, saved cause = 0
