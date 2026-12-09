pub mod codegen_scope {
    use std::collections::HashMap;

    pub struct CodegenScope {
        scope: Vec<HashMap<String, String>>,
    }
    impl CodegenScope {
        pub fn new() -> Self {
            CodegenScope { scope: vec![] }
        }
        pub fn enter_scope(&mut self) {
            self.scope.push(HashMap::new());
        }
        pub fn exit_scope(&mut self) {
            if self.scope.len() > 1 {
                self.scope.pop();
            }
        }
        pub fn declare_variable(
            &mut self,
            sourcecode_name: String,
            asmcode_name: String,
        ) -> Result<(), String> {
            let current_scope = self.scope.last_mut().unwrap();
            current_scope.insert(sourcecode_name, asmcode_name);
            Ok(())
        }
        pub fn get_variable(&mut self, sourcecode_name: &String) -> Option<&String> {
            self.scope
                .iter()
                .rev()
                .find_map(|scope| scope.get(sourcecode_name))
        }
    }
}
