; pushcode: push (address << 3) | 0b101, a tagged CODE value.
;   0x0100 -> 0x00000805
;   0xffff -> 0x0007fffd
;   target (0x0c) -> 0x00000065
; Uses: halt.
; tests: pushcode
; end: halt
; expect: stack  0x00000805 0x0007fffd 0x00000065
        pushcode 0x0100         ; 0x00
        pushcode 0xffff         ; 0x04
        pushcode target         ; 0x08
target: halt                    ; 0x0c
