; settag t: result = (value & ~7) | t. No checks at all.
;   FIXNUM 5 (0x28), char    -> 0x2c
;   raw 0x1237,      cons    -> 0x1231
;   object 0x40,     fixnum  -> 0x40
; Uses: pushi, pushraw, pushptr, halt.
; tests: settag
; end: halt
; expect: stack  0x0000002c 0x00001231 0x00000040
        pushi 5
        settag char
        pushraw 0x1237
        settag cons
        pushptr object, 0x40
        settag fixnum
        halt
