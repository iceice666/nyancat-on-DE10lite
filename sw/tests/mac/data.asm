; 64 signed bytes per vector, low lane first. i = 1..16.
.org 0
        jmp start
.org 0x400
; X[i] = (i, -i, 127, -128)
x:
        .word 0x807fff01
        .word 0x807ffe02
        .word 0x807ffd03
        .word 0x807ffc04
        .word 0x807ffb05
        .word 0x807ffa06
        .word 0x807ff907
        .word 0x807ff808
        .word 0x807ff709
        .word 0x807ff60a
        .word 0x807ff50b
        .word 0x807ff40c
        .word 0x807ff30d
        .word 0x807ff20e
        .word 0x807ff10f
        .word 0x807ff010
; W[i] = (i, 2, -1, 1)
w:
        .word 0x01ff0201
        .word 0x01ff0202
        .word 0x01ff0203
        .word 0x01ff0204
        .word 0x01ff0205
        .word 0x01ff0206
        .word 0x01ff0207
        .word 0x01ff0208
        .word 0x01ff0209
        .word 0x01ff020a
        .word 0x01ff020b
        .word 0x01ff020c
        .word 0x01ff020d
        .word 0x01ff020e
        .word 0x01ff020f
        .word 0x01ff0210
start:
