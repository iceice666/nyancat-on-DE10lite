; wrreg sp: switch between two operand stacks and back, twice.
; Stack A is the reset stack at 0x10000, stack B starts at 0x8000.
; After every switch the top of the new stack must be right. With a TOS
; cache this checks that wrreg sp writes the old top back to memory and
; then loads (or marks empty) the new top (spec, implementation note 7).
;
;   A: 1 2            save A's SP (0x10008), switch to B
;   B: 7 8            switch back to A
;   A: 1+2 = 3        save A's SP (0x10004), switch to B (SP 0x8008)
;   B: 7+8 = 15       switch back to A
;   A: 3, then load_abs B's result from 0x8000 -> 3 15
;
; Ends on stack A, so the emulator's stack dump is defined.
; Uses: pushi, pushraw, rdreg, store_abs, load_abs, fxadd, halt.
; tests: wrreg
; end: halt
; expect: sp     0x00010008
; expect: stack  0x00000018 0x00000078
        pushi 1
        pushi 2
        rdreg sp                ; pushes 0x10008, the SP before rdreg
        store_abs save_a        ; SP is 0x10008 again
        pushraw 0x8000
        wrreg sp                ; to B
        pushi 7
        pushi 8
        load_abs save_a
        wrreg sp                ; to A, B keeps 7 8
        fxadd                   ; A: 3
        rdreg sp                ; 0x10004
        store_abs save_a
        pushraw 0x8008
        wrreg sp                ; to B
        fxadd                   ; B: 15 at 0x8000
        load_abs save_a
        wrreg sp                ; to A
        load_abs 0x8000         ; B's result
        halt
save_a: .word 0
