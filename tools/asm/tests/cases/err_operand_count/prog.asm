; too few or too many operands
        halt 1
        pushi
        pushi 1, 2
        call 0x10
        alloc vector
        settag
        nop
