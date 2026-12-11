; instruction names ignore case; label and .equ names do not
        .equ  N, 1
        .equ  n, 2
        HALT
        PushI 5
        FXADD
        Jmp_Star
Loop:   nop
loop:   NOP
        JMP Loop
        jmp loop
        pushi N
        pushi n
