; labels: forward and backward references, a label on its own line, a label
; on the same line as an instruction, two labels at one address, the allowed
; name characters, and a label after the last instruction
start:
        jmp ahead           ; forward reference
back:   nop
first:
second:
        brnil back          ; backward reference
ahead:  brtrue second
        call first, 0
        pushraw a.b_c1
        pushcode back
        pushptr cons, end   ; end is after the last instruction
        makeclosure start
        load_abs ahead
        store_abs second
        tailcall back, 1
a.b_c1: jmp start
_x9:    jmp _x9
end:
