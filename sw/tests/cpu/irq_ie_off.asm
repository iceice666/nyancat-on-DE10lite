; A vblank while IE = 0 is not taken but stays pending. The loop runs
; 20,000 times (120,000 instructions, past the first vblank) with IE = 0;
; the flag is still NIL after it. Then IE is set to 1, and the waiting
; interrupt must be taken before the very next instruction, so
; EPC = 0x78 (the second ldglobal) and that ldglobal already sees T.
; Uses: jmp, pushraw, wrreg, pushi, fxsub, dup, fxgt, brtrue, drop,
;       ldglobal, stglobal, pusht, iret, halt.
; tests: wrreg
; max-steps: 300000
; end: halt
; expect: epc    0x00000078
; expect: cause  0x00000010
; expect: status 0x00000000
; expect: stack  0x00000006 0x0000000e
        .org 0x000
        jmp main                ; 0x00 reset
        .org 0x040
        jmp handler             ; 0x40 vblank
main:   pushraw vars            ; 0x44
        wrreg gb                ; 0x48
        pushi 20000             ; 0x4c
loop:   pushi 1                 ; 0x50
        fxsub                   ; 0x54
        dup                     ; 0x58
        pushi 0                 ; 0x5c
        fxgt                    ; 0x60
        brtrue loop             ; 0x64
        drop                    ; 0x68
        ldglobal 0              ; 0x6c  NIL: not taken while IE = 0
        pushraw 1               ; 0x70
        wrreg status            ; 0x74  IE = 1
        ldglobal 0              ; 0x78  T: taken just before this
        pushraw 0
        wrreg status
        halt
handler:
        pusht
        stglobal 0
        iret
vars:   .word 6                 ; flag = NIL
