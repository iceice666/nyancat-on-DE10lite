; Self-test for the board, part 2: checks the 18 batch-2 instructions (heap,
; objects, environments, closures) and shows the result on the seven-segment
; displays, like board_selftest. Run board_selftest first: this program needs
; the batch-1 instructions to work.
;
;   HEX5-2  HEX1-0         meaning
;   PASS    2B             all 43 tests passed
;   FAIL    test number    this test got a wrong result
;   Er cc   test number    a trap that the test does not expect, cause cc
;   (dark)  test number    stopped inside this test: LEDR[9] on = halted
;                          (double fault), off = still running or hung
;
; The numbers are hexadecimal. LEDR shows the test number in binary too.
; Er09 at test 01 means that the CPU on the board has no batch 2.
; The heap is at 0x8000 and up. Each test sets HP and HL itself, or uses the
; objects of the test before it. A trap test also checks EPC, that the
; operands are still on the stack, and that HP did not move.
;
; 01 cons
; 02 car, cdr
; 03 cons with values below it in RAM
; 04 rplaca, rplacd
; 05 a list of 1 to 100: build it, add it up
; 06 alloc: header and size
; 07 alloc with a 16-bit length
; 08 allocv
; 09 objset, objref
; 0A objlen, objtype
; 0B makeenv 0, 1
; 0C makeenv 2, 5
; 0D makeenv 255
; 0E ldenv, stenv
; 0F makeclosure
; 10 closureenv, closurecode
; 11 callc: the frame
; 12 callc 0, and a closure with ENV = NIL
; 13 two counters with their own state
; 14 a function that returns a closure
; 15 map a closure over a list
; 16 a closure that calls itself 200 times
; 17 primes below 200 in a vector
; 18 TYPE_ERROR: car, cdr
; 19 TYPE_ERROR: rplaca, rplacd
; 1A TYPE_ERROR: objref
; 1B TYPE_ERROR: objset
; 1C TYPE_ERROR: objlen, objtype
; 1D TYPE_ERROR: allocv, makeclosure
; 1E TYPE_ERROR: closureenv, closurecode
; 1F TYPE_ERROR: callc
; 20 TYPE_ERROR: ldenv, stenv with ENV = NIL
; 21 BOUNDS: objref
; 22 BOUNDS: objset
; 23 BOUNDS: allocv
; 24 HEAP_FULL: cons, then an exact fit
; 25 HEAP_FULL: alloc, then an exact fit
; 26 HEAP_FULL: allocv, then an exact fit
; 27 HEAP_FULL: makeenv, then an exact fit
; 28 HEAP_FULL: makeclosure, then an exact fit
; 29 two errors at once: which one is reported
; 2A HEAP_FULL, make room, run the same cons again
; 2B fill the heap with pairs, then add them up
;
; tests: cons, car, cdr, rplaca, rplacd, alloc, allocv, objref, objset
; tests: objlen, objtype, makeenv, makeclosure, closureenv, closurecode, ldenv, stenv, callc
; batch: 2
; max-steps: 1000000
; end: halt
; expect: sp     0x00010004
; expect: fp     0x00000000
; expect: hp     0x0000f000
; expect: env    0x00000006
; expect: cause  0x00000005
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
        pushraw 0               ; RAM keeps its values when KEY0 restarts the program
        store_abs expect
        pushnil
        wrreg env

; ---- 01: cons
        pushraw 0xf9
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 1
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        pushi 5
        pushi 1
        pushi 2
        cons
        pushraw 0x8001          ; HP with the cons tag
        req
        brnil fail
        pushraw 0x28            ; the value below stays
        req
        brnil fail
        load_abs 0x8000         ; car
        pushraw 0x8
        req
        brnil fail
        load_abs 0x8004         ; cdr
        pushraw 0x10
        req
        brnil fail
        rdreg hp
        pushraw 0x8008
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 02: car, cdr
        pushraw 0xa4
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 2
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        pushi 1
        pusht
        cons
        dup
        car
        pushraw 0x8
        req
        brnil fail
        cdr
        pushraw 0xe
        req
        brnil fail
        pushi 3
        pushi 4
        cons
        pushnil
        cons
        dup
        car
        cdr
        pushraw 0x20            ; cdr of the inner pair
        req
        brnil fail
        car
        car
        pushraw 0x18
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 03: cons with values below it in RAM
        pushraw 0xb0
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 3
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        pushi 1
        pushi 2
        pushi 3
        pushi 4
        pushi 5
        cons
        cons
        cons
        cons
        dup
        pushraw 0x8019
        req
        brnil fail
        dup
        car
        pushraw 0x8
        req
        brnil fail
        cdr
        cdr
        cdr
        dup
        car
        pushraw 0x20
        req
        brnil fail
        cdr
        pushraw 0x28
        req
        brnil fail
        rdreg hp
        pushraw 0x8020
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 04: rplaca, rplacd
        pushraw 0x99
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 4
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        pushi 1
        pushi 2
        cons
        pushi 7
        rplaca
        pushraw 0x8001          ; the pair stays
        req
        brnil fail
        load_abs 0x8000
        pushraw 0x38
        req
        brnil fail
        load_abs 0x8004
        pushraw 0x10
        req
        brnil fail
        pushptr cons, 0x8000
        pushnil
        rplacd
        pushraw 0x8001
        req
        brnil fail
        load_abs 0x8000
        pushraw 0x38
        req
        brnil fail
        load_abs 0x8004
        pushraw 0x6
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 05: a list of 1 to 100: build it, add it up
        pushraw 0x92
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 5
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        pushnil
        pushi 100
