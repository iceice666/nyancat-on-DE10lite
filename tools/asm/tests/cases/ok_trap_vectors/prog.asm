; a trap entry table like the OS will have (TVEC = 0): reset at 0x000,
; cause 1 at 0x004, vblank (16) at 0x040, user (128) at 0x200
        .org 0x000
        jmp os.main
        jmp os.type_error
        .org 0x040
        jmp os.vblank
        .org 0x200
        jmp os.user
os.main:        halt
os.type_error:  halt
os.vblank:      iret
os.user:        iret
