; a label that is never defined; label names are case-sensitive
main:   jmp mian
        call helper, 0
        .word nowhere
        jmp main
        jmp Main
