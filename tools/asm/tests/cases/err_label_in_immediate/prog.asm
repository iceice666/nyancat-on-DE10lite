; a label in an operand that accepts only numbers
here:   nop
        pushi here
        ldglobal here
        pick here
        call here, here
        alloc vector, here
        jmp here
