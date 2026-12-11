; store_abs a: pop a value into the fixed address a.
; One store to a number (0x8000), one to a label; read both back.
; Uses: pushraw, pushi, load_abs, halt.
; tests: store_abs
; end: halt
; expect: stack  0x00004321 0xfffffff8
        pushraw 0x4321
        store_abs 0x8000
        pushi -1
        store_abs buf
        load_abs 0x8000
        load_abs buf
        halt
buf:    .word 0
