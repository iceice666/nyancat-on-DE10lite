; codeaddr: CODE value -> raw address (shift right 3).
;   pushcode 0x0123 -> 0x123,  pushcode 0xffff -> 0xffff
; Uses: pushcode, halt.
; tests: codeaddr
; end: halt
; expect: stack  0x00000123 0x0000ffff
        pushcode 0x0123
        codeaddr
        pushcode 0xffff
        codeaddr
        halt