build1:
        dup
        rot
        cons
        swap
        pushi 1
        fxsub
        dup
        pushi 0
        fxgt
        brtrue build1
        drop
        call f_sum, 1
        pushraw 0x9dd0
        req
        brnil fail
        rdreg hp
        pushraw 0x8320
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 06: alloc: header and size
        pushraw 0x82
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 6
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        alloc vector, 3
        pushraw 0x8002
        req
        brnil fail
        load_abs 0x8000         ; header
        load_abs c_01000003
        req
        brnil fail
        rdreg hp
        pushraw 0x8010
        req
        brnil fail
        alloc record, 2
        pushraw 0x8012
        req
        brnil fail
        load_abs 0x8010         ; header
        load_abs c_07000002
        req
        brnil fail
        rdreg hp
        pushraw 0x8020
        req
        brnil fail
        alloc string, 0
        pushraw 0x8022
        req
        brnil fail
        load_abs 0x8020         ; header
        load_abs c_02000000
        req
        brnil fail
        rdreg hp
        pushraw 0x8028
        req
        brnil fail
        alloc symbol, 1
        pushraw 0x802a
        req
        brnil fail
        load_abs 0x8028         ; header
        load_abs c_03000001
        req
        brnil fail
        rdreg hp
        pushraw 0x8030
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 07: alloc with a 16-bit length
        pushraw 0xf8
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 7
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xf000
        wrreg hl
        alloc bytevector, 0x1234
        pushraw 0x8002
        req
        brnil fail
        load_abs 0x8000
        load_abs c_06001234
        req
        brnil fail
        rdreg hp
        pushraw 0xc8d8
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 08: allocv
        pushraw 0x80
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 8
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        pushi 0
        allocv vector
        pushraw 0x8002
        req
        brnil fail
        load_abs 0x8000         ; header
        load_abs c_01000000
        req
        brnil fail
        rdreg hp
        pushraw 0x8008
        req
        brnil fail
        pushi 3
        allocv bignum
        pushraw 0x800a
        req
        brnil fail
        load_abs 0x8008         ; header
        load_abs c_04000003
        req
        brnil fail
        rdreg hp
        pushraw 0x8018
        req
        brnil fail
        pushi 4
        allocv string
        pushraw 0x801a
        req
        brnil fail
        load_abs 0x8018         ; header
        load_abs c_02000004
        req
        brnil fail
        rdreg hp
        pushraw 0x8030
        req
        brnil fail
        pushi 300
        allocv record
        pushraw 0x8032
        req
        brnil fail
        load_abs 0x8030         ; header
        load_abs c_0700012c
        req
        brnil fail
        rdreg hp
        pushraw 0x84e8
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 09: objset, objref
        pushraw 0x90
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 9
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        pushraw 0x5555
        store_abs 0x8010
        alloc vector, 3
        pushi 0
        pushi 10
        objset
        pushi 1
        pusht
        objset
        pushi 2
        pushi 30
        objset
        pushraw 0x8002          ; the object stays
        req
        brnil fail
        load_abs 0x8000         ; header
        load_abs c_01000003
        req
        brnil fail
        load_abs 0x8004
        pushraw 0x50
        req
        brnil fail
        load_abs 0x8008
        pushraw 0xe
        req
        brnil fail
        load_abs 0x800c
        pushraw 0xf0
        req
        brnil fail
        load_abs 0x8010         ; the word after it
        pushraw 0x5555
        req
        brnil fail
        pushi 9
        pushptr object, 0x8000
        pushi 2
        objref
        pushraw 0xf0
        req
        brnil fail
        pushraw 0x48            ; the value below stays
        req
        brnil fail
        pushptr object, 0x8000
        pushi 1
        objref
        pushraw 0xe
        req
        brnil fail
        pushptr object, 0x8000
        pushi 0
        objref
        pushraw 0x50
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 0A: objlen, objtype
        pushraw 0x88
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 10
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        alloc vector, 3
        dup
        objlen
        pushraw 0x18
        req
        brnil fail
        objtype
        pushraw 0x8
        req
        brnil fail
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        alloc string, 6
        dup
        objlen
        pushraw 0x30
        req
        brnil fail
        objtype
        pushraw 0x10
        req
        brnil fail
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        alloc symbol, 9
        dup
        objlen
        pushraw 0x48
        req
        brnil fail
        objtype
        pushraw 0x18
        req
        brnil fail
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        alloc bignum, 12
        dup
        objlen
        pushraw 0x60
        req
        brnil fail
        objtype
        pushraw 0x20
        req
        brnil fail
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        alloc environment, 15
        dup
        objlen
        pushraw 0x78
        req
        brnil fail
        objtype
        pushraw 0x28
        req
        brnil fail
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        alloc bytevector, 18
        dup
        objlen
        pushraw 0x90
        req
        brnil fail
        objtype
        pushraw 0x30
        req
        brnil fail
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        alloc record, 21
        dup
        objlen
        pushraw 0xa8
        req
        brnil fail
        objtype
        pushraw 0x38
        req
        brnil fail
        load_abs c_07a5ffff
        store_abs 0x8000
        pushptr object, 0x8000
        dup
        objlen
        load_abs c_0007fff8     ; the flags are not part of it
        req
        brnil fail
        objtype
        pushraw 0x38
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 0B: makeenv 0, 1
        pushraw 0x83
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 11
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        pushi 4
        makeenv 0
        pushraw 0x8002
        req
        brnil fail
        pushraw 0x20            ; the value below stays
        req
        brnil fail
        load_abs 0x8000
        load_abs c_05000000
        req
        brnil fail
        rdreg hp
        pushraw 0x8008
        req
        brnil fail
        pushi 4
        pushi 6
        makeenv 1
        pushraw 0x800a
        req
        brnil fail
        pushraw 0x20
        req
        brnil fail
        load_abs 0x8008
        load_abs c_05000001
        req
        brnil fail
        load_abs 0x800c
        pushraw 0x30
        req
        brnil fail
        rdreg hp
        pushraw 0x8010
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 0C: makeenv 2, 5
        pushraw 0xc6
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 12
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        pushi 4
        pushi 1
        pushi 2
        makeenv 2
        pushraw 0x8002
        req
        brnil fail
        pushraw 0x20
        req
        brnil fail
        load_abs 0x8000
        load_abs c_05000002
        req
        brnil fail
        load_abs 0x8004
        pushraw 0x8
        req
        brnil fail
        load_abs 0x8008
        pushraw 0x10
        req
        brnil fail
        rdreg hp
        pushraw 0x8010
        req
        brnil fail
        pushi 4
        pushi 1
        pushi 2
        pushi 3
        pushi 4
        pushi 5
        makeenv 5
        pushraw 0x8012
        req
        brnil fail
        pushraw 0x20
        req
        brnil fail
        load_abs 0x8010
        load_abs c_05000005
        req
        brnil fail
        load_abs 0x8014
        pushraw 0x8
        req
        brnil fail
        load_abs 0x8018
        pushraw 0x10
        req
        brnil fail
        load_abs 0x801c
        pushraw 0x18
        req
        brnil fail
        load_abs 0x8020
        pushraw 0x20
        req
        brnil fail
        load_abs 0x8024
        pushraw 0x28
        req
        brnil fail
        rdreg hp
        pushraw 0x8028
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 0D: makeenv 255
        pushraw 0xa1
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 13
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        pushi 77
        pushi 0
        store_abs v_i
