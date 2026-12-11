; pushspecial: push (n << 3) | 0b110.
;   nil 0x06, true 0x0e, unbound 0x16, eof 0x1e
; The four aliases (pushnil, pusht, pushunbound, pusheof) are the same
; opcode, so they must give the same four values.
; Uses: halt.
; tests: pushspecial
; end: halt
; expect: stack  0x00000006 0x0000000e 0x00000016 0x0000001e 0x00000006 0x0000000e 0x00000016 0x0000001e
        pushspecial nil
        pushspecial true
        pushspecial unbound
        pushspecial eof
        pushnil
        pusht
        pushunbound
        pusheof
        halt
