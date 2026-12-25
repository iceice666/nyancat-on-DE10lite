; A vblank while makeenv runs: makeenv moves one value per loop, and the
; interrupt must wait until all of them are moved (EPC = the instruction
; after makeenv). The testbench raises vblank at every clock of one pass
; of the wait loop, so some of them land inside makeenv (see README).
; Each pass sets HP back, writes 0 over the four heap words and builds
; the environment again. The handler sets a flag and the program leaves
; the loop at the end of a pass, so a word that was not written stays 0.
; The handler also uses the stack, over the place of the moved values.
; Final stack: marker 7, slots 1 2 3, header (type 5, length 3), HP,
; and how many times the handler ran (1).
; Uses: jmp, pushraw, wrreg, pushi, store_abs, load_abs, ldenv, ldglobal,
;       stglobal, brnil, fxadd, pusht, rdreg, iret, halt.
; tests: makeenv
; batch: 2
; max-steps: 200000
; end: halt
; expect: hp     0x00008010
; expect: env    0x00008002
; expect: cause  0x00000010
; expect: status 0x00000000
; expect: stack  0x00000038 0x00000008 0x00000010 0x00000018 0x05000003 0x00008010 0x00000008
        .org 0x000
        jmp main                ; reset
        .org 0x040
        jmp handler             ; vblank
main:   pushraw vars
        wrreg gb
        pushraw 0x8100
        wrreg hl
        pushi 7                 ; marker under the values
        pushraw 1
        wrreg status            ; IE = 1
loop:   pushraw 0x8000
        wrreg hp
        pushraw 0
        store_abs 0x8000        ; clear the header and the three slots
        pushraw 0
        store_abs 0x8004
        pushraw 0
        store_abs 0x8008
        pushraw 0
        store_abs 0x800c
        pushi 1
        pushi 2
        pushi 3
        makeenv 3
        wrreg env
        ldglobal 0
        brnil loop              ; wait for the flag
        pushraw 0
        wrreg status            ; IE = 0
        ldenv 0
        ldenv 1
        ldenv 2
        load_abs 0x8000
        rdreg hp
        ldglobal 1
        halt
handler:
        ldglobal 1
        pushi 1
        fxadd
        stglobal 1
        pusht
        stglobal 0
        iret
vars:   .word 6, 0              ; flag = NIL, handler count = 0
