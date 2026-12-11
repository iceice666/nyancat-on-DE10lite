; rawfix: raw -> FIXNUM (shift left 3).
;   5 -> 0x28
;   0xfffffff8 (-8 as raw) -> -64 = 0xffffffc0
; Overflow (raw outside 29 bits) is trap_overflow_rawfix.asm.
; Uses: pushraw, pushi, halt.
; tests: rawfix
; end: halt
; expect: stack  0x00000028 0xffffffc0
        pushraw 5
        rawfix
        pushi -1
        rawfix
        halt
