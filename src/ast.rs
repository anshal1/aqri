pub mod ast {
    use crate::lexer::lexer::SYMBOL;

    #[derive(Debug)]
    pub enum Types {
        INT,
        STR,
        INVALID,
    }
    #[derive(Debug)]
    pub enum Expression {
        // everthing will stored as string, type checking will be done by the type checker module
        Number(String),
        String(String),
        Identifier(String),
        None(),
    }
    #[derive(Debug)]
    pub enum AST {
        VarDeclaration {
            name: String,
            v_type: Types,
            value: Option<Expression>,
        },
        FnDeclaration {
            name: String,
            parameter: Vec<Expression>,
            body: Vec<AST>,
        },
    }
    pub fn get_type(type_name: &String) -> Types {
        match type_name.as_str() {
            "int" => return Types::INT,
            "str" => return Types::STR,
            _ => Types::INVALID,
        }
    }
    pub fn get_expression_type(type_name: &SYMBOL, val: String) -> Expression {
        match type_name {
            SYMBOL::A_NUM => return Expression::Number(val),
            SYMBOL::A_STR => return Expression::String(val),
            _ => return Expression::Identifier(val),
        }
    }
}
