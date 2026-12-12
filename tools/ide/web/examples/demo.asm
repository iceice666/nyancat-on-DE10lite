; demo.asm: a small program to try the IDE with.
;
; 1. Prints sum(1) .. sum(5) with `out` (1, 3, 6, 10, 15). `sum` calls
;    itself, so the call stack grows: step into it with F11 and watch the
;    Call stack and Stack panels.
; 2. Then draws colored bands on the screen forever, one frame at a time,
;    and asks for a swap at each vblank. Press F5 and watch the Screen panel.
;
; Keys: Ctrl+Enter assemble and load, F5 run / pause, F10 step over,
; F11 step, Shift+F11 step out. Click an address in the listing to set a
; breakpoint.

        .org 0x000
        jmp main                ; reset entry

; ----- part 1: recursion and out -----
main:   pushnil
        wrreg env               ; call saves ENV, so give it a value first
        pushi 1                 ; n = 1
next_n: dup
        call sum, 1             ; ( n -- n sum(n) )
        out                     ; print sum(n)
        pushi 1
        fxadd                   ; n = n + 1
        dup
        pushi 6
        fxlt
        brtrue next_n           ; while n < 6
        drop

; ----- part 2: draw frames -----
        pushi 0                 ; frame number f
frame:  dup
        call draw, 1            ; ( f -- f nil )
        drop
        pushraw 1
        store_abs 0xFF48        ; ask for a swap at the next vblank
wait:   load_abs 0xFF48         ; reads 1 until the swap happened
        pushraw 0
        req
        brnil wait
        pushi 1
        fxadd                   ; f = f + 1
        jmp frame

; sum(n) = n + sum(n - 1), sum(0) = 0. Argument and result are FIXNUMs.
sum:    ldarg 0
        pushi 0
        fxeq
        brnil sum_more
        pushi 0
        ret
sum_more:
        ldarg 0
        ldarg 0
        pushi 1
        fxsub
        call sum, 1             ; sum(n - 1)
        fxadd
        ret

; draw(f): fills the back buffer with 15 bands of 8 rows each.
; Band b gets color (b + f) & 15, so the bands move by one each frame.
draw:   enter 2                 ; local 0 = address, local 1 = row
        pushraw 1
        pushraw 20
        rshl                    ; 0x0010_0000, the frame buffer
        stlocal 0
        pushraw 0
        stlocal 1
row:    ldarg 0
        fixraw                  ; f as a raw number
        ldlocal 1
        pushraw 3
        rshr                    ; band = row >> 3
        radd
        pushraw 15
        rand                    ; color = (band + f) & 15
        pushraw 2
        rshl
        pushraw colors
        radd
        load_32                 ; the word of 8 pixels in that color
        pushraw 20              ; 20 words in a row
fill:   ldlocal 0               ; ( pixels count -- )
        pick 2
        store_32                ; [address] = pixels
        ldlocal 0
        pushraw 4
        radd
        stlocal 0               ; address = address + 4
        pushraw 1
        rsub                    ; count = count - 1
        dup
        pushraw 0
        req
        brnil fill
        drop
        drop
        ldlocal 1
        pushraw 1
        radd
        dup
        stlocal 1               ; row = row + 1
        pushraw 120
        rult
        brtrue row              ; while row < 120
        pushnil
        ret

; One word of 8 pixels for each of the 16 colors.
colors: .word 0x00000000, 0x11111111, 0x22222222, 0x33333333
        .word 0x44444444, 0x55555555, 0x66666666, 0x77777777
        .word 0x88888888, 0x99999999, 0xAAAAAAAA, 0xBBBBBBBB
        .word 0xCCCCCCCC, 0xDDDDDDDD, 0xEEEEEEEE, 0xFFFFFFFF
