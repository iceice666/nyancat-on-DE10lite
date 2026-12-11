; a label and an .equ may have the same name; defining both is not an error,
; and operands that take only numbers use the .equ
        .equ  N, 5
N:      pushi N
        ldglobal N
        pick N
        call 0x10, N
        halt
