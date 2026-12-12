; pushptr tag, addr: push addr | tag. Only cons (1), object (2) and
; closure (3) are allowed, and addr must be a multiple of 8.
;   cons,    0x0040 -> 0x00000041
;   object,  0x1238 -> 0x0000123a
;   closure, 0xfff8 -> 0x0000fffb
; Uses: halt.
; tests: pushptr
; end: halt
; expect: stack  0x00000041 0x0000123a 0x0000fffb
        pushptr cons, 0x0040
        pushptr object, 0x1238
        pushptr closure, 0xfff8
        halt
