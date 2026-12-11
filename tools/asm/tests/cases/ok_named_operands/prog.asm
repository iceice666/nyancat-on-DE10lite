; every name in every [fields.*] table, and name operands next to number operands
        trap type_error
        trap overflow
        trap div_zero
        trap bounds
        trap heap_full
        trap invalid
        trap alignment
        trap bad_frame
        trap unimpl
        trap vblank
        trap user
        rdreg sp
        rdreg fp
        rdreg hp
        rdreg hl
        rdreg env
        rdreg tvec
        rdreg epc
        rdreg cause
        rdreg gb
        rdreg status
        wrreg hp
        pushspecial nil
        pushspecial true
        pushspecial unbound
        pushspecial eof
        settag fixnum
        settag cons
        settag object
        settag closure
        settag char
        settag code
        settag special
        settag reserved
        allocv vector
        allocv string
        allocv symbol
        allocv bignum
        allocv environment
        allocv bytevector
        allocv record
        pushptr fixnum, 0
        pushptr cons, 0x1234
        pushptr reserved, 8
        alloc record, 65535
