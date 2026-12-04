pub mod prebuilt_fn {
    pub fn exit(exit_code: u64) -> String {
        format!(
            r#"
            _exit:
            mov rax, 60
            mov rdi, {exit_code}
            syscall
            "#
        )
    }
}
