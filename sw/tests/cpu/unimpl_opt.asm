; UNIMPL (cause 9) from all 11 [opt] instructions, which the min-profile
; CPU does not implement. The handler counts each one in global 0 and
; skips it: EPC = EPC + 4, then iret. Every fault is precise, so the
; marker 1 is the only thing on the stack the whole time, and the
; instructions' own stack effects (out pops, in pushes, ...) never happen.
; At the end: marker 1, count 11 (0x58). EPC was last set to 0x60.
; Note: EPC + 4 uses `pushraw 4`. The spec's handler example writes
; `pushi 4`, but pushi pushes the FIXNUM 4 = 0x20, which would skip 8 words.
; Uses: jmp, pushraw, wrreg, pushi, ldglobal, stglobal, fxadd, rdreg,
;       radd, iret, halt.
; tests: fxadd
; end: halt
; expect: halt at 0x00000064
; expect: cause  0x00000009
; expect: epc    0x00000060
; expect: status 0x00000000
; expect: stack  0x00000008 0x00000058
        .org 0x000
        jmp main                ; 0x00 reset
        .org 0x024
        jmp handler             ; 0x24 unimpl
main:   pushraw count           ; 0x28
        wrreg gb                ; 0x2c
        pushi 1                 ; 0x30  marker
        in                      ; 0x34
        out                     ; 0x38
        fxmul                   ; 0x3c
        fxdiv                   ; 0x40
        fxmod                   ; 0x44
        tailcall main, 0        ; 0x48
        tailcallc 0             ; 0x4c
        load_8                  ; 0x50
        load_16                 ; 0x54
        store_8                 ; 0x58
        store_16                ; 0x5c
        ldglobal 0              ; 0x60
        halt                    ; 0x64
handler:
        ldglobal 0
        pushi 1
        fxadd
        stglobal 0              ; count = count + 1
        rdreg epc
        pushraw 4
        radd
        wrreg epc               ; skip the instruction
        iret
count:  .word 0
