; a .word value that does not fit in 32 bits
        .word 0xffffffff
        .word -0x80000000
        .word 0x100000000
        .word -0x80000001
        .equ BIG, 0x100000000
        .word BIG
        halt
