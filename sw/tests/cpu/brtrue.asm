; brtrue: pop the condition; jump if it is not NIL. Always pops.
;   T        -> jump      (skips pushi 9)
;   NIL      -> no jump   (pushi 2 runs)
;   FIXNUM 0 -> jump      (0 is not NIL; skips pushi 9)
; Uses: pusht, pushnil, pushi, halt.
; tests: brtrue
; end: halt
; expect: halt at 0x00000028
; expect: stack  0x00000008 0x00000010
        pusht                   ; 0x00
        brtrue t1               ; 0x04  taken
        pushi 9                 ; 0x08  skipped
t1:     pushi 1                 ; 0x0c
        pushnil                 ; 0x10
        brtrue t2               ; 0x14  not taken
        pushi 2                 ; 0x18
t2:     pushi 0                 ; 0x1c
        brtrue t3               ; 0x20  taken
        pushi 9                 ; 0x24  skipped
t3:     halt                    ; 0x28
