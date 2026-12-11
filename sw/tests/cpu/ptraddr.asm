; ptraddr: pointer -> raw address (clear the low 3 bits).
; Works for cons, object and closure pointers.
; Uses: pushptr, halt.
; tests: ptraddr
; end: halt
; expect: stack  0x00000040 0x00001238 0x0000fff8
        pushptr cons, 0x0040
        ptraddr
        pushptr object, 0x1238
        ptraddr
        pushptr closure, 0xfff8
        ptraddr
        halt
