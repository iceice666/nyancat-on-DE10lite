; argc: push the current frame's argument count as a FIXNUM.
; call with 3 args -> 3 -> 0x18. (The frame header keeps it raw: 0x3.)
; Uses: pushnil, wrreg, pushi, call, halt.
; tests: argc
; end: halt
; expect: stack  0x00000018 0x00000010 0x00000008 0x00000000 0x00000006 0x00000018 0x00000003 0x00000018
        pushnil                 ; 0x00
        wrreg env               ; 0x04
        pushi 3                 ; 0x08  arg2
        pushi 2                 ; 0x0c  arg1
        pushi 1                 ; 0x10  arg0
        call func, 3            ; 0x14
        halt                    ; 0x18  not reached
func:   argc
        halt
