; UNIMPL (cause 9) from opcodes the spec does not define (v0.2.4: every
; unknown or reserved opcode is UNIMPL). Same counting handler as
; unimpl_opt.asm. Eight words, one from each reserved gap:
;   0x08 system gap, 0x1b stack gap, 0x2c raw ALU, 0x82 FIXNUM ALU,
;   0x49 control (kept for call/cc), 0x7f frames, 0xc0 and 0xff (11xxxxxx)
; At the end: marker 1, count 8 (0x40). EPC was last set to 0x54.
; Uses: jmp, pushraw, wrreg, pushi, ldglobal, stglobal, fxadd, rdreg,
;       radd, iret, halt.
; tests: fxadd
; end: halt
; expect: halt at 0x00000058
; expect: cause  0x00000009
; expect: epc    0x00000054
; expect: status 0x00000000
; expect: stack  0x00000008 0x00000040
        .org 0x000
        jmp main                ; 0x00 reset
        .org 0x024
        jmp handler             ; 0x24 unimpl
main:   pushraw count           ; 0x28
        wrreg gb                ; 0x2c
        pushi 1                 ; 0x30  marker
        .word 0x08000000        ; 0x34
        .word 0x1b000000        ; 0x38
        .word 0x2c000000        ; 0x3c
        .word 0x82000000        ; 0x40
        .word 0x49000000        ; 0x44
        .word 0x7f000000        ; 0x48
        .word 0xc0000000        ; 0x4c
        .word 0xff000000        ; 0x50
        ldglobal 0              ; 0x54
        halt                    ; 0x58
handler:
        ldglobal 0
        pushi 1
        fxadd
        stglobal 0              ; count = count + 1
        rdreg epc
        pushraw 4
        radd
        wrreg epc               ; skip the word
        iret
count:  .word 0
