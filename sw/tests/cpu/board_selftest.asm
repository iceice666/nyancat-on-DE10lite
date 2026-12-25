; Self-test for the board: checks every batch-1 instruction and shows the
; result on the seven-segment displays, so no testbench is needed.
;
;   HEX5-2  HEX1-0         meaning
;   PASS    28             all 40 tests passed
;   FAIL    test number    this test got a wrong result
;   Er cc   test number    a trap that the test does not expect, cause cc
;   (dark)  test number    stopped inside this test: LEDR[9] on = halted
;                          (double fault), off = still running or hung
;
; The numbers are hexadecimal. LEDR shows the test number in binary too.
; HEX5-2 have their reset value until the end. Each test writes its number
; first, so the display is right even when the CPU stops in the middle.
; The tests go from simple to complex, so an early failure is a basic one.
; "tests:" names all batch-1 instructions. The constants at the end are
; values that do not fit in the 16 bits of pushraw.
;
; 01 store_abs to HEX and LEDR, nop, jmp
; 02 brnil, brtrue
; 03 req
; 04 rdreg sp, load_abs
; 05 pushi, pushraw
; 06 pushspecial
; 07 pushcode, pushptr
; 08 dup, drop
; 09 swap, over
; 0A rot, pick
; 0B eight values through the stack in RAM
; 0C radd, rsub
; 0D rand, ror, rxor, rnot
; 0E rshl, rshr, rsar
; 0F rult, rslt
; 10 fxadd, fxsub, fxneg
; 11 fxeq, fxlt, fxle, fxgt, fxge
; 12 rawfix, fixraw, codeaddr
; 13 eq, tagof
; 14 ptraddr, settag, tagp
; 15 jmp_star
; 16 store_abs, load_abs in RAM
; 17 store_32, load_32
; 18 wrreg, rdreg
; 19 stglobal, ldglobal
; 1A loop: 1 + 2 + ... + 1000
; 1B call, ret, argc, ldarg, argref, starg
; 1C enter, ldlocal, stlocal
; 1D recursion: fib(12) = 144
; 1E wrreg sp: two stacks
; 1F trap user, iret
; 20 TYPE_ERROR
; 21 OVERFLOW
; 22 BOUNDS
; 23 INVALID
; 24 ALIGNMENT
; 25 BAD_FRAME
; 26 UNIMPL
; 27 RAM 0x8000-0xfefc
; 28 RAM 0x11000-0x17ffc
;
; tests: nop, halt, trap, iret, rdreg, wrreg, pushi, pushraw
; tests: pushspecial, pushcode, dup, drop, swap, over, rot, pick
; tests: pushptr, radd, rsub, rand, ror, rxor, rnot, rshl, rshr, rsar
; tests: req, rult, rslt, fxadd, fxsub, fxeq, fxlt, fxneg, fxle, fxgt
; tests: fxge, rawfix, codeaddr, fixraw, eq, tagof, ptraddr, settag
; tests: tagp, jmp, jmp_star, brnil, brtrue, call, ret, load_32
; tests: store_32, load_abs, store_abs, enter, ldarg, starg, ldlocal
; tests: stlocal, ldglobal, stglobal, argc, argref
; max-steps: 1000000
; end: halt
; expect: sp     0x00010004
; expect: cause  0x00000009
; expect: status 0x00000000
; expect: stack  0x0000600d
        .equ LEDR, 0xff08
        .equ HEX0, 0xff10
        .equ HEX1, 0xff14
        .equ HEX2, 0xff18
        .equ HEX3, 0xff1c
        .equ HEX4, 0xff20
        .equ HEX5, 0xff24
        .org 0x000
        jmp main                ; reset
        jmp t1                  ; 0x004
        jmp t2                  ; 0x008
        jmp t3                  ; 0x00c
        jmp t4                  ; 0x010
        jmp t5                  ; 0x014
        jmp t6                  ; 0x018
        jmp t7                  ; 0x01c
        jmp t8                  ; 0x020
        jmp t9                  ; 0x024
        .org 0x040
        jmp t16                 ; vblank
        .org 0x200
        jmp t128                ; user
