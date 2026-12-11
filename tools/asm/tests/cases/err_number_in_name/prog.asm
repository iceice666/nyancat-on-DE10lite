; a number in an operand that takes a name of a [fields.*] table
        .equ R, 3
        trap 129
        trap 0x80
        rdreg 3
        settag 0
        pushspecial 0
        allocv 1
        pushptr 1, 0
        alloc 7, 1
        rdreg R
        trap user
        rdreg sp
