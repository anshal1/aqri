pub mod generate_asm {
    use std::{
        collections::HashMap,
        env,
        fs::{self, File},
        io::Write,
        path::Path,
        process::{Command, exit},
    };

    use crate::{
        ast::ast::{
            AST, ComparisonOperator, Condition, Expression, IfStatement, Types, VarDeclaration,
        },
        codegen::{
            prebuilt_fn::prebuilt_fn::{exit_fn, print_fn, str_len},
            scope::codegen_scope::CodegenScope,
        },
        utils::escape_string,
    };
    pub struct Codegen {
        // for storing intialized variables
        data: String,
        functions_dec: HashMap<String, String>,
        functions_call: String,
        ast: Vec<AST>,
        var_exp_map: HashMap<String, Option<Expression>>,
        next_identifier_id: usize,
        // storing variable name in the source code, variable name in asm
        scope: CodegenScope,
    }

    impl Codegen {
        pub fn new(ast: &Vec<AST>) -> Self {
            Codegen {
                data: String::from(""),
                ast: ast.clone(),
                var_exp_map: HashMap::new(),
                next_identifier_id: 0,
                functions_dec: HashMap::new(),
                functions_call: String::new(),
                scope: CodegenScope::new(),
            }
        }
        fn generate_code(&mut self, asts: &Vec<AST>) {
            self.scope.enter_scope();
            for ast in asts {
                // update the identifer number every iteration
                self.next_identifier_id += 1;
                match ast {
                    AST::VarDeclaration(var) => {
                        self.var_exp_map
                            .insert(String::from(&var.name), var.value.clone());
                        self.translate_var(var);
                    }
                    AST::FnCall(fn_) => {
                        if fn_.name == "prt" {
                            if let Some(_) = self.functions_dec.get(&fn_.name) {
                            } else {
                                self.functions_dec
                                    .insert(String::from(&fn_.name), print_fn());
                                self.functions_dec.insert("str_len".to_string(), str_len());
                            };
                            self.translate_prt_fn(&fn_.parameter);
                        } else {
                        }
                    }
                    AST::IfStatement(if_) => {
                        self.translate_if_else(if_);
                    }
                    _ => {}
                }
            }
            self.scope.exit_scope();
        }
        pub fn generate(&mut self) {
            let asts = self.ast.clone();
            self.generate_code(&asts);
            self.create_asm_file();
        }

        fn translate_var(&mut self, var: &VarDeclaration) {
            let val = self.get_value_from_expression(&var.value);
            let var_name = format!("__{}__{}", var.name, self.next_identifier_id);
            match self
                .scope
                .declare_variable(String::from(&var.name), String::from(&var_name))
            {
                Ok(_) => {}
                Err(e) => {
                    println!("{}", e);
                    exit(0)
                }
            }
            match var.v_type {
                Types::STR => {
                    self.data
                        .push_str(format!("{}: .string \"{}\"\n", var_name, val).as_str());
                }
                Types::INT => {
                    self.data
                        .push_str(format!("{}: .quad {}\n", var_name, val).as_str());
                }
                _ => {}
            }
        }
        // creating a variable name for those parameter that are not variable like prt("Hello"), here "Hello" is not stored in a variable so we create a unique name and save it in the asm
        fn insert_varname_if_itsnot_variable(&mut self, exp: &Expression) -> String {
            match exp {
                Expression::Number(n) => {
                    match self.scope.declare_variable(
                        String::from(self.next_identifier_id.to_string()),
                        String::from(format!("__{}__", self.next_identifier_id)),
                    ) {
                        Ok(_) => {}
                        Err(e) => {
                            println!("{}", e);
                            exit(0)
                        }
                    }
                    self.data.push_str(
                        format!("__{}__: .quad {}\n", self.next_identifier_id, n).as_str(),
                    );
                    return format!("__{}__", self.next_identifier_id);
                }
                Expression::String(s) => {
                    let s = format!("{}\n", s);
                    let s = escape_string(&s);
                    match self.scope.declare_variable(
                        String::from(self.next_identifier_id.to_string()),
                        String::from(format!("__{}__", self.next_identifier_id)),
                    ) {
                        Ok(_) => {}
                        Err(e) => {
                            println!("{}", e);
                            exit(0)
                        }
                    }
                    self.data.push_str(
                        format!("__{}__: .string \"{}\"\n", self.next_identifier_id, s).as_str(),
                    );
                    return format!("__{}__", self.next_identifier_id);
                }
                Expression::Identifier(i) => {
                    return self.get_asmvarname_from_sourcevar(i);
                }
            }
        }
        fn translate_prt_fn(&mut self, parameters: &Vec<Expression>) {
            for parameter in parameters {
                self.insert_varname_if_itsnot_variable(parameter);
                // currently the print function is not implemented for number so avoid the code that prints numbers
                match parameter {
                    Expression::String(_) => {
                        let var_name = self
                            .get_asmvarname_from_sourcevar(&self.next_identifier_id.to_string());
                        self.functions_call.push_str(
                            format!(
                                "
                            lea rdi, [{}]
                            call _print

                            ",
                                var_name
                            )
                            .as_str(),
                        );
                    }
                    Expression::Identifier(i) => {
                        let var_name = self.get_asmvarname_from_sourcevar(i);
                        self.functions_call.push_str(
                            format!(
                                "
                            lea rdi, [{}]
                            call _print

                            ",
                                var_name
                            )
                            .as_str(),
                        );
                    }
                    Expression::Number(_) => {
                        let var_name = self
                            .get_asmvarname_from_sourcevar(&self.next_identifier_id.to_string());
                        self.functions_call.push_str(
                            format!(
                                "
                            lea rdi, [{}]
                            call _print

                            ",
                                var_name
                            )
                            .as_str(),
                        );
                    }
                    _ => {}
                }
            }
        }

        fn translate_code_block(&mut self, code_block: &Vec<AST>, fn_name: String) {
            if code_block.len() == 0 {
                return;
            }
            self.functions_call.push_str(&fn_name);
            self.generate_code(code_block);
        }
        fn translate_ifelse_condition(&mut self, condition: &Condition) {
            let idx = self.next_identifier_id;
            let varname1 = self.insert_varname_if_itsnot_variable(&condition.value1);
            self.next_identifier_id += 1;
            let varname2 = self.insert_varname_if_itsnot_variable(&condition.value2);
            match condition.operator {
                ComparisonOperator::SELF => {
                    let if_call = format!(
                        "__if__call__{}:
                    lea rdx, [{}]
                    mov rdi, [rdx]
                    cmp rdi, 0
                    je __else__{}
                    ",
                        idx, varname1, idx,
                    );
                    self.functions_call.push_str(if_call.as_str());
                }
                ComparisonOperator::EQ => {
                    let if_call = format!(
                        "__if__call__{}:
                        lea rdx, [{}]
                        mov rdi, [rdx]
                        lea rdx, [{}]
                        mov rsi, [rdx]
                        cmp rdi, rsi
                        jne __else__{}
                        ",
                        idx, varname1, varname2, idx
                    );
                    self.functions_call.push_str(if_call.as_str());
                }
                ComparisonOperator::NEQ => {
                    let if_call = format!(
                        "__if__call__{}:
                        lea rdx, [{}]
                        mov rdi, [rdx]
                        lea rdx, [{}]
                        mov rsi, [rdx]
                        cmp rdi, rsi
                        je __else__{}
                        ",
                        idx, varname1, varname2, idx
                    );
                    self.functions_call.push_str(if_call.as_str());
                }
                ComparisonOperator::GT => {
                    let if_call = format!(
                        "__if__call__{}:
                        lea rdx, [{}]
                        mov rdi, [rdx]
                        lea rdx, [{}]
                        mov rsi, [rdx]
                        cmp rdi, rsi
                        jl __else__{}
                        ",
                        idx, varname1, varname2, idx
                    );
                    self.functions_call.push_str(if_call.as_str());
                }
                ComparisonOperator::LT => {
                    let if_call = format!(
                        "__if__call__{}:
                        lea rdx, [{}]
                        mov rdi, [rdx]
                        lea rdx, [{}]
                        mov rsi, [rdx]
                        cmp rdi, rsi
                        jg __else__{}
                        ",
                        idx, varname1, varname2, idx
                    );
                    self.functions_call.push_str(if_call.as_str());
                }
                ComparisonOperator::GTE => {
                    let if_call = format!(
                        "__if__call__{}:
                        lea rdx, [{}]
                        mov rdi, [rdx]
                        lea rdx, [{}]
                        mov rsi, [rdx]
                        cmp rdi, rsi
                        jl __else__{}
                        ",
                        idx, varname1, varname2, idx
                    );
                    self.functions_call.push_str(if_call.as_str());
                }
                ComparisonOperator::LTE => {
                    let if_call = format!(
                        "__if__call__{}:
                        lea rdx, [{}]
                        mov rdi, [rdx]
                        lea rdx, [{}]
                        mov rsi, [rdx]
                        cmp rdi, rsi
                        jg __else__{}
                        ",
                        idx, varname1, varname2, idx
                    );
                    self.functions_call.push_str(if_call.as_str());
                }
            }
        }

        fn translate_if_else(&mut self, if_: &IfStatement) {
            let idx = self.next_identifier_id;
            for condition in &if_.condition {
                self.translate_ifelse_condition(condition);
            }
            self.translate_code_block(&if_.body, format!("__if__{}:", idx));
            self.functions_call.push_str(
                format!(
                    "call __if__exit__{}

                    ",
                    idx
                )
                .as_str(),
            );
            if if_.else_body.len() == 0 {
                self.functions_call.push_str(
                    format!(
                        "__else__{}:

                        ",
                        idx
                    )
                    .as_str(),
                );
            } else {
                self.translate_code_block(&if_.else_body, format!("__else__{}:", idx));
            }
            self.functions_call.push_str(
                format!(
                    "__if__exit__{}:

                    ",
                    idx
                )
                .as_str(),
            );
        }

        fn get_value_from_expression(&mut self, value: &Option<Expression>) -> String {
            let exp = if let Some(ex) = value {
                ex
            } else {
                &Expression::String("".to_string())
            };
            match exp {
                Expression::String(s) => {
                    let s = format!("{}\n", s);
                    escape_string(&s)
                }
                Expression::Number(n) => String::from(n),
                Expression::Identifier(i) => {
                    let iden_val = match self.var_exp_map.get(i) {
                        Some(v) => v,
                        None => &Some(Expression::String("".to_string())),
                    };
                    self.get_value_from_expression(&iden_val.clone())
                }
            }
        }
        fn get_asmvarname_from_sourcevar(&mut self, sourcecode_name: &String) -> String {
            match self.scope.get_variable(sourcecode_name) {
                Some(name) => return String::from(name),
                None => {
                    println!("Variable not found during codegen");
                    exit(0)
                }
            }
        }
        fn generate_asm(&mut self) -> String {
            let mut fn_declare = String::new();
            for val in self.functions_dec.values() {
                fn_declare.push_str(val.as_str());
            }
            let code = format!(
                "
                .intel_syntax noprefix
                .global _start
                .text

                _start:
                {}
                {}
                {}
                .data
                {}",
                self.functions_call,
                exit_fn(0),
                fn_declare,
                self.data
            );
            code.trim().to_string()
        }

        fn create_asm_file(&mut self) {
            let code = self.generate_asm();
            let cwd = env::current_dir().unwrap();
            let path = Path::join(&cwd, "aqri.s");
            if path.exists() {
                fs::remove_file(&path).unwrap();
            }
            let mut file = File::create(&path).unwrap();
            file.write_all(code.as_bytes()).unwrap();
            file.flush().unwrap();
            let objectfile = Command::new(Path::new(&cwd).join("./build/as"))
                .arg("--64")
                .arg(path.to_str().unwrap())
                .arg("-o")
                .arg("aqri.o")
                .output()
                .unwrap();
            let executable = Command::new(Path::new(&cwd).join("./build/ld"))
                .arg(Path::join(&cwd, "aqri.o").to_str().unwrap())
                .arg("-o")
                .arg("aqri")
                .output()
                .unwrap();
            println!("Object File Status: {}", objectfile.status);
            if let Some(_) = objectfile.status.code() {
                // if path.exists() {
                //     fs::remove_file(path).unwrap();
                // }
            }
            println!("Executable File Status: {}", executable.status);
            if let Some(_) = executable.status.code() {
                let path = Path::join(&cwd, "aqri.o");
                if path.exists() {
                    fs::remove_file(path).unwrap();
                }
            }
            let assembler_message = format!(
                "Assembling: {}",
                String::from_utf8_lossy(&objectfile.stderr)
            );
            println!("{}", assembler_message);
            let linker_message =
                format!("Linking: {}", String::from_utf8_lossy(&executable.stderr));
            if !linker_message.is_empty() {
                println!("{}", linker_message)
            }
        }
    }
}
