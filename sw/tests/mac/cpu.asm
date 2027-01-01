; Keep the running sum as a FIXNUM. Load each packed word once per group.
        pushi 0
        pushraw 0
        store_abs offset
cpu.group:
        load_abs offset
        pushraw x
        radd
        load_32
        store_abs packed_x
        load_abs offset
        pushraw w
        radd
        load_32
        store_abs packed_w

; Shift each byte to bits 31:24, then sign-extend before tagging.
        load_abs packed_x
        pushraw 24
        rshl
        pushraw 24
        rsar
        rawfix
        load_abs packed_w
        pushraw 24
        rshl
        pushraw 24
        rsar
        rawfix
        fxmul
        fxadd

        load_abs packed_x
        pushraw 16
        rshl
        pushraw 24
        rsar
        rawfix
        load_abs packed_w
        pushraw 16
        rshl
        pushraw 24
        rsar
        rawfix
        fxmul
        fxadd

        load_abs packed_x
        pushraw 8
        rshl
        pushraw 24
        rsar
        rawfix
        load_abs packed_w
        pushraw 8
        rshl
        pushraw 24
        rsar
        rawfix
        fxmul
        fxadd

        load_abs packed_x
        pushraw 24
        rsar
        rawfix
        load_abs packed_w
        pushraw 24
        rsar
        rawfix
        fxmul
        fxadd

        load_abs offset
        pushraw 4
        radd
        dup
        store_abs offset
        pushraw 64
        req
        brnil cpu.group
        fixraw
        jmp finish
offset:   .word 0
packed_x: .word 0
packed_w: .word 0
