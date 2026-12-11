; pushraw: zero-extend the 16-bit operand and push it with no tag.
; 0xffff must become 0x0000ffff (zero, not sign, extension).
; A label works too: `here` is at address 0x0c.
; Uses: halt.
; tests: pushraw
; end: halt
; expect: stack  0x00000000 0x00001234 0x0000ffff 0x0000000c
        pushraw 0               ; 0x00
        pushraw 0x1234          ; 0x04
        pushraw 0xffff          ; 0x08
here:   pushraw here            ; 0x0c
        halt
