; A vblank while in_trap = 1 is not taken, even with IE = 1; it stays
; pending and is taken right after iret, before the instruction iret
; returns to (spec, "外部中斷").
; trap user enters a handler that loops 120,000 instructions (past the
; first vblank), then saves the flag (must still be NIL) and does iret.
; The vblank handler saves EPC: it must be 0x218, the instruction after
; the trap, which then sees the flag as T.
; Final stack: flag after (T), flag seen inside the trap (NIL), EPC 0x218.
; Uses: jmp, pushraw, wrreg, trap, pushi, fxsub, dup, fxgt, brtrue, drop,
;       ldglobal, stglobal, pusht, rdreg, iret, halt.
; tests: trap, iret
; max-steps: 300000
; end: halt
; expect: status 0x00000000
; expect: stack  0x0000000e 0x00000006 0x00000218
        .org 0x000
        jmp main                ; 0x000 reset
        .org 0x040
        jmp on_vblank           ; 0x040 vblank
        .org 0x200
        jmp on_user             ; 0x200 user
main:   pushraw vars            ; 0x204
        wrreg gb                ; 0x208
        pushraw 1               ; 0x20c
        wrreg status            ; 0x210  IE = 1
        trap user               ; 0x214
        ldglobal 0              ; 0x218  T
        ldglobal 1              ; NIL
        ldglobal 2              ; 0x218
        pushraw 0
        wrreg status
        halt
on_user:
        pushi 20000
u.loop: pushi 1
        fxsub
        dup
        pushi 0
        fxgt
        brtrue u.loop
        drop
        ldglobal 0
        stglobal 1              ; the flag as seen inside the trap
        iret
on_vblank:
        rdreg epc
        stglobal 2              ; where the interrupt came in
        pusht
        stglobal 0
        iret
vars:   .word 6, 0, 0           ; flag = NIL, flag seen in trap, EPC
