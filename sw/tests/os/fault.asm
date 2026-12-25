; A fault in the program: no handler is installed for causes 1 to 9
; (docs/os.md 4a), so the machine stops with the cause of the fault.
; TYPE_ERROR is 1.
; end: halt
; expect: cause  0x00000001
; expect: status 0x00000003
nyan.start:
        pushi 1
        pushnil
        fxadd
        jmp nyan.start          ; not reached
