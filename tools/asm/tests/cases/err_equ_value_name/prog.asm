; an .equ value that is a name instead of a number
        .equ A, 1
        .equ B, A
here:   nop
        .equ C, here
        .equ D, D
        .equ E, nope
        pushi A
        halt
