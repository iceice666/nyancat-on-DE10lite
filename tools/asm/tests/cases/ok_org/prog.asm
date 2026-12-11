; .org skips ahead; the hole is filled with halt. .org to the current
; address is allowed
        .org 0
        jmp main
        .org 0x10
        nop
        .org 0x14
main:   halt
        .org 0x20
        pushi 1
