; a name that is both a label and an .equ, used where both are accepted;
; the operands that take only numbers (lines 9-11) use the .equ and are correct
        .equ  X, 4
X:      nop
        jmp X
        call X, 0
        pushptr cons, X
        .word X
        pushi X
        ldglobal X
        call 0x10, X
        halt
