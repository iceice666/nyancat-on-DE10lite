; a name in an operand that accepts only numbers, with no .equ and no label of that name
        .equ N, 1
        pushi NOPE
        pick NOPE
        ldglobal NOPE
        call 0x10, NOPE
        alloc vector, NOPE
        pushi n
        pushi N
        pushi LATER
        .equ LATER, 2