push2:
        load_abs v_i
        dup
        pushi 1
        fxadd
        dup
        store_abs v_i
        pushi 255
        fxlt
        brtrue push2
        makeenv 255
        pushraw 0x8002
        req
        brnil fail
        pushraw 0x268
        req
        brnil fail
        load_abs 0x8000
        load_abs c_050000ff
        req
        brnil fail
        rdreg hp
        pushraw 0x8400
        req
        brnil fail
        pushi 0
        store_abs v_i
look3:
        pushptr object, 0x8000
        load_abs v_i
        objref
        load_abs v_i
        eq
        brnil fail
        load_abs v_i
        pushi 1
        fxadd
        dup
        store_abs v_i
        pushi 255
        fxlt
        brtrue look3
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 0E: ldenv, stenv
        pushraw 0x86
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 14
        store_abs LEDR
        pushptr object, 0x8000  ; the environment of the last test
        wrreg env
        pushi 9
        ldenv 0
        pushraw 0x0
        req
        brnil fail
        ldenv 254
        pushraw 0x7f0
        req
        brnil fail
        ldenv 128
        pushraw 0x400
        req
        brnil fail
        pushi 500
        stenv 128
        pushi -1
        stenv 254
        ldenv 128
        pushraw 0xfa0
        req
        brnil fail
        ldenv 254
        load_abs c_fffffff8
        req
        brnil fail
        ldenv 127
        pushraw 0x3f8
        req
        brnil fail
        ldenv 129
        pushraw 0x408
        req
        brnil fail
        pushraw 0x48            ; the value below stays
        req
        brnil fail
        load_abs 0x8204         ; slot 128 in RAM
        pushraw 0xfa0
        req
        brnil fail
        pushnil
        wrreg env
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 0F: makeclosure
        pushraw 0x8e
        store_abs HEX0
        pushraw 0xc0
        store_abs HEX1
        pushraw 15
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        pushi 3
        pushnil
        makeclosure f_sum
        pushraw 0x8003
        req
        brnil fail
        pushraw 0x18            ; the value below stays
        req
        brnil fail
        load_abs 0x8000
        pushraw f_sum           ; the code address is raw
        req
        brnil fail
        load_abs 0x8004
        pushraw 0x6
        req
        brnil fail
        rdreg hp
        pushraw 0x8008
        req
        brnil fail
        makeenv 0
        makeclosure 0xfffc
        pushraw 0x8013
        req
        brnil fail
        load_abs 0x8010
        pushraw 0xfffc
        req
        brnil fail
        load_abs 0x8014
        pushraw 0x800a
        req
        brnil fail
        rdreg hp
        pushraw 0x8018
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 10: closureenv, closurecode
        pushraw 0xc0
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 16
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        makeenv 0
        makeclosure f_sum
        dup
        closureenv
        pushraw 0x8002
        req
        brnil fail
        closurecode
        pushraw f_sum           ; raw, not a CODE value
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 11: callc: the frame
        pushraw 0xf9
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 17
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        pushi 33                ; the ENV of the caller: 0x8002
        makeenv 1
        wrreg env
        pushi 9
        pushi 2
        pushi 1
        pushi 44
        makeenv 1
        makeclosure f_frame
        callc 2
ret_frame:
        pushraw 0x28            ; the result
        req
        brnil fail
        pushraw 0x48            ; the arguments are gone, this stays
        req
        brnil fail
        rdreg fp
        pushraw 0x0
        req
        brnil fail
        rdreg env
        pushraw 0x8002
        req
        brnil fail
        ldenv 0
        pushraw 0x108
        req
        brnil fail
        pushnil
        wrreg env
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 12: callc 0, and a closure with ENV = NIL
        pushraw 0xa4
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 18
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        pushnil
        makeclosure f_nil
        callc 0
        pushraw 0x60
        req
        brnil fail
        rdreg env
        pushraw 0x6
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