main:

; ---- 01: store_abs to HEX and LEDR, nop, jmp
        pushraw 0xf9
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 1
        store_abs LEDR
        nop
        jmp ok1
        jmp fail
ok1:

; ---- 02: brnil, brtrue
        pushraw 0xa4
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 2
        store_abs LEDR
        pushnil
        brnil ok2
        jmp fail
ok2:
        pusht
        brnil fail
        pusht
        brtrue ok3
        jmp fail
ok3:
        pushnil
        brtrue fail
        pushi 0
        brnil fail
        pushi 0
        brtrue ok4
        jmp fail
ok4:

; ---- 03: req
        pushraw 0xb0
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 3
        store_abs LEDR
        pushraw 5
        pushraw 5
        req
        brnil fail
        pushraw 5
        pushraw 4
        req
        brtrue fail
        pushi -1
        pushraw 0xfff8
        req
        brtrue fail

; ---- 04: rdreg sp, load_abs
        pushraw 0x99
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 4
        store_abs LEDR
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 05: pushi, pushraw
        pushraw 0x92
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 5
        store_abs LEDR
        pushi 5
        pushraw 0x28
        req
        brnil fail
        pushi -1
        load_abs c_fffffff8
        req
        brnil fail
        pushi 32767
        load_abs c_0003fff8
        req
        brnil fail
        pushraw 0xffff
        pushraw 0xffff
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 06: pushspecial
        pushraw 0x82
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 6
        store_abs LEDR
        pushnil
        pushraw 0x6
        req
        brnil fail
        pusht
        pushraw 0xe
        req
        brnil fail
        pushunbound
        pushraw 0x16
        req
        brnil fail
        pusheof
        pushraw 0x1e
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 07: pushcode, pushptr
        pushraw 0xf8
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 7
        store_abs LEDR
        pushcode 0x123
        pushraw 0x91d
        req
        brnil fail
        pushptr cons, 0x40
        pushraw 0x41
        req
        brnil fail
        pushptr object, 0x40
        pushraw 0x42
        req
        brnil fail
        pushptr closure, 0x40
        pushraw 0x43
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 08: dup, drop
        pushraw 0x80
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 8
        store_abs LEDR
        pushi 1
        pushi 2
        dup
        pushraw 0x10
        req
        brnil fail
        pushraw 0x10
        req
        brnil fail
        pushi 3
        drop
        pushraw 0x8
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 09: swap, over
        pushraw 0x90
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 9
        store_abs LEDR
        pushi 1
        pushi 2
        swap
        pushraw 0x8
        req
        brnil fail
        pushraw 0x10
        req
        brnil fail
        pushi 1
        pushi 2
        over
        pushraw 0x8
        req
        brnil fail
        pushraw 0x10
        req
        brnil fail
        pushraw 0x8
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 0A: rot, pick
        pushraw 0x88
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 10
        store_abs LEDR
        pushi 9
        pushi 1
        pushi 2
        pushi 3
        rot
        pushraw 0x8
        req
        brnil fail
        pushraw 0x18
        req
        brnil fail
        pushraw 0x10
        req
        brnil fail
        pushraw 0x48
        req
        brnil fail
        pushi 1
        pushi 2
        pushi 3
        pick 0
        pushraw 0x18
        req
        brnil fail
        pick 2
        pushraw 0x8
        req
        brnil fail
        pushraw 0x18
        req
        brnil fail
        pushraw 0x10
        req
        brnil fail
        pushraw 0x8
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 0B: eight values through the stack in RAM
        pushraw 0x83
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 11
        store_abs LEDR
        pushraw 0x1
        pushraw 0x20
        pushraw 0x300
        pushraw 0x4000
        pushraw 0x5
        pushraw 0x60
        pushraw 0x700
        pushraw 0x8000
        pushraw 0x8000
        req
        brnil fail
        pushraw 0x700
        req
        brnil fail
        pushraw 0x60
        req
        brnil fail
        pushraw 0x5
        req
        brnil fail
        pushraw 0x4000
        req
        brnil fail
        pushraw 0x300
        req
        brnil fail
        pushraw 0x20
        req
        brnil fail
        pushraw 0x1
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 0C: radd, rsub
        pushraw 0xc6
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 12
        store_abs LEDR
        pushraw 0x1234
        pushraw 0x4321
        radd
        pushraw 0x5555
        req
        brnil fail
        pushi -1
        pushraw 8
        radd
        pushraw 0x0
        req
        brnil fail
        pushraw 9
        pushraw 4
        rsub
        pushraw 0x5
        req
        brnil fail
        pushraw 0
        pushraw 1
        rsub
        load_abs c_ffffffff
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 0D: rand, ror, rxor, rnot
        pushraw 0xa1
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 13
        store_abs LEDR
        load_abs c_f0f01234
        load_abs c_ff00ff00
        rand
        load_abs c_f0001200
        req
        brnil fail
        load_abs c_f0f01234
        load_abs c_ff00ff00
        ror
        load_abs c_fff0ff34
        req
        brnil fail
        load_abs c_f0f01234
        load_abs c_ff00ff00
        rxor
        load_abs c_0ff0ed34
        req
        brnil fail
        load_abs c_f0f01234
        rnot
        load_abs c_0f0fedcb
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 0E: rshl, rshr, rsar
        pushraw 0x86
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 14
        store_abs LEDR
        pushraw 0x1234
        pushraw 16
        rshl
        load_abs c_12340000
        req
        brnil fail
        pushraw 1
        pushraw 33
        rshl
        pushraw 0x2             ; only 5 bits count
        req
        brnil fail
        load_abs c_f0f01234
        pushraw 4
        rshr
        load_abs c_0f0f0123
        req
        brnil fail
        load_abs c_f0f01234
        pushraw 4
        rsar
        load_abs c_ff0f0123
        req
        brnil fail
        load_abs c_f0f01234
        pushraw 31
        rsar
        load_abs c_ffffffff
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 0F: rult, rslt
        pushraw 0x8e
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 15
        store_abs LEDR
        pushi -1
        pushraw 1
        rslt
        brnil fail
        pushi -1
        pushraw 1
        rult
        pushnil
        req
        brnil fail
        pushraw 1
        pushi -1
        rult
        brnil fail
        pushraw 1
        pushraw 1
        rult
        pushnil
        req
        brnil fail
        pushraw 1
        pushraw 1
        rslt
        pushnil
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 10: fxadd, fxsub, fxneg
        pushraw 0xc0
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 16
        store_abs LEDR
        pushi 100
        pushi -30
        fxadd
        pushi 70
        req
        brnil fail
        pushi 5
        pushi 7
        fxsub
        pushi -2
        req
        brnil fail
        pushi 5
        fxneg
        pushi -5
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 11: fxeq, fxlt, fxle, fxgt, fxge
        pushraw 0xf9
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 17
        store_abs LEDR
        pushi -3
        pushi 2
        fxeq
        pushnil
        req
        brnil fail
        pushi 2
        pushi 2
        fxeq
        brnil fail
        pushi 2
        pushi -3
        fxeq
        pushnil
        req
        brnil fail
        pushi -3
        pushi 2
        fxlt
        brnil fail
        pushi 2
        pushi 2
        fxlt
        pushnil
        req
        brnil fail
        pushi 2
        pushi -3
        fxlt
        pushnil
        req
        brnil fail
        pushi -3
        pushi 2
        fxle
        brnil fail
        pushi 2
        pushi 2
        fxle
        brnil fail
        pushi 2
        pushi -3
        fxle
        pushnil
        req
        brnil fail
        pushi -3
        pushi 2
        fxgt
        pushnil
        req
        brnil fail
        pushi 2
        pushi 2
        fxgt
        pushnil
        req
        brnil fail
        pushi 2
        pushi -3
        fxgt
        brnil fail
        pushi -3
        pushi 2
        fxge
        pushnil
        req
        brnil fail
        pushi 2
        pushi 2
        fxge
        brnil fail
        pushi 2
        pushi -3
        fxge
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 12: rawfix, fixraw, codeaddr
        pushraw 0xa4
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 18
        store_abs LEDR
        pushraw 5
        rawfix
        pushraw 0x28
        req
        brnil fail
        pushi -3
        fixraw
        load_abs c_fffffffd
        req
        brnil fail
        pushcode 0x123
        codeaddr
        pushraw 0x123
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 13: eq, tagof
        pushraw 0xb0
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 19
        store_abs LEDR
        pushptr cons, 0x40
        pushptr cons, 0x40
        eq
        brnil fail
        pushptr cons, 0x40
        pushptr object, 0x40
        eq
        pushnil
        req
        brnil fail
        pushi 7
        tagof
        pushraw 0x0
        req
        brnil fail
        pushnil
        tagof
        pushraw 0x30
        req
        brnil fail
        pushptr closure, 0x40
        tagof
        pushraw 0x18
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 14: ptraddr, settag, tagp
        pushraw 0x99
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 20
        store_abs LEDR
        pushptr object, 0x40
        ptraddr
        pushraw 0x40
        req
        brnil fail
        pushraw 0x1237
        settag cons
        pushraw 0x1231
        req
        brnil fail
        pushptr cons, 0x40
        tagp cons
        brnil fail
        pushptr cons, 0x40
        tagp object
        pushnil
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 15: jmp_star
        pushraw 0x92
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 21
        store_abs LEDR
        pushraw ok5
        jmp_star
        jmp fail
