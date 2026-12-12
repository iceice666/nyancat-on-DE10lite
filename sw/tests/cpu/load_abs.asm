; load_abs a: push the word at the fixed address a (a label here).
; Uses: halt.
; tests: load_abs
; end: halt
; expect: stack  0x12345678 0xdeadbeef
        load_abs d0
        load_abs d1
        halt
d0:     .word 0x12345678
d1:     .word 0xdeadbeef