; ---- 13: two counters with their own state
        pushraw 0xb0
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 19
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        pushi 0
        makeenv 1
        makeclosure f_count
        store_abs v_a
        pushi 100
        makeenv 1
        makeclosure f_count
        store_abs v_b
        load_abs v_a
        callc 0
        pushraw 0x8
        req
        brnil fail
        load_abs v_a
        callc 0
        pushraw 0x10
        req
        brnil fail
        load_abs v_b
        callc 0
        pushraw 0x328
        req
        brnil fail
        load_abs v_a
        callc 0
        pushraw 0x18
        req
        brnil fail
        load_abs v_b
        callc 0
        pushraw 0x330
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 14: a function that returns a closure
        pushraw 0x99
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 20
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        pushi 5
        call f_adder, 1
        store_abs v_a
        pushi 70
        call f_adder, 1
        store_abs v_b
        pushi 1
        load_abs v_a
        callc 1
        pushraw 0x30
        req
        brnil fail
        pushi 1
        load_abs v_b
        callc 1
        pushraw 0x238
        req
        brnil fail
        pushi 2
        load_abs v_a
        callc 1
        load_abs v_b
        callc 1
        pushraw 0x268
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 15: map a closure over a list
        pushraw 0x92
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 21
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        pushi 1
        pushi 2
        pushi 3
        pushnil
        cons
        cons
        cons
        pushi 10
        call f_adder, 1
        call f_map, 2
        dup
        car
        pushraw 0x58
        req
        brnil fail
        dup
        cdr
        car
        pushraw 0x60
        req
        brnil fail
        call f_sum, 1
        pushraw 0x120
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 16: a closure that calls itself 200 times
        pushraw 0x82
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 22
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        pushnil
        makeenv 1
        dup
        makeclosure f_rec
        pushi 0
        swap
        objset
        pushi 0
        objref
        store_abs v_a
        pushi 200
        load_abs v_a
        callc 1
        load_abs c_00027420
        req
        brnil fail
        rdreg fp
        pushraw 0x0
        req
        brnil fail
        rdreg env
        pushraw 0x6
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 17: primes below 200 in a vector
        pushraw 0xf8
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 23
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        pushi 200
        allocv vector
        store_abs v_a
        pushi 0
        store_abs v_i
fill4:
        load_abs v_a
        load_abs v_i
        pusht
        objset
        drop
        load_abs v_i
        pushi 1
        fxadd
        dup
        store_abs v_i
        pushi 200
        fxlt
        brtrue fill4
        pushi 0
        store_abs v_n
        pushi 2
        store_abs v_i
prime5:
        load_abs v_a
        load_abs v_i
        objref
        brnil next7
        load_abs v_n
        pushi 1
        fxadd
        store_abs v_n
        load_abs v_i
        load_abs v_i
        fxadd
        store_abs v_j
mark6:
        load_abs v_j
        pushi 200
        fxge
        brtrue next7
        load_abs v_a
        load_abs v_j
        pushnil
        objset
        drop
        load_abs v_j
        load_abs v_i
        fxadd
        store_abs v_j
        jmp mark6
next7:
        load_abs v_i
        pushi 1
        fxadd
        dup
        store_abs v_i
        pushi 200
        fxlt
        brtrue prime5
        load_abs v_n
        pushraw 0x170
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 18: TYPE_ERROR: car, cdr
        pushraw 0x80
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 24
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        pushraw 1               ; the cause to expect
        store_abs expect
        pushraw back10          ; where the handler returns to
        store_abs resume
        pushi 3
        pushnil
at9:
        car
        jmp fail                ; the trap did not happen
back10:
        pushraw at9             ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x6             ; operand still there
        req
        brnil fail
        pushraw 0x18            ; operand still there
        req
        brnil fail
        pushraw 1               ; the cause to expect
        store_abs expect
        pushraw back12          ; where the handler returns to
        store_abs resume
        pushi 3
        pushptr object, 0x8000
at11:
        cdr
        jmp fail                ; the trap did not happen
back12:
        pushraw at11            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x8002          ; operand still there
        req
        brnil fail
        pushraw 0x18            ; operand still there
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 19: TYPE_ERROR: rplaca, rplacd
        pushraw 0x90
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 25
        store_abs LEDR
        pushraw 0x111
        store_abs 0x8000
        pushraw 0x222
        store_abs 0x8004
        pushraw 1               ; the cause to expect
        store_abs expect
        pushraw back14          ; where the handler returns to
        store_abs resume
        pushptr closure, 0x8000
        pushi 1
at13:
        rplaca
        jmp fail                ; the trap did not happen
back14:
        pushraw at13            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x8             ; operand still there
        req
        brnil fail
        pushraw 0x8003          ; operand still there
        req
        brnil fail
        pushraw 1               ; the cause to expect
        store_abs expect
        pushraw back16          ; where the handler returns to
        store_abs resume
        pushptr object, 0x8000
        pushi 1
at15:
        rplacd
        jmp fail                ; the trap did not happen
back16:
        pushraw at15            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x8             ; operand still there
        req
        brnil fail
        pushraw 0x8002          ; operand still there
        req
        brnil fail
        load_abs 0x8000
        pushraw 0x111
        req
        brnil fail
        load_abs 0x8004
        pushraw 0x222
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 1A: TYPE_ERROR: objref
        pushraw 0x88
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 26
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        alloc vector, 1
        pushi 0
        pushi 6
        objset
        drop
        pushraw 1               ; the cause to expect
        store_abs expect
        pushraw back18          ; where the handler returns to
        store_abs resume
        pushptr cons, 0x8000
        pushi 0
at17:
        objref
        jmp fail                ; the trap did not happen
back18:
        pushraw at17            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x0             ; operand still there
        req
        brnil fail
        pushraw 0x8001          ; operand still there
        req
        brnil fail
        pushraw 1               ; the cause to expect
        store_abs expect
        pushraw back20          ; where the handler returns to
        store_abs resume
        pushptr object, 0x8000
        pushnil
at19:
        objref
        jmp fail                ; the trap did not happen