ok5:
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 16: store_abs, load_abs in RAM
        pushraw 0x82
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 22
        store_abs LEDR
        load_abs c_f0f01234
        store_abs 0x8000
        load_abs c_ff00ff00
        store_abs 0x8004
        load_abs 0x8000
        load_abs c_f0f01234
        req
        brnil fail
        load_abs 0x8004
        load_abs c_ff00ff00
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 17: store_32, load_32
        pushraw 0xf8
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 23
        store_abs LEDR
        pushraw 0x8008
        load_abs c_f0f01234
        store_32
        load_abs c_00017ffc
        load_abs c_ff00ff00
        store_32
        pushraw 0x8008          ; low RAM did not change
        load_32
        load_abs c_f0f01234
        req
        brnil fail
        load_abs c_00017ffc     ; the last word of the 96 KB
        load_32
        load_abs c_ff00ff00
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 18: wrreg, rdreg
        pushraw 0x80
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 24
        store_abs LEDR
        pushraw 0x8000
        wrreg gb
        pushraw 0x9000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        pushraw 0xb000
        wrreg fp
        pushraw 0x1234
        wrreg epc
        pushraw 0x55
        wrreg cause
        pushnil
        wrreg env
        rdreg gb
        pushraw 0x8000
        req
        brnil fail
        rdreg hp
        pushraw 0x9000
        req
        brnil fail
        rdreg hl
        pushraw 0xa000
        req
        brnil fail
        rdreg fp
        pushraw 0xb000
        req
        brnil fail
        rdreg epc
        pushraw 0x1234
        req
        brnil fail
        rdreg cause
        pushraw 0x55
        req
        brnil fail
        rdreg env
        pushraw 0x6
        req
        brnil fail
        rdreg tvec
        pushraw 0x0
        req
        brnil fail
        rdreg status
        pushraw 0x0
        req
        brnil fail
        pushraw 0               ; no frame, as after reset
        wrreg fp
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 19: stglobal, ldglobal
        pushraw 0x90
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 25
        store_abs LEDR
        pushi 11
        stglobal 0
        pushi 22
        stglobal 3
        ldglobal 0
        pushi 11
        req
        brnil fail
        ldglobal 3
        pushi 22
        req
        brnil fail
        load_abs 0x800c
        pushi 22
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 1A: loop: 1 + 2 + ... + 1000
        pushraw 0x88
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 26
        store_abs LEDR
        pushi 0
        pushi 1000
