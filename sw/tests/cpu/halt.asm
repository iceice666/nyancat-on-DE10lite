; halt: stop the CPU.
; The program is one halt at the reset entry (PC = 0 after reset).
; Nothing else runs, so every register keeps its reset value.
; Uses: nothing else. This is the first test to bring up.
; tests: halt
; end: halt
; expect: halt at 0x00000000
; expect: sp     0x00010000
; expect: fp     0x00000000
; expect: status 0x00000000
; expect: stack  (empty)
        halt
