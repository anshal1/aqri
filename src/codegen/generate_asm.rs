pub mod generate_asm {
    use std::{
        collections::HashMap,
        env,
        fs::{self, File},
        io::Write,
        path::Path,
        process::Command,
    };

    use crate::{
        ast::ast::{AST, Expression, Types, VarDeclaration},
        codegen::prebuilt_fn::prebuilt_fn::{exit_fn, print_fn, str_len},
        utils::escape_string,
    };
    pub struct Codegen {
        // for storing intialized variables
        data: String,
        functions_dec: HashMap<String, String>,
        functions_call: String,
        ast: Vec<AST>,
        var_exp_map: HashMap<String, Option<Expression>>,
        idx: usize,
    }

    impl Codegen {
        pub fn new(ast: &Vec<AST>) -> Self {
            Codegen {
                data: String::from(""),
                ast: ast.clone(),
                var_exp_map: HashMap::new(),
                idx: 0,
                functions_dec: HashMap::new(),
                functions_call: String::new(),
            }
        }

        pub fn generate(&mut self) {
            loop {
                let ast = if let Some(a) = self.ast.get(self.idx) {
                    a.clone()
                } else {
                    break;
                };
                match &ast {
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
                    _ => {}
                }
                self.idx += 1;
            }
            self.create_asm_file();
        }

        fn translate_var(&mut self, var: &VarDeclaration) {
            let val = self.get_value_from_expression(&var.value);
            match var.v_type {
                Types::STR => {
                    self.data
                        .push_str(format!("__{}__: .string \"{}\"\n", var.name, val).as_str());
                }
                Types::INT => {
                    self.data
                        .push_str(format!("__{}__: .quad {}\n", var.name, val).as_str());
                }
                _ => {}
            }
        }

        fn translate_prt_fn(&mut self, parameters: &Vec<Expression>) {
            for parameter in parameters {
                // currently the print function is not implemented for number so avoid the code that prints numbers
                match parameter {
                    Expression::String(s) => {
                        let s = format!("{}\n", s);
                        let s = escape_string(&s);
                        self.data.push_str(
                            format!("__prt__{}__: .string \"{}\"\n", self.idx, s).as_str(),
                        );
                        self.functions_call.push_str(
                            format!(
                                "
                            lea rdi, [__prt__{}__]
                            call _print

                            ",
                                self.idx
                            )
                            .as_str(),
                        );
                    }
                    Expression::Identifier(i) => {
                        self.functions_call.push_str(
                            format!(
                                "
                            lea rdi, [__{}__]
                            call _print

                            ",
                                i.replace("\"", "")
                            )
                            .as_str(),
                        );
                    }
                    Expression::Number(n) => {
                        self.data
                            .push_str(format!("__prt__{}__: .quad {n}", self.idx).as_str());
                        self.functions_call.push_str(
                            format!(
                                "
                            lea rdi, [__prt__{}__]
                            call _print

                            ",
                                self.idx
                            )
                            .as_str(),
                        );
                    }
                    _ => {}
                }
            }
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
            let objectfile = Command::new("as")
                .arg("--64")
                .arg(path.to_str().unwrap())
                .arg("-o")
                .arg("aqri.o")
                .output()
                .unwrap();
            let executable = Command::new("ld")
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
