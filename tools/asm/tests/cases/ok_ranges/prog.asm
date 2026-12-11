; the smallest and largest value of each operand type (S16, U16, U8)
        pushi -32768
        pushi 32767
        pushi -1
        pushi 0
        pushraw 65535
        pushraw 0
        jmp 0xffff
        pick 255
        pick 0
        call 0xffff, 255
        alloc vector, 65535
        ldglobal 65535
