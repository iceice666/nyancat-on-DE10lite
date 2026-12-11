; .equ names stand for numbers in every kind of number operand and in .word;
; an .equ line takes no space
        .equ  G, 3
        .equ  BIG, 0xffff
        .equ  NEG, -2
        .equ  SMALL, 200
        .equ  T.addr_1, 0x0100
        ldglobal G
        stglobal BIG
        pushi NEG
        pick SMALL
        call T.addr_1, SMALL
        jmp T.addr_1
        alloc vector, G
        pushptr object, BIG
        .word G, BIG
