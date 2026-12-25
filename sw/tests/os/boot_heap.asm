; The first task has no heap yet: HP = HL = 0, so the first allocation is
; HEAP_FULL (cause 5) and not a write to a wrong place.
; Change this test when docs/os.md 3e gives the task a heap.
; end: halt
; expect: cause  0x00000005
nyan.start:
        pushi 1
        pushi 2
        cons
        halt
