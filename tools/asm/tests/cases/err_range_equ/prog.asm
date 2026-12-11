; an .equ value is checked where it is used
        .equ  BIG, 300
        .equ  NEG, -1
        pushi BIG
        pick BIG
        jmp NEG
