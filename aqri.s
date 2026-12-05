.intel_syntax noprefix
                .global _start
                .text

                _start:
                
                            lea rdi, [__test__]
                            call _print

                            
                            lea rdi, [__multi_line__]
                            call _print

                            
                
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
                __test__: .string "Hello World\n"
__multi_line__: .string "This is a multiline message\n"
__x__: .quad 1000
__y__: .quad 1000
__z__: .quad 1000
__this_scope__: .string "hello\n"