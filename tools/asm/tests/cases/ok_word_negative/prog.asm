; a negative .word value is stored as its 32-bit two's complement
        .equ NEG, -2
        .word -1
        .word -0x80000000, 0x7fffffff
        .word -0x10
        .word NEG
