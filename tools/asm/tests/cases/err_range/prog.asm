; numbers outside the range of the operand type
        pick 256
        callc -1
        jmp 65536
        pushraw -1
        pushi 32768
        pushi -32769
        call 0x10, 256
        ldglobal 0x10000
        pick 255
        pushi -32768
