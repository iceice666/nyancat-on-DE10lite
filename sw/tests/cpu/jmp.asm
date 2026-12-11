; jmp: PC = operand. One jump to a label, one to a plain number.
; The two `pushi 9` must be skipped.
; Uses: pushi, halt.
; tests: jmp
; end: halt
; expect: halt at 0x00000018
; expect: stack  0x00000008 0x00000018
        pushi 1                 ; 0x00
        jmp skip                ; 0x04
        pushi 9                 ; 0x08  skipped
skip:   pushi 3                 ; 0x0c
        jmp 0x0018              ; 0x10
        pushi 9                 ; 0x14  skipped
        halt                    ; 0x18
