; 從 10 數到 0，然後停住
        .equ  START, 10

main:
        pushi START
count.loop:
        pushi 1
        fxsub                ; n = n - 1
        dup
        pushi 0
        fxgt                 ; n > 0 嗎
        brtrue count.loop
        drop
        halt
