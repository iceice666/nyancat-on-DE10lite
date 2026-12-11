; store_32: ... raw_address value -- ... (the address is the deeper one).
; Writes two words and reads them back with load_32. Both are popped,
; so after the two stores the stack is empty again.
; Uses: pushraw, pushi, load_32, halt.
; tests: store_32
; end: halt
; expect: sp     0x00010008
; expect: stack  0x00001234 0xfffffff8
        pushraw 0x8000
        pushraw 0x1234
        store_32
        pushraw 0x8004
        pushi -1
        store_32
        pushraw 0x8000
        load_32
        pushraw 0x8004
        load_32
        halt
