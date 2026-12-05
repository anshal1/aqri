.intel_syntax noprefix
                .global _start
                .text

                _start:
                
                
            _exit:
            mov rax, 60
            mov rdi, 0
            syscall
            
                
                .data
                __x__: .quad 18