back20:
        pushraw at19            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x6             ; operand still there
        req
        brnil fail
        pushraw 0x8002          ; operand still there
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 1B: TYPE_ERROR: objset
        pushraw 0x83
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 27
        store_abs LEDR
        pushraw 1               ; the cause to expect
        store_abs expect
        pushraw back22          ; where the handler returns to
        store_abs resume
        pushptr closure, 0x8000
        pushi 0
        pushi 1
at21:
        objset
        jmp fail                ; the trap did not happen
back22:
        pushraw at21            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x8             ; operand still there
        req
        brnil fail
        pushraw 0x0             ; operand still there
        req
        brnil fail
        pushraw 0x8003          ; operand still there
        req
        brnil fail
        pushraw 1               ; the cause to expect
        store_abs expect
        pushraw back24          ; where the handler returns to
        store_abs resume
        pushptr object, 0x8000
        pusht
        pushi 1
at23:
        objset
        jmp fail                ; the trap did not happen
back24:
        pushraw at23            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x8             ; operand still there
        req
        brnil fail
        pushraw 0xe             ; operand still there
        req
        brnil fail
        pushraw 0x8002          ; operand still there
        req
        brnil fail
        load_abs 0x8000
        load_abs c_01000001
        req
        brnil fail
        load_abs 0x8004
        pushraw 0x30
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 1C: TYPE_ERROR: objlen, objtype
        pushraw 0xc6
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 28
        store_abs LEDR
        pushraw 1               ; the cause to expect
        store_abs expect
        pushraw back26          ; where the handler returns to
        store_abs resume
        pushptr cons, 0x8000
at25:
        objlen
        jmp fail                ; the trap did not happen
back26:
        pushraw at25            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x8001          ; operand still there
        req
        brnil fail
        pushraw 1               ; the cause to expect
        store_abs expect
        pushraw back28          ; where the handler returns to
        store_abs resume
        pushi 0
at27:
        objtype
        jmp fail                ; the trap did not happen
back28:
        pushraw at27            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x0             ; operand still there
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 1D: TYPE_ERROR: allocv, makeclosure
        pushraw 0xa1
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 29
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        pushraw 0x333
        store_abs 0x8000
        pushraw 1               ; the cause to expect
        store_abs expect
        pushraw back30          ; where the handler returns to
        store_abs resume
        pushnil
at29:
        allocv vector
        jmp fail                ; the trap did not happen
back30:
        pushraw at29            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x6             ; operand still there
        req
        brnil fail
        rdreg hp
        pushraw 0x8000
        req
        brnil fail
        pushraw 1               ; the cause to expect
        store_abs expect
        pushraw back32          ; where the handler returns to
        store_abs resume
        pusht
at31:
        makeclosure f_sum
        jmp fail                ; the trap did not happen
back32:
        pushraw at31            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0xe             ; operand still there
        req
        brnil fail
        rdreg hp
        pushraw 0x8000
        req
        brnil fail
        pushraw 1               ; the cause to expect
        store_abs expect
        pushraw back34          ; where the handler returns to
        store_abs resume
        pushptr cons, 0x8000
at33:
        makeclosure f_sum
        jmp fail                ; the trap did not happen
back34:
        pushraw at33            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x8001          ; operand still there
        req
        brnil fail
        rdreg hp
        pushraw 0x8000
        req
        brnil fail
        load_abs 0x8000
        pushraw 0x333
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 1E: TYPE_ERROR: closureenv, closurecode
        pushraw 0x86
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 30
        store_abs LEDR
        pushraw 1               ; the cause to expect
        store_abs expect
        pushraw back36          ; where the handler returns to
        store_abs resume
        pushptr object, 0x8000
at35:
        closureenv
        jmp fail                ; the trap did not happen
back36:
        pushraw at35            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x8002          ; operand still there
        req
        brnil fail
        pushraw 1               ; the cause to expect
        store_abs expect
        pushraw back38          ; where the handler returns to
        store_abs resume
        pushnil
at37:
        closurecode
        jmp fail                ; the trap did not happen
back38:
        pushraw at37            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x6             ; operand still there
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 1F: TYPE_ERROR: callc
        pushraw 0x8e
        store_abs HEX0
        pushraw 0xf9
        store_abs HEX1
        pushraw 31
        store_abs LEDR
        pushraw 1               ; the cause to expect
        store_abs expect
        pushraw back40          ; where the handler returns to
        store_abs resume
        pushi 8
        pushcode f_nil
at39:
        callc 1
        jmp fail                ; the trap did not happen
back40:
        pushraw at39            ; EPC
        load_abs seen
        req
        brnil fail
        pushcode f_nil          ; operand still there
        req
        brnil fail
        pushraw 0x40            ; operand still there
        req
        brnil fail
        rdreg fp
        pushraw 0x0
        req
        brnil fail
        rdreg env
        pushraw 0x6
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 20: TYPE_ERROR: ldenv, stenv with ENV = NIL
        pushraw 0xc0
        store_abs HEX0
        pushraw 0xa4
        store_abs HEX1
        pushraw 32
        store_abs LEDR
        pushraw 1               ; the cause to expect
        store_abs expect
        pushraw back42          ; where the handler returns to
        store_abs resume
        pushi 3
at41:
        ldenv 0
        jmp fail                ; the trap did not happen
back42:
        pushraw at41            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x18            ; operand still there
        req
        brnil fail
        pushraw 1               ; the cause to expect
        store_abs expect
        pushraw back44          ; where the handler returns to
        store_abs resume
        pushi 3
at43:
        stenv 0
        jmp fail                ; the trap did not happen
back44:
        pushraw at43            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x18            ; operand still there
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 21: BOUNDS: objref
        pushraw 0xf9
        store_abs HEX0
        pushraw 0xa4
        store_abs HEX1
        pushraw 33
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        alloc vector, 2
        pushi 0
        pushi 5
        objset
        pushi 1
        pushi 6
        objset
        drop
        pushraw 0x777
        store_abs 0x800c
        pushraw 4               ; the cause to expect
        store_abs expect
        pushraw back46          ; where the handler returns to
        store_abs resume
        pushptr object, 0x8000
        pushi 2
