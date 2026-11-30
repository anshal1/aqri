.intel_syntax noprefix
.global _start
.text
# syscall info - https://syscall.sh/

_start:
call print
jmp exit
# exit program
exit:
mov rax, 60
mov rdi, 0
syscall

print:
mov rax, 1
mov rdi, 1
lea rsi, [message]
lea rdx, [mess_len]
syscall
ret

.data
message: .ascii "Hello World\n"
mess_len = . - message
