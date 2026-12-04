pub mod generate_asm {
    use std::{
        collections::HashMap,
        env,
        fs::{self, File},
        io::{BufWriter, Write},
        os,
        path::Path,
        process::exit,
    };

    use crate::{
        ast::ast::{AST, Expression, Types, VarDeclaration},
        codegen::prebuilt_fn::prebuilt_fn,
    };
    pub struct Codegen {
        code: String,
        ast: Vec<AST>,
        var_exp_map: HashMap<String, Option<Expression>>,
        idx: usize,
    }

    impl Codegen {
        pub fn new(ast: &Vec<AST>) -> Self {
            let boilerplate_code = r#"
                .intel_syntax noprefix
                .global _start
                .text
                _start:
                "#;
            Codegen {
                code: String::from(boilerplate_code),
                ast: ast.clone(),
                var_exp_map: HashMap::new(),
                idx: 0,
            }
        }

        pub fn generate(&mut self) {
            self.code.push_str(&prebuilt_fn::exit(0).to_string());
            self.code.push_str(".data\n");
            loop {
                if let Some(ast) = self.ast.get(self.idx) {
                    match ast.clone() {
                        AST::VarDeclaration(var) => {
                            self.translate_variables(&var);
                        }
                        _ => {}
                    }
                } else {
                    break;
                }
                self.idx += 1;
            }
            self.generate_asm_file();
        }
        fn translate_variables(&mut self, var: &VarDeclaration) {
            self.var_exp_map
                .insert(String::from(&var.name), var.value.clone());
            match &var.v_type {
                Types::STR => {
                    let val = self.get_value_from_expression(&var.value);
                    self.code
                        .push_str(format!("__{}__: .string {val}\n", var.name).as_str());
                }
                Types::INT => {
                    let val = self.get_value_from_expression(&var.value);
                    self.code
                        .push_str(format!("__{}__: .quad {val}\n", var.name).as_str());
                }
                _ => {}
            }
        }

        fn get_value_from_expression(&mut self, exp: &Option<Expression>) -> String {
            let val = if let Some(v) = &exp {
                v
            } else {
                &Expression::String("".to_string())
            };
            match val {
                Expression::String(s) => String::from(s),
                Expression::Number(n) => String::from(n),
                Expression::Identifier(i) => {
                    let var = if let Some(var) = self.var_exp_map.get(i) {
                        var
                    } else {
                        &None
                    };
                    let new_var = var.clone();
                    self.get_value_from_expression(&new_var)
                }
            }
        }

        fn generate_asm_file(&mut self) {
            let cwd = match env::current_dir() {
                Ok(p) => p,
                Err(e) => panic!("{}", e),
            };
            let path = Path::join(&cwd, "output.s");
            if path.exists() {
                let rem = fs::remove_file(&path);
                match rem {
                    Ok(_) => println!("Removed old source code"),
                    Err(_) => {
                        println!("Unable to delete the old file");
                        exit(1)
                    }
                }
            }
            let file = match File::create(&path) {
                Ok(f) => f,
                Err(_) => {
                    println!("Unable to create new source file");
                    exit(1)
                }
            };
            let mut buf = BufWriter::new(file);

            match buf.write_all(self.code.trim().as_bytes()) {
                Ok(_) => println!("Source code generated"),
                Err(e) => {
                    println!("{}", e);
                    exit(1)
                }
            }
        }
    }
}
