pub mod type_checker {
    use std::{collections::HashMap, process::exit};

    use crate::ast::ast::{
        AST::{self},
        Condition, Expression, FnCall, IfStatement, Types, VarDeclaration,
    };
    pub struct TypeChecker {
        ast: Vec<AST>,
        var_type_map: HashMap<String, Types>,
        idx: usize,
        global: HashMap<String, Types>,
    }

    impl TypeChecker {
        pub fn new(ast: &Vec<AST>) -> Self {
            TypeChecker {
                ast: ast.clone(),
                var_type_map: HashMap::new(),
                idx: 0,
                global: HashMap::new(),
            }
        }
        pub fn checker(&mut self, global: &mut HashMap<String, Types>) {
            self.global = global.clone();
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
                        match self.insert_var_and_check_duplicate(name, v_type) {
                            Ok(_) => {}
                            Err(err) => {
                                println!("{}", err);
                                exit(0)
                            }
                        }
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
                                match self.insert_var_and_check_duplicate(name, &Types::FN_CALL) {
                                    Ok(_) => {}
                                    Err(err) => {
                                        println!("{}", err);
                                        exit(0)
                                    }
                                }
                            }
                        }
                    }
                    AST::IfStatement(IfStatement {
                        condition,
                        body,
                        else_body,
                    }) => match self.check_if_statements(condition, body, else_body) {
                        Ok(_) => {}
                        Err(err) => {
                            println!("{}", err);
                            exit(0)
                        }
                    },

                    _ => {
                        println!("Unidentified token")
                    }
                }
                self.idx += 1;
            }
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
            return "".to_string();
        }

        fn check_prt_call(&mut self, name: &String, parameter: &Vec<Expression>) -> String {
            match self.var_type_map.get(name) {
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

        fn check_if_statements(
            &mut self,
            conditons: &Vec<Condition>,
            body: &Vec<AST>,
            else_body: &Vec<AST>,
        ) -> Result<u8, String> {
            for condition in conditons {
                let exp1 = &condition.value1;
                let exp2 = &condition.value2;
                let exp1 = match self.get_expression_type(exp1) {
                    Ok(e) => e,
                    Err(err) => {
                        return Err(err);
                    }
                };
                let exp2 = match self.get_expression_type(exp2) {
                    Ok(e) => e,
                    Err(err) => {
                        return Err(err);
                    }
                };
                if exp1 != exp2 {
                    return Err(
                        "Both variable must of same type when using comparison operator"
                            .to_string(),
                    );
                }
            }
            let mut new_type_checker = TypeChecker::new(body);
            new_type_checker.checker(&mut self.var_type_map);
            let mut new_type_checker = TypeChecker::new(else_body);
            new_type_checker.checker(&mut self.var_type_map);
            Ok(0)
        }

        fn get_expression_type(&mut self, exp: &Expression) -> Result<Types, String> {
            match exp {
                Expression::Number(_) => {
                    return Ok(Types::INT);
                }
                Expression::String(_) => {
                    return Ok(Types::STR);
                }
                Expression::Identifier(name) => match self.var_type_map.get(name) {
                    Some(t) => return Ok(*t),
                    None => match self.global.get(name) {
                        Some(t) => {
                            return Ok(*t);
                        }
                        None => Err(format!("Uindefined variable: {}", name)),
                    },
                },
            }
        }

        fn insert_var_and_check_duplicate(
            &mut self,
            name: &String,
            var_type: &Types,
        ) -> Result<i8, String> {
            match self.var_type_map.get(name) {
                Some(_) => return Err(format!("duplicate variable: {}", name)),
                None => {
                    self.var_type_map.insert(String::from(name), *var_type);
                    Ok(0)
                }
            }
        }
    }
}
