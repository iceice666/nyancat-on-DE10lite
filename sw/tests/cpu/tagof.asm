; tagof: push the tag of a value as a FIXNUM: (value & 7) << 3.
;   FIXNUM 5 -> 0,  NIL -> 6 (0x30),  CODE -> 5 (0x28),  cons ptr -> 1 (0x08)
; Uses: pushi, pushnil, pushcode, pushptr, halt.
; tests: tagof
; end: halt
; expect: stack  0x00000000 0x00000030 0x00000028 0x00000008
        pushi 5
        tagof
        pushnil
        tagof
        pushcode 1
        tagof
        pushptr cons, 0x40
        tagof
        halt