at45:
        objref
        jmp fail                ; the trap did not happen
back46:
        pushraw at45            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x10            ; operand still there
        req
        brnil fail
        pushraw 0x8002          ; operand still there
        req
        brnil fail
        pushraw 4               ; the cause to expect
        store_abs expect
        pushraw back48          ; where the handler returns to
        store_abs resume
        pushptr object, 0x8000
        pushi -1
at47:
        objref
        jmp fail                ; the trap did not happen
back48:
        pushraw at47            ; EPC
        load_abs seen
        req
        brnil fail
        load_abs c_fffffff8     ; operand still there
        req
        brnil fail
        pushraw 0x8002          ; operand still there
        req
        brnil fail
        pushptr object, 0x8000
        pushi 1
        objref
        pushraw 0x30            ; the last index is fine
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 22: BOUNDS: objset
        pushraw 0xa4
        store_abs HEX0
        pushraw 0xa4
        store_abs HEX1
        pushraw 34
        store_abs LEDR
        pushraw 4               ; the cause to expect
        store_abs expect
        pushraw back50          ; where the handler returns to
        store_abs resume
        pushptr object, 0x8000
        pushi 2
        pushi 1
at49:
        objset
        jmp fail                ; the trap did not happen
back50:
        pushraw at49            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x8             ; operand still there
        req
        brnil fail
        pushraw 0x10            ; operand still there
        req
        brnil fail
        pushraw 0x8002          ; operand still there
        req
        brnil fail
        pushraw 4               ; the cause to expect
        store_abs expect
        pushraw back52          ; where the handler returns to
        store_abs resume
        pushptr object, 0x8000
        pushi -1
        pushi 1
at51:
        objset
        jmp fail                ; the trap did not happen
back52:
        pushraw at51            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x8             ; operand still there
        req
        brnil fail
        load_abs c_fffffff8     ; operand still there
        req
        brnil fail
        pushraw 0x8002          ; operand still there
        req
        brnil fail
        load_abs 0x8000
        load_abs c_01000002
        req
        brnil fail
        load_abs 0x8004
        pushraw 0x28
        req
        brnil fail
        load_abs 0x8008
        pushraw 0x30
        req
        brnil fail
        load_abs 0x800c
        pushraw 0x777
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 23: BOUNDS: allocv
        pushraw 0xb0
        store_abs HEX0
        pushraw 0xa4
        store_abs HEX1
        pushraw 35
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xa000
        wrreg hl
        pushraw 4               ; the cause to expect
        store_abs expect
        pushraw back54          ; where the handler returns to
        store_abs resume
        pushi -1
at53:
        allocv vector
        jmp fail                ; the trap did not happen
back54:
        pushraw at53            ; EPC
        load_abs seen
        req
        brnil fail
        load_abs c_fffffff8     ; operand still there
        req
        brnil fail
        rdreg hp
        pushraw 0x8000
        req
        brnil fail
        pushraw 4               ; the cause to expect
        store_abs expect
        pushraw back56          ; where the handler returns to
        store_abs resume
        load_abs c_00080000
at55:
        allocv vector
        jmp fail                ; the trap did not happen
back56:
        pushraw at55            ; EPC
        load_abs seen
        req
        brnil fail
        load_abs c_00080000     ; operand still there
        req
        brnil fail
        rdreg hp
        pushraw 0x8000
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 24: HEAP_FULL: cons, then an exact fit
        pushraw 0x99
        store_abs HEX0
        pushraw 0xa4
        store_abs HEX1
        pushraw 36
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0x8000
        wrreg hl
        pushraw 0x444
        store_abs 0x8000
        pushraw 0x555
        store_abs 0x8004
        pushraw 5               ; the cause to expect
        store_abs expect
        pushraw back58          ; where the handler returns to
        store_abs resume
        pushi 1
        pushi 2
at57:
        cons
        jmp fail                ; the trap did not happen
back58:
        pushraw at57            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x10            ; operand still there
        req
        brnil fail
        pushraw 0x8             ; operand still there
        req
        brnil fail
        rdreg hp
        pushraw 0x8000
        req
        brnil fail
        load_abs 0x8000
        pushraw 0x444
        req
        brnil fail
        load_abs 0x8004
        pushraw 0x555
        req
        brnil fail
        pushraw 0x8000
        wrreg hp
        pushraw 0x8008
        wrreg hl
        pushi 1
        pushi 2
        cons
        pushraw 0x8001
        req
        brnil fail
        rdreg hp
        pushraw 0x8008
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 25: HEAP_FULL: alloc, then an exact fit
        pushraw 0x92
        store_abs HEX0
        pushraw 0xa4
        store_abs HEX1
        pushraw 37
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0x8010
        wrreg hl
        pushraw 0x444
        store_abs 0x8000
        pushraw 0x555
        store_abs 0x8004
        pushraw 5               ; the cause to expect
        store_abs expect
        pushraw back60          ; where the handler returns to
        store_abs resume
        pushi 1
at59:
        alloc vector, 4
        jmp fail                ; the trap did not happen
back60:
        pushraw at59            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x8             ; operand still there
        req
        brnil fail
        rdreg hp
        pushraw 0x8000
        req
        brnil fail
        load_abs 0x8000
        pushraw 0x444
        req
        brnil fail
        load_abs 0x8004
        pushraw 0x555
        req
        brnil fail
        pushraw 0x8000
        wrreg hp
        pushraw 0x8018
        wrreg hl
        pushi 1
        alloc vector, 4
        pushraw 0x8002
        req
        brnil fail
        pushraw 0x8
        req
        brnil fail
        rdreg hp
        pushraw 0x8018
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 26: HEAP_FULL: allocv, then an exact fit
        pushraw 0x82
        store_abs HEX0
        pushraw 0xa4
        store_abs HEX1
        pushraw 38
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0x8010
        wrreg hl
        pushraw 0x444
        store_abs 0x8000
        pushraw 0x555
        store_abs 0x8004
        pushraw 5               ; the cause to expect
        store_abs expect
        pushraw back62          ; where the handler returns to
        store_abs resume
        pushi 4
