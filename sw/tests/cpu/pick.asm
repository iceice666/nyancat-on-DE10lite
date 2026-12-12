; pick n: copy the value n places below the top. pick 0 is dup.
; 1 2 3, pick 0 -> 1 2 3 3, pick 3 -> 1 2 3 3 1
; Uses: pushi, halt.
; tests: pick
; end: halt
; expect: stack  0x00000008 0x00000010 0x00000018 0x00000018 0x00000008
        pushi 1
        pushi 2
        pushi 3
        pick 0
        pick 3
        halt
