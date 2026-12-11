; argref: ... index -- ... argument[index], index is a FIXNUM taken
; from the stack at run time (ldarg has it in the instruction).
; arg0 = 1, arg2 = 3.
; Uses: pushnil, wrreg, pushi, call, halt.
; tests: argref
; end: halt
; expect: stack  0x00000018 0x00000010 0x00000008 0x00000000 0x00000006 0x00000018 0x00000003 0x00000008 0x00000018
        pushnil                 ; 0x00
        wrreg env               ; 0x04
        pushi 3                 ; 0x08  arg2
        pushi 2                 ; 0x0c  arg1
        pushi 1                 ; 0x10  arg0
        call func, 3            ; 0x14
        halt                    ; 0x18  not reached
func:   pushi 0
        argref
        pushi 2
        argref
        halt
