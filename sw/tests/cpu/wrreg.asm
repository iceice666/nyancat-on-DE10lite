; wrreg: pop a value into a system register; read it back with rdreg.
; Covers hp, hl, gb, env, epc, cause, status, fp. (sp has its own
; test, wrreg_sp.asm; tvec is read-only, see trap_invalid_wrreg_tvec.asm.)
; status: writing 3 sets IE = 1 only; bit 1 (in_trap) is read-only,
; so the read gives 1. IE and FP are put back to 0 before halt.
; Uses: pushraw, pushnil, rdreg, halt.
; tests: wrreg
; end: halt
; expect: sp     0x00010020
; expect: fp     0x00000000
; expect: hp     0x00002000
; expect: hl     0x00003000
; expect: env    0x00000006
; expect: epc    0x00000123
; expect: cause  0x00000080
; expect: gb     0x00004000
; expect: status 0x00000000
; expect: stack  0x00002000 0x00003000 0x00004000 0x00000006 0x00000123 0x00000080 0x00000001 0x00000800
        pushraw 0x2000
        wrreg hp
        rdreg hp
        pushraw 0x3000
        wrreg hl
        rdreg hl
        pushraw 0x4000
        wrreg gb
        rdreg gb
        pushnil
        wrreg env
        rdreg env
        pushraw 0x0123
        wrreg epc
        rdreg epc
        pushraw 0x0080
        wrreg cause
        rdreg cause
        pushraw 3
        wrreg status
        rdreg status
        pushraw 0
        wrreg status
        pushraw 0x0800
        wrreg fp
        rdreg fp
        pushraw 0
        wrreg fp
        halt
