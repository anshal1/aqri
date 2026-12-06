pub mod type_checker {
    use std::{collections::HashMap, process::exit};

    use crate::{
        ast::ast::{
            AST::{self},
            Condition, Expression, FnCall, IfStatement, Types, VarDeclaration,
        },
        scope::Scope,
    };
    pub struct TypeChecker {
        ast: Vec<AST>,
        var_type_map: HashMap<String, Types>,
        idx: usize,
    }

    impl TypeChecker {
        pub fn new(ast: &Vec<AST>) -> Self {
            TypeChecker {
                ast: ast.clone(),
                var_type_map: HashMap::new(),
                idx: 0,
            }
        }
        pub fn checker(&mut self) {
            let mut scope = Scope::new();
            scope.enter_scope();
            loop {
                let ast = match self.ast.get(self.idx) {
                    Some(a) => a,
                    None => {
                        break;
                    }
                };
                let new_ast = &ast.clone();
                match new_ast {
                    AST::VarDeclaration(VarDeclaration {
                        name,
                        v_type,
                        value,
                    }) => {
                        let err = self.check_var_declaration(name, v_type, value, &mut scope);
                        if !err.is_empty() {
                            println!("{}", err);
                            exit(0)
                        }
                    }
                    AST::FnCall(FnCall { name, parameter }) => {
                        match name.as_str() {
                            // type check print function separately, as well as any other inbuilt functions
                            "prt" => {
                                let err = self.check_prt_call(name, parameter, &mut scope);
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
                    AST::IfStatement(IfStatement {
                        condition,
                        body,
                        else_body,
                    }) => {}

                    _ => {
                        println!("Unidentified token")
                    }
                }
                self.idx += 1;
            }
            scope.exit_scope();
        }
        // Throws an error only
        fn check_var_declaration(
            &mut self,
            name: &String,
            var_type: &Types,
            val: &Option<Expression>,
            scope: &mut Scope,
        ) -> String {
            let value = match val {
                Some(v) => v,
                None => return format!("variable {} has no value", { name }),
            };
            let exp_type = match self.get_expression_type(value, scope) {
                Ok(exp_t) => exp_t,
                Err(e) => return e,
            };
            if exp_type != *var_type {
                return format!("Invalid type for variable: {}", name);
            }
            match scope.declare(String::from(name), exp_type) {
                Ok(_) => {}
                Err(e) => {
                    return e;
                }
            }
            return "".to_string();
        }

        fn check_prt_call(
            &mut self,
            name: &String,
            parameter: &Vec<Expression>,
            scope: &mut Scope,
        ) -> String {
            match scope.lookup(name) {
                Some(_) => "prt is a special keyword".to_string(),
                None => "".to_string(),
            };
            for exp in parameter {
                match self.get_expression_type(exp, scope) {
                    Ok(_) => {}
                    Err(e) => return e,
                };
            }
            "".to_string()
        }

        fn get_expression_type(
            &mut self,
            exp: &Expression,
            scope: &mut Scope,
        ) -> Result<Types, String> {
            match exp {
                Expression::Number(_) => {
                    return Ok(Types::INT);
                }
                Expression::String(_) => {
                    return Ok(Types::STR);
                }
                Expression::Identifier(name) => match scope.lookup(name) {
                    Some(t) => return Ok(*t),
                    None => Err(format!("Uindefined variable: {}", name)),
                },
            }
        }
    }
}
