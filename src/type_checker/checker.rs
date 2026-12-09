pub mod type_checker {
    use std::{collections::HashMap, fmt::format, process::exit};

    use crate::{
        ast::ast::{
            AST::{self},
            Condition, Expression, FnCall, IfStatement, Types, VarDeclaration,
        },
        scope::Scope,
    };
    pub struct TypeChecker {
        scope: Scope,
        idx: usize,
    }

    impl TypeChecker {
        pub fn new() -> Self {
            let scope = Scope::new();
            TypeChecker { scope, idx: 0 }
        }
        fn check_statements(&mut self, ast: &Vec<AST>) {
            for new_ast in ast {
                match new_ast {
                    AST::VarDeclaration(VarDeclaration {
                        name,
                        v_type,
                        value,
                    }) => {
                        let err = self.check_var_declaration(name, v_type, value);
                        if !err.is_empty() {
                            println!("{}", err);
                            exit(0)
                        }
                    }
                    AST::FnCall(FnCall { name, parameter }) => {
                        match name.as_str() {
                            // type check print function separately, as well as any other inbuilt functions
                            "prt" => {
                                let err = self.check_prt_call(name, parameter);
                                if !err.is_empty() {
                                    println!("{}", err);
                                    exit(0)
                                }
                            }
                            _ => {
                                // type check user's custom functions
                            }
                        }
                    }
                    AST::IfStatement(if_) => match self.check_if_else(if_) {
                        Some(e) => {
                            println!("{}", e);
                            exit(0)
                        }
                        None => {}
                    },

                    _ => {
                        println!("Unidentified token")
                    }
                }

                self.idx += 1;
            }
        }
        pub fn checker(&mut self, ast: &Vec<AST>) {
            self.scope.enter_scope();
            self.check_statements(ast);
            self.scope.exit_scope();
        }
        // Throws an error only
        fn check_var_declaration(
            &mut self,
            name: &String,
            var_type: &Types,
            val: &Option<Expression>,
        ) -> String {
            let value = match val {
                Some(v) => v,
                None => return format!("variable {} has no value", { name }),
            };
            let exp_type = match self.get_expression_type(value) {
                Ok(exp_t) => exp_t,
                Err(e) => return e,
            };
            if exp_type != *var_type {
                return format!("Invalid type for variable: {}", name);
            }
            match self.scope.declare(String::from(name), exp_type) {
                Ok(_) => {}
                Err(e) => {
                    return e;
                }
            }
            return "".to_string();
        }
        fn check_prt_call(&mut self, name: &String, parameter: &Vec<Expression>) -> String {
            match self.scope.lookup(name) {
                Some(_) => "prt is a special keyword".to_string(),
                None => "".to_string(),
            };
            for exp in parameter {
                match self.get_expression_type(exp) {
                    Ok(_) => {}
                    Err(e) => return e,
                };
            }
            "".to_string()
        }

        fn check_conditon(&mut self, conditon: &Condition) -> Option<String> {
            let value1 = match self.get_expression_type(&conditon.value1) {
                Ok(v) => v,
                Err(e) => {
                    return Some(e);
                }
            };
            let value2 = match self.get_expression_type(&conditon.value2) {
                Ok(v) => v,
                Err(e) => {
                    return Some(e);
                }
            };
            if value1 != value2 {
                return Some(
                    "Both variables must be of same type when using comparison".to_string(),
                );
            }
            None
        }

        fn check_if_else(&mut self, if_: &IfStatement) -> Option<String> {
            // validate condition
            for condition in &if_.condition {
                match self.check_conditon(condition) {
                    Some(e) => return Some(e),
                    None => {}
                }
            }
            // parsing if block
            self.scope.enter_scope();
            self.check_statements(&if_.body);
            self.scope.exit_scope();

            // parsing else block
            self.scope.enter_scope();
            self.check_statements(&if_.else_body);
            self.scope.exit_scope();
            None
        }

        fn get_expression_type(&mut self, exp: &Expression) -> Result<Types, String> {
            match exp {
                Expression::Number(_) => {
                    return Ok(Types::INT);
                }
                Expression::String(_) => {
                    return Ok(Types::STR);
                }
                Expression::Identifier(name) => match self.scope.lookup(name) {
                    Some(t) => return Ok(*t),
                    None => Err(format!("Uindefined variable: {}", name)),
                },
            }
        }
    }
}
