; brnil: pop the condition; jump if it is NIL. Always pops.
;   NIL      -> jump      (skips pushi 9)
;   T        -> no jump   (pushi 2 runs)
;   FIXNUM 0 -> no jump   (0 is not NIL; pushi 3 runs)
; Uses: pushnil, pusht, pushi, halt.
; tests: brnil
; end: halt
; expect: halt at 0x00000028
; expect: stack  0x00000008 0x00000010 0x00000018
        pushnil                 ; 0x00
        brnil t1                ; 0x04  taken
        pushi 9                 ; 0x08  skipped
t1:     pushi 1                 ; 0x0c
        pusht                   ; 0x10
        brnil t2                ; 0x14  not taken
        pushi 2                 ; 0x18
t2:     pushi 0                 ; 0x1c
        brnil t3                ; 0x20  not taken
        pushi 3                 ; 0x24
t3:     halt                    ; 0x28
