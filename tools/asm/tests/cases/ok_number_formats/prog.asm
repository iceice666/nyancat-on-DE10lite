; decimal, 0x hex and 0b binary numbers, with and without a minus sign
        pushi 0x10
        pushi 0xAb
        pushi 0b101
        pushi -0x10
        pushi -0b11
        pushraw 0xFFFF
        pick 0b11111111
        pushi 1000
