; fixraw: FIXNUM -> raw (arithmetic shift right 3).
;   5 (0x28) -> 5,  -3 (0xffffffe8) -> 0xfffffffd (sign kept)
; Uses: pushi, halt.
; tests: fixraw
; end: halt
; expect: stack  0x00000005 0xfffffffd
        pushi 5
        fixraw
        pushi -3
        fixraw
        halt
