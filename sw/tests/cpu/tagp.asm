; tagp t: T if the value's tag is t, else NIL.
;   5 fixnum? T,  NIL special? T,  NIL fixnum? NIL,
;   CODE code? T,  closure ptr cons? NIL
; Uses: pushi, pushnil, pushcode, pushptr, halt.
; tests: tagp
; end: halt
; expect: stack  0x0000000e 0x0000000e 0x00000006 0x0000000e 0x00000006
        pushi 5
        tagp fixnum
        pushnil
        tagp special
        pushnil
        tagp fixnum
        pushcode 1
        tagp code
        pushptr closure, 0x40
        tagp cons
        halt
