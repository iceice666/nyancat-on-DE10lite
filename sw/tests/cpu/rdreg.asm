; rdreg: push a system register. Only the registers that have a value
; after reset are read here (sp, fp, tvec, status); wrreg.asm reads the rest.
; rdreg sp pushes SP from *before* the instruction: the first one pushes
; 0x00010000 (empty stack), the second 0x00010004.
; Uses: halt.
; tests: rdreg
; end: halt
; expect: stack  0x00010000 0x00010004 0x00000000 0x00000000 0x00000000
        rdreg sp
        rdreg sp
        rdreg fp
        rdreg tvec
        rdreg status
        halt
