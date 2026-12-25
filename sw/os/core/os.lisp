
(extern (enable-interrupts) sys.enable_interrupts)
(extern (use-os-globals) sys.use_os_globals)
(extern (task-entry) sys.task_entry)
(extern (peek addr) sys.peek)
(extern (poke! addr v) sys.poke)
(extern (saved-ref i) sys.saved_ref)
(extern (saved-set! i v) sys.saved_set)
(extern (set-trap-handler cause handler) rt.set_trap_handler)
(extern (syscall0 i) rt.syscall0)

(define task_started #nil)
(define ticks 0)

(define (main) 
    (set-trap-handler 16 vblank_handler)
    (set-trap-handler 128 syscall_handler)
    (syscall0 -1)
)

(define (vblank_handler cause epc)
    (use-os-globals)
    (set! ticks (+ ticks 1))
    0
)

(define (syscall_handler cause epc)
    (use-os-globals)
    (let ((addr (- (saved-ref 0) 4)))
    (let ((v (peek addr)))
        (if (fixnum? v)
            (if (and (not task_started) (= v -1))
                (begin
                    (set! task_started #t)
                    (saved-set! 0 #x10000)
                    (saved-set! 1 0)
                    (saved-set! 2 0)
                    (saved-set! 3 0)
                    (saved-set! 4 #nil)
                    (saved-set! 6 (task-entry))
                    (enable-interrupts)
                    0
                )
                (if (= v 0)
                    (begin (poke! addr #nil) 0)
                    2
                ))
            2
        )
    ))
)
