.intel_syntax noprefix
                .global _start
                .text

                _start:
                
                            lea rdi, [__prt__5__]
                            call _print

                            
                            lea rdi, [__test__]
                            call _print

                            
                            lea rdi, [__hello__]
                            call _print

                            
                
            _exit:
            mov rax, 60
            mov rdi, 0
            syscall
            
                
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
        
                .data
                __x__: .quad 100
__z__: .string "test\n"
__test__: .string "test\n"
__hello__: .string "2000\n"
___hello___: .quad 200
__prt__5__: .string "hello_\n"