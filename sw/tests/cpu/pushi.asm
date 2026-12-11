; pushi: sign-extend the 16-bit immediate, shift left 3, push (a FIXNUM).
; Checks 0, 1, -1 and both ends of the S16 range.
;   1      -> 0x00000008
;   -1     -> 0xfffffff8   (sign extension)
;   32767  -> 0x0003fff8
;   -32768 -> 0xfffc0000
; Uses: halt.
; tests: pushi
; end: halt
; expect: sp     0x00010014
; expect: stack  0x00000000 0x00000008 0xfffffff8 0x0003fff8 0xfffc0000
        pushi 0
        pushi 1
        pushi -1
        pushi 32767
        pushi -32768
        halt
