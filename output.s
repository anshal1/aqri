.intel_syntax noprefix
                .global _start
                .text
                _start:

            _exit:
            mov rax, 60
            mov rdi, 0
            syscall
            .data
__x__: .quad 100
__z__: .string "test"
__test__: .string "test"
__hello__: .string "2000"
___hello___: .quad 200
