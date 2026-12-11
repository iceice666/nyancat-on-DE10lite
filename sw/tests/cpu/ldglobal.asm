; ldglobal n: push the word at GB + 4*n.
; GB points at a 3-word table; slots 0 and 2 are read.
; Uses: pushraw, wrreg, halt.
; tests: ldglobal
; end: halt
; expect: gb     0x00000014
; expect: stack  0x00000011 0x00000033
        pushraw table           ; 0x00
        wrreg gb                ; 0x04
        ldglobal 0              ; 0x08
        ldglobal 2              ; 0x0c
        halt                    ; 0x10
table:  .word 0x11, 0x22, 0x33  ; 0x14
