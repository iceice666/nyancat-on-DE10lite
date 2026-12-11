; load_32: ... raw_address -- ... word. The word is pushed as it is.
; Uses: pushraw, halt.
; tests: load_32
; end: halt
; expect: stack  0x12345678 0xdeadbeef
        pushraw d0
        load_32
        pushraw d1
        load_32
        halt
d0:     .word 0x12345678
d1:     .word 0xdeadbeef
