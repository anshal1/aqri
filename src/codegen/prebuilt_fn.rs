pub mod prebuilt_fn {
    pub fn exit_fn(exit_code: u64) -> String {
        format!(
            r#"
            _exit:
            mov rax, 60
            mov rdi, {exit_code}
            syscall
            "#
        )
    }
    pub fn str_len() -> String {
        // accorind to system v load the paramter in rdi
        // a functions return value is stored in rax
        r#"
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
        "#
        .to_string()
    }

    pub fn print_fn() -> String {
        // load the string in rdi
        format!(
            r#"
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

        "#
        )
        .to_string()
    }
}