at61:
        allocv vector
        jmp fail                ; the trap did not happen
back62:
        pushraw at61            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x20            ; operand still there
        req
        brnil fail
        rdreg hp
        pushraw 0x8000
        req
        brnil fail
        load_abs 0x8000
        pushraw 0x444
        req
        brnil fail
        load_abs 0x8004
        pushraw 0x555
        req
        brnil fail
        pushraw 0x8000
        wrreg hp
        pushraw 0x8018
        wrreg hl
        pushi 4
        allocv vector
        pushraw 0x8002
        req
        brnil fail
        rdreg hp
        pushraw 0x8018
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 27: HEAP_FULL: makeenv, then an exact fit
        pushraw 0xf8
        store_abs HEX0
        pushraw 0xa4
        store_abs HEX1
        pushraw 39
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0x8008
        wrreg hl
        pushraw 0x444
        store_abs 0x8000
        pushraw 0x555
        store_abs 0x8004
        pushraw 5               ; the cause to expect
        store_abs expect
        pushraw back64          ; where the handler returns to
        store_abs resume
        pushi 1
        pushi 2
        pushi 3
at63:
        makeenv 3
        jmp fail                ; the trap did not happen
back64:
        pushraw at63            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x18            ; operand still there
        req
        brnil fail
        pushraw 0x10            ; operand still there
        req
        brnil fail
        pushraw 0x8             ; operand still there
        req
        brnil fail
        rdreg hp
        pushraw 0x8000
        req
        brnil fail
        load_abs 0x8000
        pushraw 0x444
        req
        brnil fail
        load_abs 0x8004
        pushraw 0x555
        req
        brnil fail
        pushraw 0x8000
        wrreg hp
        pushraw 0x8010
        wrreg hl
        pushi 1
        pushi 2
        pushi 3
        makeenv 3
        pushraw 0x8002
        req
        brnil fail
        rdreg hp
        pushraw 0x8010
        req
        brnil fail
        load_abs 0x8000
        load_abs c_05000003
        req
        brnil fail
        load_abs 0x8004
        pushraw 0x8
        req
        brnil fail
        load_abs 0x800c
        pushraw 0x18
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 28: HEAP_FULL: makeclosure, then an exact fit
        pushraw 0x80
        store_abs HEX0
        pushraw 0xa4
        store_abs HEX1
        pushraw 40
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0x8000
        wrreg hl
        pushraw 0x444
        store_abs 0x8000
        pushraw 0x555
        store_abs 0x8004
        pushraw 5               ; the cause to expect
        store_abs expect
        pushraw back66          ; where the handler returns to
        store_abs resume
        pushnil
at65:
        makeclosure f_sum
        jmp fail                ; the trap did not happen
back66:
        pushraw at65            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x6             ; operand still there
        req
        brnil fail
        rdreg hp
        pushraw 0x8000
        req
        brnil fail
        load_abs 0x8000
        pushraw 0x444
        req
        brnil fail
        load_abs 0x8004
        pushraw 0x555
        req
        brnil fail
        pushraw 0x8000
        wrreg hp
        pushraw 0x8008
        wrreg hl
        pushnil
        makeclosure f_sum
        pushraw 0x8003
        req
        brnil fail
        rdreg hp
        pushraw 0x8008
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 29: two errors at once: which one is reported
        pushraw 0x90
        store_abs HEX0
        pushraw 0xa4
        store_abs HEX1
        pushraw 41
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0x8000
        wrreg hl
        pushraw 1               ; the cause to expect
        store_abs expect
        pushraw back68          ; where the handler returns to
        store_abs resume
        pushi 1
at67:
        makeclosure f_sum
        jmp fail                ; the trap did not happen
back68:
        pushraw at67            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x8             ; operand still there
        req
        brnil fail
        rdreg hp
        pushraw 0x8000
        req
        brnil fail
        pushraw 1               ; the cause to expect
        store_abs expect
        pushraw back70          ; where the handler returns to
        store_abs resume
        pushnil
at69:
        allocv vector
        jmp fail                ; the trap did not happen
back70:
        pushraw at69            ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x6             ; operand still there
        req
        brnil fail
        rdreg hp
        pushraw 0x8000
        req
        brnil fail
        pushraw 4               ; the cause to expect
        store_abs expect
        pushraw back72          ; where the handler returns to
        store_abs resume
        pushi -1
at71:
        allocv vector
        jmp fail                ; the trap did not happen
back72:
        pushraw at71            ; EPC
        load_abs seen
        req
        brnil fail
        load_abs c_fffffff8     ; operand still there
        req
        brnil fail
        rdreg hp
        pushraw 0x8000
        req
        brnil fail
        pushraw 1               ; the cause to expect
        store_abs expect
        pushraw back74          ; where the handler returns to
        store_abs resume
        pushptr cons, 0x8000
        pushi -1
at73:
        objref
        jmp fail                ; the trap did not happen
back74:
        pushraw at73            ; EPC
        load_abs seen
        req
        brnil fail
        load_abs c_fffffff8     ; operand still there
        req
        brnil fail
        pushraw 0x8001          ; operand still there
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 2A: HEAP_FULL, make room, run the same cons again
        pushraw 0x88
        store_abs HEX0
        pushraw 0xa4
        store_abs HEX1
        pushraw 42
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0x8000
        wrreg hl
        pushraw 5               ; the cause to expect
        store_abs expect
        pushraw more_room       ; where the handler returns to
        store_abs resume
        pushi 1
        pushi 2
