; .word puts 32-bit words as they are: numbers, several on a line, labels
        jmp main
data:   .word 0x12345678
        .word 0, 1, 0xffffffff
        .word data, main
main:   pushraw data
        halt
