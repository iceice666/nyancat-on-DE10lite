; jmp_star: pop a raw address and jump there.
; The address is popped, so only the 1 from the target is left.
; Uses: pushraw, pushi, halt.
; tests: jmp_star
; end: halt
; expect: halt at 0x00000014
; expect: stack  0x00000008
        pushraw target          ; 0x00
        jmp_star                ; 0x04
        pushi 9                 ; 0x08  skipped
        halt                    ; 0x0c  skipped
target: pushi 1                 ; 0x10
        halt                    ; 0x14
