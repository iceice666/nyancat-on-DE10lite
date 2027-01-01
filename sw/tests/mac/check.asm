; Preserve the raw result on stack. LEDR[1] = pass, LEDR[2] = fail.
finish:
        dup
        pushi -2856
        fixraw
        req
        brnil failed
        pushraw 2
        store_abs 0xff08
        halt
failed:
        pushraw 4
        store_abs 0xff08
        halt
