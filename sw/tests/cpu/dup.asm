; dup: ... a -- ... a a
; Copies the top. The value under it must not change.
; Uses: pushi, halt.
; tests: dup
; end: halt
; expect: sp     0x0001000c
; expect: stack  0x00000008 0x00000028 0x00000028
        pushi 1
        pushi 5
        dup
        halt