again:
        cons
        jmp retried
more_room:
        pushraw again           ; EPC
        load_abs seen
        req
        brnil fail
        pushraw 0x8008
        wrreg hl
        jmp again
retried:
        pushraw 0x8001
        req
        brnil fail
        load_abs expect
        pushraw 0x0             ; the trap did happen
        req
        brnil fail
        load_abs 0x8000
        pushraw 0x8
        req
        brnil fail
        load_abs 0x8004
        pushraw 0x10
        req
        brnil fail
        rdreg sp                ; the stack must be empty again
        load_abs c_00010000
        req
        brnil fail

; ---- 2B: fill the heap with pairs, then add them up
        pushraw 0x83
        store_abs HEX0
        pushraw 0xa4
        store_abs HEX1
        pushraw 43
        store_abs LEDR
        pushraw 0x8000
        wrreg hp
        pushraw 0xf000
        wrreg hl
        pushraw 5               ; the cause to expect
        store_abs expect
        pushraw heap_end        ; where the handler returns to
        store_abs resume
        pushi 0
        pushnil
fill_heap:
        over                    ; i i list
        swap
fill_at:
        cons
        swap
        pushi 1
        fxadd
        swap
        jmp fill_heap
heap_end:
        pushraw fill_at         ; EPC
        load_abs seen
        req
        brnil fail
        store_abs v_a
        pushraw 0x7000          ; (0xf000 - 0x8000) / 8 pairs
        req
        brnil fail
        pushraw 0x7000
        req
        brnil fail
        rdreg hp
        pushraw 0xf000
        req
        brnil fail
        load_abs v_a
        pushraw 0xeff9
        req
        brnil fail
        pushi 0
        store_abs v_n
        load_abs v_a
add_up:
        dup
        car
        load_abs v_n
        fxadd
        store_abs v_n
        cdr
        dup
        brnil added
        jmp add_up
added:
        pushraw 0x6
        req
        brnil fail
        load_abs v_n
        load_abs c_030fc800
        req
        brnil fail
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
f_sum:                          ; (list) -> the sum of its elements
        ldarg 0
        brnil sum_end
        ldarg 0
        car
        ldarg 0
        cdr
        call f_sum, 1
        fxadd
        ret
sum_end:
        pushi 0
        ret
f_nil:                          ; () -> 12
        pushi 12
        ret
f_count:                        ; () -> add 1 to slot 0, return it
        ldenv 0
        pushi 1
        fxadd
        dup
        stenv 0
        ret
f_adder:                        ; (n) -> a closure that adds n
        ldarg 0
        makeenv 1
        makeclosure f_add
        ret
f_add:
        ldarg 0
        ldenv 0
        fxadd
        ret
f_map:                          ; (closure, list) -> new list
        ldarg 1
        brnil map_end
        ldarg 1
        car
        ldarg 0
        callc 1
        ldarg 1
        cdr
        ldarg 0
        call f_map, 2
        cons
        ret
map_end:
        pushnil
        ret
f_rec:                          ; (n) -> n + ... + 1, slot 0 is this closure
        ldarg 0
        pushi 0
        fxeq
        brtrue rec_end
        ldarg 0
        ldarg 0
        pushi 1
        fxsub
        ldenv 0
        callc 1
        fxadd
        ret
rec_end:
        pushi 0
        ret
; The stack below the frame: 9, arg1 = 2, arg0 = 1.
f_frame:
        rdreg sp
        load_abs c_0001001c     ; FP + 16
        req
        brnil fail
        rdreg fp
        load_abs c_0001000c
        req
        brnil fail
        load_abs c_0001000c     ; saved FP
        load_32
        pushraw 0x0
        req
        brnil fail
        load_abs c_00010010     ; saved ENV
        load_32
        pushraw 0x8002
        req
        brnil fail
        load_abs c_00010014     ; return PC
        load_32
        pushraw ret_frame
        req
        brnil fail
        load_abs c_00010018     ; argc
        load_32
        pushraw 0x2
        req
        brnil fail
        rdreg env
        pushraw 0x800a          ; the closure's environment
        req
        brnil fail
        ldenv 0
        pushraw 0x160
        req
        brnil fail
        ldarg 0
        pushraw 0x8
        req
        brnil fail
        ldarg 1
        pushraw 0x10
        req
        brnil fail
        argc
        pushraw 0x10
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
v_a:    .word 0
v_b:    .word 0
v_i:    .word 0
v_j:    .word 0
v_n:    .word 0
c_00010000: .word 0x00010000
c_0001000c: .word 0x0001000c
c_00010010: .word 0x00010010
c_00010014: .word 0x00010014
c_00010018: .word 0x00010018
c_0001001c: .word 0x0001001c
c_00027420: .word 0x00027420
c_0007fff8: .word 0x0007fff8
c_00080000: .word 0x00080000
c_01000000: .word 0x01000000
c_01000001: .word 0x01000001
c_01000002: .word 0x01000002
c_01000003: .word 0x01000003
c_02000000: .word 0x02000000
c_02000004: .word 0x02000004
c_03000001: .word 0x03000001
c_030fc800: .word 0x030fc800
c_04000003: .word 0x04000003
c_05000000: .word 0x05000000
c_05000001: .word 0x05000001
c_05000002: .word 0x05000002
c_05000003: .word 0x05000003
c_05000005: .word 0x05000005
c_050000ff: .word 0x050000ff
c_06001234: .word 0x06001234
c_07000002: .word 0x07000002
c_0700012c: .word 0x0700012c
c_07a5ffff: .word 0x07a5ffff
c_fffffff8: .word 0xfffffff8
