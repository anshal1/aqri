.intel_syntax noprefix
                .global _start
                .text

                _start:
                
                            lea rdi, [__3__]
                            call _print

                            
                            lea rdi, [__4__]
                            call _print

                            __if__call__5:
                    lea rdx, [__5__]
                    mov rdi, [rdx]
                    cmp rdi, 0
                    je __else__5
                    __if__5:
                            lea rdi, [__7__]
                            call _print

                            call __if__exit__5

                    __else__5:
                            lea rdi, [__8__]
                            call _print

                            __if__exit__5:

                    __if__call__10:
                        lea rdx, [__x__9]
                        mov rdi, [rdx]
                        lea rdx, [__11__]
                        mov rsi, [rdx]
                        cmp rdi, rsi
                        jne __else__10
                        __if__10:
                            lea rdi, [__12__]
                            call _print

                            call __if__exit__10

                    __else__10:

                        __if__exit__10:

                    __if__call__13:
                        lea rdx, [__x__9]
                        mov rdi, [rdx]
                        lea rdx, [__14__]
                        mov rsi, [rdx]
                        cmp rdi, rsi
                        jl __else__13
                        __if__13:
                            lea rdi, [__15__]
                            call _print

                            call __if__exit__13

                    __else__13:

                        __if__exit__13:

                    __if__call__16:
                        lea rdx, [__x__9]
                        mov rdi, [rdx]
                        lea rdx, [__17__]
                        mov rsi, [rdx]
                        cmp rdi, rsi
                        jg __else__16
                        __if__16:
                            lea rdi, [__18__]
                            call _print

                            call __if__exit__16

                    __else__16:

                        __if__exit__16:

                    __if__call__19:
                        lea rdx, [__x__9]
                        mov rdi, [rdx]
                        lea rdx, [__20__]
                        mov rsi, [rdx]
                        cmp rdi, rsi
                        jg __else__19
                        __if__19:
                            lea rdi, [__21__]
                            call _print

                            call __if__exit__19

                    __else__19:

                        __if__exit__19:

                    __if__call__22:
                        lea rdx, [__x__9]
                        mov rdi, [rdx]
                        lea rdx, [__23__]
                        mov rsi, [rdx]
                        cmp rdi, rsi
                        jl __else__22
                        __if__22:
                            lea rdi, [__24__]
                            call _print

                            call __if__exit__22

                    __else__22:

                        __if__exit__22:

                    __if__call__25:
                        lea rdx, [__x__9]
                        mov rdi, [rdx]
                        lea rdx, [__26__]
                        mov rsi, [rdx]
                        cmp rdi, rsi
                        je __else__25
                        __if__25:
                            lea rdi, [__27__]
                            call _print

                            call __if__exit__25

                    __else__25:

                        __if__exit__25:

                    
                
            _exit:
            mov rax, 60
            mov rdi, 0
            syscall
            
                
        _str_len:
        mov rsi, rdi
        xor rcx, rcx
        loop:
        mov bl, [rsi]
        cmp bl, 0
        je _str_len_exit
        inc rsi
        inc rcx
        jmp loop
        _str_len_exit:
        mov rax, rcx
        ret
        
        _print:
        push rdi
        call _str_len
        pop rdi
        mov rdx, rax # move the len of the string in the rdx as syscall needs it in rdx
        mov rsi, rdi
        mov rax, 1
        mov rdi, 1
        syscall
        ret

        
                .data
                __z__1: .string "Hello\n"
__t__2: .quad 200
__3__: .string "Hello world\n"
__4__: .string "Hello world\n"
__5__: .quad 0
__6__: .quad 0
__7__: .string "Inside if hello world\n"
__8__: .string "Inside else hello world\n"
__x__9: .quad 100
__11__: .quad 100
__12__: .string "X is equal to 100\n"
__14__: .quad 10
__15__: .string "x is greater than equal to 10\n"
__17__: .quad 100
__18__: .string "x is less than equal to 100\n"
__20__: .quad 1000
__21__: .string "x is less than 1000\n"
__23__: .quad 50
__24__: .string "x is greater than 50\n"
__26__: .quad 50
__27__: .string "x is not equal to 50\n"