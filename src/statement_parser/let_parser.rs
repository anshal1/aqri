pub mod let_parser {
    use crate::{
        ast::ast::{AST, VarDeclaration, get_expression_type, get_type},
        lexer::lexer::SYMBOL,
        parser::parser::{Parser, expect},
    };

    pub fn parse_let(parser: &mut Parser) -> Result<AST, String> {
        let name = parser.seek_and_consume();
        if !expect(name, SYMBOL::A_IDEN) {
            return Err(format!("Expected variable name, instead got: {}", name.val));
        }
        let name = name.clone();
        let type_token = parser.seek_and_consume();
        if !expect(type_token, SYMBOL::A_TYP) {
            return Err(format!(
                "Expected variable type eg int, str. instead got: {}",
                type_token.val
            ));
        }
        let type_token = type_token.clone();
        let token = parser.seek_and_consume();
        if !expect(token, SYMBOL::A_EQ) {
            return Err(format!("Expected a =, instead got: {}", token.val));
        }

        let value = parser.seek_and_consume();
        if !expect(value, SYMBOL::A_NUM)
            && !expect(value, SYMBOL::A_IDEN)
            && !expect(value, SYMBOL::A_STR)
        {
            return Err(format!("A initialized variable must have a value",));
        }
        let value = value.clone();
        let end = parser.seek_and_consume();
        if !expect(end, SYMBOL::A_STAT_END) {
            return Err(format!(
                "Expected statement end character which is a new line character, instead got: {}",
                end.val
            ));
        }
        let ast = AST::VarDeclaration(VarDeclaration {
            name: name.val,
            v_type: get_type(&type_token.val),
            value: Some(get_expression_type(&value.symbol, value.val)),
        });
        Ok(ast)
    }
}
