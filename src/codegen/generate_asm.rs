pub mod generate_asm {
    use std::{
        collections::HashMap,
        env,
        fs::{self, File},
        io::{BufWriter, Write},
        path::Path,
        process::exit,
    };

    use crate::{
        ast::ast::{AST, Expression, FnCall, Types, VarDeclaration},
        codegen::prebuilt_fn::prebuilt_fn::{self, print_fn, str_len},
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

        pub fn generate(&mut self) {}
    }
}
