; too few or too many operands, including an alias given operands
        halt 1
        pushi
        pushi 1, 2
        call 0x10
        alloc vector
        settag
        nop
        pushnil 1
        pusht nil
        pusheof 1, 2
        pushunbound