sum:
        swap                    ; ... n total
        over
        fxadd
        swap                    ; ... total n
        pushi 1
        fxsub
        dup
        pushi 0
        fxgt
        brtrue sum
        drop
        load_abs c_003d18a0
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 1B: call, ret, argc, ldarg, argref, starg
        pushraw 0x83
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 27
        store_abs LEDR
        pushi 3
        pushi 2
        pushi 1
        call f_args, 3
        pushi 321
        req
        brnil fail
        rdreg fp
        pushraw 0x0
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 1C: enter, ldlocal, stlocal
        pushraw 0xc6
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 28
        store_abs LEDR
        call f_locals, 0
        pushi 12
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 1D: recursion: fib(12) = 144
        pushraw 0xa1
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 29
        store_abs LEDR
        pushi 12
        call f_fib, 1
        pushi 144
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 1E: wrreg sp: two stacks
        pushraw 0x86
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 30
        store_abs LEDR
        pushi 1
        pushi 2
        pushraw 0x9000
        wrreg sp
        pushi 30
        pushi 40
        load_abs c_00010008
        wrreg sp
        fxadd
        pushraw 0x18
        req
        brnil fail
        pushraw 0x9008
        wrreg sp
        fxadd
        pushraw 0x230
        req
        brnil fail
        load_abs c_00010000
        wrreg sp
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 1F: trap user, iret
        pushraw 0x8e
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 31
        store_abs LEDR
        pushraw 128             ; the cause to expect
        store_abs expect
        pushraw back6           ; where the handler returns to
        store_abs resume
        trap user
