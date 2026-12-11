; after everything is placed, a 16-bit target above 0xFFFF is an error
        jmp far
        call far, 0
        .word far
        .org 0x10000
far:    halt
