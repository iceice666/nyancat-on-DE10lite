; an .equ name can be used before its .equ line
        pushi LATER
        pick LATER
        jmp TARGET
        .equ LATER, 7
        .equ TARGET, 0x20