at6:
        jmp fail                ; the trap did not happen
back6:
        pushraw at6             ; EPC
        load_abs seen
        req
        brnil fail
        rdreg status
        pushraw 0x0             ; in_trap is off again
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 20: TYPE_ERROR
        pushraw 0xc0
        store_abs HEX0
        pushraw 0xa4
        store_abs HEX1
        pushraw 32
        store_abs LEDR
        pushraw 1               ; the cause to expect
        store_abs expect
        pushraw back7           ; where the handler returns to
        store_abs resume
        pushnil
        pushi 1
at7:
        fxadd
        jmp fail                ; the trap did not happen
back7:
        pushraw at7             ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x8             ; operand still there
        req
        brnil fail
        pushraw 0x6             ; operand still there
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 21: OVERFLOW
        pushraw 0xf9
        store_abs HEX0
        pushraw 0xa4
        store_abs HEX1
        pushraw 33
        store_abs LEDR
        pushraw 2               ; the cause to expect
        store_abs expect
        pushraw back8           ; where the handler returns to
        store_abs resume
        load_abs c_7ffffff8
        pushi 1
at8:
        fxadd
        jmp fail                ; the trap did not happen
back8:
        pushraw at8             ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x8             ; operand still there
        req
        brnil fail
        load_abs c_7ffffff8     ; operand still there
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 22: BOUNDS
        pushraw 0xa4
        store_abs HEX0
        pushraw 0xa4
        store_abs HEX1
        pushraw 34
        store_abs LEDR
        pushi 1
        call f_bounds, 1
        pushi 5
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 23: INVALID
        pushraw 0xb0
        store_abs HEX0
        pushraw 0xa4
        store_abs HEX1
        pushraw 35
        store_abs LEDR
        pushraw 6               ; the cause to expect
        store_abs expect
        pushraw back9           ; where the handler returns to
        store_abs resume
        pushraw 3
at9:
        wrreg tvec
        jmp fail                ; the trap did not happen
back9:
        pushraw at9             ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x3             ; operand still there
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 24: ALIGNMENT
        pushraw 0x99
        store_abs HEX0
        pushraw 0xa4
        store_abs HEX1
        pushraw 36
        store_abs LEDR
        pushraw 7               ; the cause to expect
        store_abs expect
        pushraw back10          ; where the handler returns to
        store_abs resume
        pushraw 0x8002
