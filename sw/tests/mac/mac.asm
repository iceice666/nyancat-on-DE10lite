; Proposed MMIO map. Stack at loop head: byte offset (0, 4, ..., 60).
.equ MAC_CLEAR,  0xff78
.equ MAC_RESULT, 0xff7c
.equ MAC_X,      0xff80
.equ MAC_W,      0xffc0
        pushraw 0
        store_abs MAC_CLEAR
        pushraw 0
mac.group:
        dup
        pushraw MAC_X
        radd
        over
        pushraw x
        radd
        load_32
        store_32
; Writing W consumes the X just written at the same index.
        dup
        pushraw MAC_W
        radd
        over
        pushraw w
        radd
        load_32
        store_32
        pushraw 4
        radd
        dup
        pushraw 64
        req
        brnil mac.group
        drop
        load_abs MAC_RESULT
        jmp finish
