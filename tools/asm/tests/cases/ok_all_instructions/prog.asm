; every instruction in the spec, once, in spec order; numbers only, no labels
        nop
        halt
        trap type_error
        iret
        rdreg sp
        wrreg status
        in
        out
        pushi 1
        pushraw 0x1234
        pushspecial unbound
        pushnil
        pusht
        pushunbound
        pusheof
        pushcode 0x0100
        dup
        drop
        swap
        over
        rot
        pick 2
        pushptr object, 0x0040
        radd
        rsub
        rand
        ror
        rxor
        rnot
        rshl
        rshr
        rsar
        req
        rult
        rslt
        fxadd
        fxsub
        fxeq
        fxlt
        fxmul
        fxdiv
        fxmod
        fxneg
        fxle
        fxgt
        fxge
        rawfix
        codeaddr
        fixraw
        eq
        tagof
        ptraddr
        settag code
        tagp special
        jmp 0x0200
        jmp_star
        brnil 0x0008
        brtrue 0x000c
        call 0x0300, 1
        callc 2
        ret
        tailcall 0x0304, 3
        tailcallc 4
        load_8
        load_16
        load_32
        store_8
        store_16
        store_32
        load_abs 0xff00
        store_abs 0xff04
        cons
        car
        cdr
        rplaca
        rplacd
        alloc symbol, 3
        allocv bytevector
        objref
        objset
        objlen
        objtype
        enter 1
        ldarg 0
        starg 1
        ldlocal 2
        stlocal 3
        ldenv 4
        stenv 5
        makeenv 6
        makeclosure 0x0400
        closureenv
        closurecode
        ldglobal 7
        stglobal 8
        argc
        argref