at10:
        load_32
        jmp fail                ; the trap did not happen
back10:
        pushraw at10            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x8002          ; operand still there
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 25: BAD_FRAME
        pushraw 0x92
        store_abs HEX0
        pushraw 0xa4
        store_abs HEX1
        pushraw 37
        store_abs LEDR
        pushraw 8               ; the cause to expect
        store_abs expect
        pushraw back11          ; where the handler returns to
        store_abs resume
        pushi 4
at11:
        ret
        jmp fail                ; the trap did not happen
back11:
        pushraw at11            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x20            ; operand still there
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 26: UNIMPL
        pushraw 0x82
        store_abs HEX0
        pushraw 0xa4
        store_abs HEX1
        pushraw 38
        store_abs LEDR
        pushraw 9               ; the cause to expect
        store_abs expect
        pushraw back12          ; where the handler returns to
        store_abs resume
        pushi 4
at12:
        .word 0xff000000
        jmp fail                ; the trap did not happen
back12:
        pushraw at12            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x20            ; operand still there
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 27: RAM 0x8000-0xfefc
        pushraw 0xf8
        store_abs HEX0
        pushraw 0xa4
        store_abs HEX1
        pushraw 39
        store_abs LEDR
        pushraw 0x8000
fill13:
        dup
        dup                     ; the value is the address
        store_32
        pushraw 4
        radd
        dup
        pushraw 0xff00
        rult
        brtrue fill13
        drop
        pushraw 0x8000
check13:
        dup
        dup
        load_32
        req
        brnil fail
        pushraw 4
        radd
        dup
        pushraw 0xff00
        rult
        brtrue check13
        drop
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 28: RAM 0x11000-0x17ffc
        pushraw 0x80
        store_abs HEX0
        pushraw 0xa4
        store_abs HEX1
        pushraw 40
        store_abs LEDR
        load_abs c_00011000
fill14:
        dup
        dup                     ; the value is the address
        store_32
        pushraw 4
        radd
        dup
        load_abs c_00018000
        rult
        brtrue fill14
        drop
        load_abs c_00011000
check14:
        dup
        dup
        load_32
        req
        brnil fail
        pushraw 4
        radd
        dup
        load_abs c_00018000
        rult
        brtrue check14
        drop
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- all passed
        pushraw 0x8c            ; P
        store_abs HEX5
        pushraw 0x88            ; A
        store_abs HEX4
        pushraw 0x92            ; S
        store_abs HEX3
        pushraw 0x92            ; S
        store_abs HEX2
        pushraw 0x600d          ; for check.py: only a pass leaves this
        halt

; ---- a check failed. HEX1-0 and LEDR still show the number of the test.
fail:
        pushraw 0x8e            ; F
        store_abs HEX5
        pushraw 0x88            ; A
        store_abs HEX4
        pushraw 0xf9            ; I
        store_abs HEX3
        pushraw 0xc7            ; L
        store_abs HEX2
        halt

; ---- functions
f_args:
        ldarg 0                 ; arg0 = 1, arg1 = 2, arg2 = 3
        pushi 1
        req
        brnil fail
        argc
        pushi 3
        req
        brnil fail
        pushi 2
        argref
        pushi 3
        req
        brnil fail
        pushi 300
        starg 2
        pushi 20
        starg 1
        ldarg 0
        ldarg 1
        fxadd
        ldarg 2
        fxadd
        ret                     ; 1 + 20 + 300
f_locals:
        enter 3
        ldlocal 0
        pushraw 0x6             ; NIL
        req
        brnil fail
        ldlocal 2
        pushraw 0x6
        req
        brnil fail
        pushi 5
        stlocal 0
        pushi 7
        stlocal 2
        ldlocal 1
        pushraw 0x6
        req
        brnil fail
        ldlocal 0
        ldlocal 2
        fxadd
        ret
