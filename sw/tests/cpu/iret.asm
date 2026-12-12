; iret outside a trap: PC = EPC, nothing else (spec v0.2.4: iret does not
; check in_trap; the OS uses this to start its first task).
; Uses: pushraw, wrreg, pushi, halt.
; tests: iret
; end: halt
; expect: halt at 0x00000014
; expect: status 0x00000000
; expect: stack  0x00000008
        pushraw target          ; 0x00
        wrreg epc               ; 0x04
        iret                    ; 0x08
        pushi 9                 ; 0x0c  skipped
target: pushi 1                 ; 0x10
        halt                    ; 0x14
