pub mod ast {
    use crate::lexer::lexer::SYMBOL;
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Types {
        INT,
        STR,
        FN_CALL,
        INVALID,
    }
    #[derive(Debug, PartialEq, Eq, Clone)]
    pub enum ComparisonOperator {
        GTE,
        LTE,
        LT,
        GT,
        EQ,
        NEQ,
        SELF,
    }
    #[derive(Debug, Clone)]
    pub enum Expression {
        // everthing will stored as string, type checking will be done by the type checker module
        Number(String),
        String(String),
        Identifier(String),
    }
    #[derive(Debug, Clone)]
    pub struct Condition {
        pub value1: Expression,
        pub operator: ComparisonOperator,
        pub value2: Expression,
    }
    #[derive(Debug, Clone)]
    pub struct VarDeclaration {
        pub name: String,
        pub v_type: Types,
        pub value: Option<Expression>,
    }
    #[derive(Debug, Clone)]
    pub struct FnDeclaration {
        pub name: String,
        pub parameter: Vec<Expression>,
        pub body: Vec<AST>,
    }
    #[derive(Debug, Clone)]
    pub struct FnCall {
        pub name: String,
        pub parameter: Vec<Expression>,
    }
    #[derive(Debug, Clone)]
    pub struct IfStatement {
        pub condition: Vec<Condition>,
        pub body: Vec<AST>,
        pub else_body: Vec<AST>,
    }
    #[derive(Debug, Clone)]
    pub enum AST {
        VarDeclaration(VarDeclaration),
        FnDeclaration(FnDeclaration),
        FnCall(FnCall),
        IfStatement(IfStatement),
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
