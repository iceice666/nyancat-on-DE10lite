; OVERFLOW (cause 2) from fxadd: the largest FIXNUM (2^28 - 1, tagged
; 0x7ffffff8) plus 1. Built with rshr and rawfix because pushi only
; reaches 16 bits. Precise: both operands stay; EPC = the fxadd.
; Uses: jmp, pushi, pushraw, rshr, rawfix, rdreg, halt.
; tests: fxadd
; end: halt
; expect: cause  0x00000002
; expect: epc    0x00000020
; expect: stack  0x7ffffff8 0x00000008 0x00000002 0x00000020
        .org 0x000
        jmp main                ; 0x00 reset
        .org 0x008
        jmp handler             ; 0x08 overflow
main:   pushi -1                ; 0x0c  0xfffffff8
        pushraw 4               ; 0x10
        rshr                    ; 0x14  0x0fffffff
        rawfix                  ; 0x18  0x7ffffff8
        pushi 1                 ; 0x1c
        fxadd                   ; 0x20  -> OVERFLOW
        halt
handler:
        rdreg cause
        rdreg epc
        halt