f_fib:
        ldarg 0
        pushi 2
        fxlt
        brtrue fib1
        ldarg 0
        pushi 1
        fxsub
        call f_fib, 1
        ldarg 0
        pushi 2
        fxsub
        call f_fib, 1
        fxadd
        ret
fib1:
        ldarg 0
        ret
f_bounds:
        pushraw 4               ; the cause to expect
        store_abs expect
        pushraw back15          ; where the handler returns to
        store_abs resume
at15:
        ldarg 1
        jmp fail                ; the trap did not happen
back15:
        pushraw at15            ; EPC
        load_abs seen
        req
        brnil fail
        pushi 5
        ret

; ---- traps. Each entry saves the two digits of its number for HEX3-2.
t1:
        pushraw 0xf9
        store_abs digit0
        pushraw 0xc0
        store_abs digit1
        pushraw 1
        jmp trapped
t2:
        pushraw 0xa4
        store_abs digit0
        pushraw 0xc0
        store_abs digit1
        pushraw 2
        jmp trapped
t3:
        pushraw 0xb0
        store_abs digit0
        pushraw 0xc0
        store_abs digit1
        pushraw 3
        jmp trapped
t4:
        pushraw 0x99
        store_abs digit0
        pushraw 0xc0
        store_abs digit1
        pushraw 4
        jmp trapped
t5:
        pushraw 0x92
        store_abs digit0
        pushraw 0xc0
        store_abs digit1
        pushraw 5
        jmp trapped
t6:
        pushraw 0x82
        store_abs digit0
        pushraw 0xc0
        store_abs digit1
        pushraw 6
        jmp trapped
t7:
        pushraw 0xf8
        store_abs digit0
        pushraw 0xc0
        store_abs digit1
        pushraw 7
        jmp trapped
t8:
        pushraw 0x80
        store_abs digit0
        pushraw 0xc0
        store_abs digit1
        pushraw 8
        jmp trapped
t9:
        pushraw 0x90
        store_abs digit0
        pushraw 0xc0
        store_abs digit1
        pushraw 9
        jmp trapped
t16:
        pushraw 0xc0
        store_abs digit0
        pushraw 0xf9
        store_abs digit1
        pushraw 16
        jmp trapped
t128:
        pushraw 0xc0
        store_abs digit0
        pushraw 0x80
        store_abs digit1
        pushraw 128
        jmp trapped
trapped:
        dup                     ; ... n n
        load_abs expect
        req
        brnil surprise
        rdreg cause
        req
        brnil fail              ; CAUSE is not the entry number
        rdreg status
        pushraw 0x2             ; in_trap
        req
        brnil fail
        rdreg epc
        store_abs seen
        pushraw 0
        store_abs expect
        load_abs resume
        wrreg epc
        iret
; A trap that no test expects: "Er", the cause in HEX3-2.
surprise:
        pushraw 0x86
        store_abs HEX5
        pushraw 0xaf
        store_abs HEX4
        load_abs digit1
        store_abs HEX3
        load_abs digit0
        store_abs HEX2
        halt

expect: .word 0
resume: .word 0
seen:   .word 0
digit0: .word 0
digit1: .word 0
c_00010000: .word 0x00010000
c_00010008: .word 0x00010008
c_00011000: .word 0x00011000
c_00017ffc: .word 0x00017ffc
c_00018000: .word 0x00018000
c_0003fff8: .word 0x0003fff8
c_003d18a0: .word 0x003d18a0
c_0f0f0123: .word 0x0f0f0123
c_0f0fedcb: .word 0x0f0fedcb
c_0ff0ed34: .word 0x0ff0ed34
c_12340000: .word 0x12340000
c_7ffffff8: .word 0x7ffffff8
c_f0001200: .word 0xf0001200
c_f0f01234: .word 0xf0f01234
c_ff00ff00: .word 0xff00ff00
c_ff0f0123: .word 0xff0f0123
c_fff0ff34: .word 0xfff0ff34
c_fffffff8: .word 0xfffffff8
c_fffffffd: .word 0xfffffffd
c_ffffffff: .word 0xffffffff
