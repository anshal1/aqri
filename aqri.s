.intel_syntax noprefix
                .global _start
                .text

                _start:
                
                            lea rdi, [__s__]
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
                __i__: .quad 100
__s__: .string "2000\n"